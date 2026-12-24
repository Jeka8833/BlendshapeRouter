//! Component `vrcft-network`: VRChat and ChilloutVR over the network.
use crate::error::{RouterError, guard, guard_async};
use crate::router::{first_config, id, period, socket};
use crate::*;
use blendshape_router_core as core;
use blendshape_router_vrcft as vrcft;
use std::sync::Arc;
use std::time::Duration;

/// Question to the avatar callback: which settings does this avatar need?
#[data]
#[derive(Clone, Debug)]
pub struct AvatarRequest {
    /// The connection.
    pub connection: u64,
    /// ID of the avatar as the game reports it.
    pub avatar_id: String,
    /// Outputs that the avatar has and the library can send.
    pub outputs: Vec<Output>,
}

/// Gives the settings for every new avatar. Called from the callback thread.
#[export]
pub trait AvatarConfigurator: Send + Sync {
    /// The answer replaces the old settings completely. An error or no answer in 2 s means the
    /// default settings.
    fn on_avatar(&self, request: AvatarRequest) -> Result<ConnectionConfig, String>;
}

/// Settings of VRChat and ChilloutVR connections.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct VrchatOptions {
    /// First settings of every new connection.
    #[boltffi::default(None)]
    pub config: Option<ConnectionConfig>,
    /// How often the avatar is checked.
    #[boltffi::default(500)]
    pub avatar_poll_ms: u32,
    /// How often every value is sent again.
    #[boltffi::default(1000)]
    pub refresh_ms: u32,
}

#[data(impl)]
impl VrchatOptions {
    /// The default settings.
    pub fn defaults() -> Self {
        Self { config: None, avatar_poll_ms: 500, refresh_ms: 1000 }
    }
    /// Sets the first settings of every new connection.
    pub fn with_config(&self, config: ConnectionConfig) -> VrchatOptions {
        Self { config: Some(config), ..self.clone() }
    }
    /// Sets how often the avatar is checked. Default: 500 ms.
    pub fn with_avatar_poll(&self, avatar_poll_ms: u32) -> VrchatOptions {
        Self { avatar_poll_ms, ..self.clone() }
    }
    /// Sets how often every value is sent again. Default: 1000 ms.
    pub fn with_refresh(&self, refresh_ms: u32) -> VrchatOptions {
        Self { refresh_ms, ..self.clone() }
    }
}

impl VrchatOptions {
    pub(crate) fn to_core(&self) -> Result<vrcft::VrchatOptions, RouterError> {
        Ok(vrcft::VrchatOptions::new()
            .with_config(first_config(&self.config)?)
            .with_avatar_poll(period(self.avatar_poll_ms)?)
            .with_refresh(period(self.refresh_ms)?))
    }
}

/// An OSC value.
// Not `Float`: in Java it would hide `java.lang.Float` and the generated code would not compile.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub enum OscValue {
    Bool { value: bool },
    Int32 { value: i32 },
    Float32 { value: f32 },
    Text { value: String },
}

/// An address that the game reports through OSCQuery.
#[data]
#[derive(Clone, Debug)]
pub struct OscNode {
    pub address: String,
    pub types: Vec<OscType>,
    pub readable: bool,
    pub writable: bool,
    /// The last known values. Empty: unknown.
    pub values: Vec<OscValue>,
}

/// One message to write.
#[data]
#[derive(Clone, Debug)]
pub struct OscWrite {
    pub address: String,
    /// The values, usually one.
    pub values: Vec<OscValue>,
}

/// How a read ended. New results can appear.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OscReadStatus {
    /// The values are fresh.
    Success = 0,
    /// The game does not have this address.
    NoAddress = 1,
    /// The address exists, but the game did not give a value.
    NoValue = 2,
    /// No answer in time.
    NoConnection = 3,
}

/// Result of a read.
#[data]
#[derive(Clone, Debug)]
pub struct OscReadResult {
    pub status: OscReadStatus,
    /// The values, only for `Success`.
    pub values: Vec<OscValue>,
}

fn osc_value(value: vrcft::OscValue) -> Option<OscValue> {
    Some(match value {
        vrcft::OscValue::Bool(value) => OscValue::Bool { value },
        vrcft::OscValue::Int32(value) => OscValue::Int32 { value },
        vrcft::OscValue::Float32(value) => OscValue::Float32 { value },
        vrcft::OscValue::Text(value) => OscValue::Text { value },
        _ => return None,
    })
}

fn osc_writes(writes: Vec<OscWrite>) -> Vec<vrcft::OscWrite> {
    let value = |value| match value {
        OscValue::Bool { value } => vrcft::OscValue::Bool(value),
        OscValue::Int32 { value } => vrcft::OscValue::Int32(value),
        OscValue::Float32 { value } => vrcft::OscValue::Float32(value),
        OscValue::Text { value } => vrcft::OscValue::Text(value),
    };
    writes
        .into_iter()
        .map(|w| vrcft::OscWrite {
            address: w.address,
            values: w.values.into_iter().map(value).collect(),
        })
        .collect()
}

#[export]
impl Router {
    /// Sets the callback that returns the settings for a new avatar.
    pub fn set_avatar_configurator(
        &self,
        configurator: Arc<dyn AvatarConfigurator>,
    ) -> Result<(), RouterError> {
        guard(|| {
            Ok(self.inner.set_avatar_configurator(move |r| {
                let outputs = r.outputs.iter().filter_map(|o| Output::from_number(o.number()));
                let request = AvatarRequest {
                    connection: r.connection.number(),
                    avatar_id: r.avatar_id.clone(),
                    outputs: outputs.collect(),
                };
                let failed = |e| core::Error::new(core::ErrorCode::Callback, e);
                let config = configurator.on_avatar(request).map_err(failed)?;
                config.to_core().map_err(|e| failed(e.message))
            })?)
        })
    }
    /// Removes the avatar callback: a new avatar keeps the current settings.
    pub fn clear_avatar_configurator(&self) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.clear_avatar_configurator()?))
    }
    /// Looks for VRChat and ChilloutVR and connects to the games that the filter allows.
    pub fn discover_vrchat(&self, options: VrchatOptions) -> Result<(), RouterError> {
        guard(|| Ok(vrcft::discover_vrchat(&self.inner, options.to_core()?)?))
    }
    /// Connects to a known game, usually port 9000. Without the OSCQuery address the avatar is
    /// unknown: the face is not sent and only `osc_write_unchecked` works.
    pub fn connect_vrchat(
        &self,
        osc_address: String,
        oscquery_address: Option<String>,
        options: VrchatOptions,
    ) -> Result<u64, RouterError> {
        guard(|| {
            let oscquery = oscquery_address.as_deref().map(socket).transpose()?;
            let osc = socket(&osc_address)?;
            Ok(vrcft::connect_vrchat(&self.inner, osc, oscquery, options.to_core()?)?.number())
        })
    }
    // ----- any address of VRChat

    /// Addresses that the game reports, with the last known values.
    pub fn osc_nodes(&self, connection: u64) -> Result<Vec<OscNode>, RouterError> {
        guard(|| {
            let nodes = vrcft::osc_nodes(&self.inner, id(connection))?;
            let kind = |t: &vrcft::OscType| match t {
                vrcft::OscType::Bool => OscType::Bool,
                vrcft::OscType::Int32 => OscType::Int32,
                vrcft::OscType::Text => OscType::Text,
                vrcft::OscType::Blob => OscType::Blob,
                _ => OscType::Float32,
            };
            let nodes = nodes.into_iter().map(|n| OscNode {
                address: n.address,
                types: n.types.iter().map(kind).collect(),
                readable: n.readable,
                writable: n.writable,
                values: n.values.into_iter().filter_map(osc_value).collect(),
            });
            Ok(nodes.collect())
        })
    }
    /// Puts messages in the write queue, in order. The address, the types and the access are
    /// checked. "Sent" does not mean "applied": check it with `osc_read`.
    pub fn osc_write(&self, connection: u64, writes: Vec<OscWrite>) -> Result<(), RouterError> {
        guard(|| Ok(vrcft::osc_write(&self.inner, id(connection), &osc_writes(writes))?))
    }
    /// Same as `osc_write`, without the check.
    pub fn osc_write_unchecked(
        &self,
        connection: u64,
        writes: Vec<OscWrite>,
    ) -> Result<(), RouterError> {
        guard(|| Ok(vrcft::osc_write_unchecked(&self.inner, id(connection), &osc_writes(writes))?))
    }
    /// Asks the game for a fresh value. The usual timeout is 1000 ms.
    pub async fn osc_read(
        &self,
        connection: u64,
        address: String,
        timeout_ms: u32,
    ) -> Result<OscReadResult, RouterError> {
        guard_async(async {
            let timeout = Duration::from_millis(timeout_ms.into());
            let result = vrcft::osc_read(&self.inner, id(connection), &address, timeout).await?;
            let status = |status| OscReadResult { status, values: Vec::new() };
            Ok(match result {
                vrcft::OscReadResult::Values(values) => OscReadResult {
                    status: OscReadStatus::Success,
                    values: values.into_iter().filter_map(osc_value).collect(),
                },
                vrcft::OscReadResult::NoAddress => status(OscReadStatus::NoAddress),
                vrcft::OscReadResult::NoValue => status(OscReadStatus::NoValue),
                _ => status(OscReadStatus::NoConnection),
            })
        })
        .await
    }
}
