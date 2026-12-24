//! Component `general`: iFacialMocap, MeowFace, FoxyFace, Live Link Face, Project Babble.
use crate::error::{RouterError, guard};
use crate::router::{first_config, period, socket};
use crate::*;
use blendshape_router_general as general;

/// Settings of iFacialMocap and Facemotion3D connections.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct IfacialmocapOptions {
    /// First settings of every new connection.
    #[boltffi::default(None)]
    pub config: Option<ConnectionConfig>,
    /// Sends the Facemotion3D variant. Discovery finds out by itself.
    #[boltffi::default(true)]
    pub facemotion3d: bool,
    /// Port where receivers are awaited.
    #[boltffi::default(49983)]
    pub discovery_port: u16,
    /// How often an unchanged face is sent again.
    #[boltffi::default(250)]
    pub refresh_ms: u32,
}

#[data(impl)]
impl IfacialmocapOptions {
    /// The default settings.
    pub fn defaults() -> Self {
        Self { config: None, facemotion3d: true, discovery_port: 49983, refresh_ms: 250 }
    }
    /// Sets the first settings of every new connection.
    pub fn with_config(&self, config: ConnectionConfig) -> IfacialmocapOptions {
        Self { config: Some(config), ..self.clone() }
    }
    /// Sends the Facemotion3D variant. Default: true.
    pub fn with_facemotion3d(&self, facemotion3d: bool) -> IfacialmocapOptions {
        Self { facemotion3d, ..self.clone() }
    }
    /// Sets the port where receivers are awaited.
    pub fn with_discovery_port(&self, discovery_port: u16) -> IfacialmocapOptions {
        Self { discovery_port, ..self.clone() }
    }
    /// Sets how often an unchanged face is sent again. Default: 250 ms.
    pub fn with_refresh(&self, refresh_ms: u32) -> IfacialmocapOptions {
        Self { refresh_ms, ..self.clone() }
    }
}

impl IfacialmocapOptions {
    pub(crate) fn to_core(&self) -> Result<general::IfacialmocapOptions, RouterError> {
        Ok(general::IfacialmocapOptions::new()
            .with_config(first_config(&self.config)?)
            .with_facemotion3d(self.facemotion3d)
            .with_discovery_port(self.discovery_port)
            .with_refresh(period(self.refresh_ms)?))
    }
}

/// Settings of MeowFace connections.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct MeowfaceOptions {
    /// First settings of every new connection.
    #[boltffi::default(None)]
    pub config: Option<ConnectionConfig>,
    /// Port where receivers are awaited.
    #[boltffi::default(21412)]
    pub discovery_port: u16,
    /// How often an unchanged face is sent again.
    #[boltffi::default(250)]
    pub refresh_ms: u32,
}

#[data(impl)]
impl MeowfaceOptions {
    /// The default settings.
    pub fn defaults() -> Self {
        Self { config: None, discovery_port: 21412, refresh_ms: 250 }
    }
    /// Sets the first settings of every new connection.
    pub fn with_config(&self, config: ConnectionConfig) -> MeowfaceOptions {
        Self { config: Some(config), ..self.clone() }
    }
    /// Sets the port where receivers are awaited. Default: 21412.
    pub fn with_discovery_port(&self, discovery_port: u16) -> MeowfaceOptions {
        Self { discovery_port, ..self.clone() }
    }
    /// Sets how often an unchanged face is sent again. Default: 250 ms.
    pub fn with_refresh(&self, refresh_ms: u32) -> MeowfaceOptions {
        Self { refresh_ms, ..self.clone() }
    }
}

impl MeowfaceOptions {
    pub(crate) fn to_core(&self) -> Result<general::MeowfaceOptions, RouterError> {
        Ok(general::MeowfaceOptions::new()
            .with_config(first_config(&self.config)?)
            .with_discovery_port(self.discovery_port)
            .with_refresh(period(self.refresh_ms)?))
    }
}

/// Settings of FoxyFace connections.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct FoxyfaceOptions {
    /// First settings of every new connection.
    #[boltffi::default(None)]
    pub config: Option<ConnectionConfig>,
    /// Port where receivers are awaited.
    #[boltffi::default(57130)]
    pub discovery_port: u16,
    /// How often an unchanged face is sent again.
    #[boltffi::default(250)]
    pub refresh_ms: u32,
    /// After what silence the receiver considers the connection lost.
    #[boltffi::default(1000)]
    pub read_timeout_ms: u32,
}

#[data(impl)]
impl FoxyfaceOptions {
    /// The default settings.
    pub fn defaults() -> Self {
        Self { config: None, discovery_port: 57130, refresh_ms: 250, read_timeout_ms: 1000 }
    }
    /// Sets the first settings of every new connection.
    pub fn with_config(&self, config: ConnectionConfig) -> FoxyfaceOptions {
        Self { config: Some(config), ..self.clone() }
    }
    /// Sets the port where receivers are awaited. Default: 57130.
    pub fn with_discovery_port(&self, discovery_port: u16) -> FoxyfaceOptions {
        Self { discovery_port, ..self.clone() }
    }
    /// Sets how often an unchanged face is sent again. Must be shorter than the read timeout.
    pub fn with_refresh(&self, refresh_ms: u32) -> FoxyfaceOptions {
        Self { refresh_ms, ..self.clone() }
    }
    /// Sets after what silence the receiver considers the connection lost. Default: 1000 ms.
    pub fn with_read_timeout(&self, read_timeout_ms: u32) -> FoxyfaceOptions {
        Self { read_timeout_ms, ..self.clone() }
    }
}

impl FoxyfaceOptions {
    pub(crate) fn to_core(&self) -> Result<general::FoxyfaceOptions, RouterError> {
        Ok(general::FoxyfaceOptions::new()
            .with_config(first_config(&self.config)?)
            .with_discovery_port(self.discovery_port)
            .with_refresh(period(self.refresh_ms)?)
            .with_read_timeout(period(self.read_timeout_ms)?))
    }
}

/// Settings of Live Link Face connections.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct LivelinkOptions {
    /// First settings of every new connection.
    #[boltffi::default(None)]
    pub config: Option<ConnectionConfig>,
    /// Name of the subject in Unreal Engine.
    #[boltffi::default("BlendshapeRouterInterface")]
    pub subject: String,
    /// Device ID. Not set: a new random one.
    #[boltffi::default(None)]
    pub device_id: Option<String>,
    /// Frame rate of the timecode: numerator.
    #[boltffi::default(60)]
    pub frame_rate_numerator: u32,
    /// Frame rate of the timecode: denominator.
    #[boltffi::default(1)]
    pub frame_rate_denominator: u32,
    /// How often an unchanged face is sent again.
    #[boltffi::default(250)]
    pub refresh_ms: u32,
}

#[data(impl)]
impl LivelinkOptions {
    /// The default settings.
    pub fn defaults() -> Self {
        Self {
            config: None,
            subject: "BlendshapeRouterInterface".into(),
            device_id: None,
            frame_rate_numerator: 60,
            frame_rate_denominator: 1,
            refresh_ms: 250,
        }
    }
    /// Sets the first settings of every new connection.
    pub fn with_config(&self, config: ConnectionConfig) -> LivelinkOptions {
        Self { config: Some(config), ..self.clone() }
    }
    /// Sets the name of the subject in Unreal Engine.
    pub fn with_subject(&self, subject: String) -> LivelinkOptions {
        Self { subject, ..self.clone() }
    }
    /// Sets the device ID. Default: a new random one.
    pub fn with_device_id(&self, device_id: String) -> LivelinkOptions {
        Self { device_id: Some(device_id), ..self.clone() }
    }
    /// Sets the frame rate of the timecode as a fraction. Default: 60, 1. 29.97 is 30000, 1001.
    pub fn with_frame_rate(&self, numerator: u32, denominator: u32) -> LivelinkOptions {
        Self {
            frame_rate_numerator: numerator,
            frame_rate_denominator: denominator,
            ..self.clone()
        }
    }
    /// Sets how often an unchanged face is sent again. Default: 250 ms.
    pub fn with_refresh(&self, refresh_ms: u32) -> LivelinkOptions {
        Self { refresh_ms, ..self.clone() }
    }
}

impl LivelinkOptions {
    pub(crate) fn to_core(&self) -> Result<general::LivelinkOptions, RouterError> {
        Ok(general::LivelinkOptions::new()
            .with_config(first_config(&self.config)?)
            .with_subject(self.subject.clone())
            .with_device_id(self.device_id.clone())
            .with_frame_rate((self.frame_rate_numerator, self.frame_rate_denominator))
            .with_refresh(period(self.refresh_ms)?))
    }
}

/// Which messages of Project Babble are sent.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum BabbleVersion {
    Both = 0,
    V1 = 1,
    V2 = 2,
}

/// Settings of Project Babble connections.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct BabbleOptions {
    /// First settings of every new connection.
    #[boltffi::default(None)]
    pub config: Option<ConnectionConfig>,
    /// Which messages are sent.
    #[boltffi::default(BabbleVersion::Both)]
    pub version: BabbleVersion,
    /// How often every value is sent again.
    #[boltffi::default(1000)]
    pub refresh_ms: u32,
}

#[data(impl)]
impl BabbleOptions {
    /// The default settings.
    pub fn defaults() -> Self {
        Self { config: None, version: BabbleVersion::Both, refresh_ms: 1000 }
    }
    /// Sets the first settings of every new connection.
    pub fn with_config(&self, config: ConnectionConfig) -> BabbleOptions {
        Self { config: Some(config), ..self.clone() }
    }
    /// Sets which messages are sent. Default: both versions.
    pub fn with_version(&self, version: BabbleVersion) -> BabbleOptions {
        Self { version, ..self.clone() }
    }
    /// Sets how often every value is sent again. Default: 1000 ms.
    pub fn with_refresh(&self, refresh_ms: u32) -> BabbleOptions {
        Self { refresh_ms, ..self.clone() }
    }
}

impl BabbleOptions {
    pub(crate) fn to_core(&self) -> Result<general::BabbleOptions, RouterError> {
        let version = match self.version {
            BabbleVersion::Both => general::BabbleVersion::Both,
            BabbleVersion::V1 => general::BabbleVersion::V1,
            BabbleVersion::V2 => general::BabbleVersion::V2,
        };
        Ok(general::BabbleOptions::new()
            .with_config(first_config(&self.config)?)
            .with_version(version)
            .with_refresh(period(self.refresh_ms)?))
    }
}

#[export]
impl Router {
    /// Waits for iFacialMocap receivers and connects to the ones that the filter allows. A receiver on this
    /// computer needs the same port 49983 for itself: use `connect_ifacialmocap` for it.
    pub fn discover_ifacialmocap(&self, options: IfacialmocapOptions) -> Result<(), RouterError> {
        guard(|| Ok(general::discover_ifacialmocap(&self.inner, options.to_core()?)?))
    }
    /// Waits for MeowFace receivers and connects to the ones that the filter allows.
    pub fn discover_meowface(&self, options: MeowfaceOptions) -> Result<(), RouterError> {
        guard(|| Ok(general::discover_meowface(&self.inner, options.to_core()?)?))
    }
    /// Waits for FoxyFace receivers and connects to the ones that the filter allows.
    pub fn discover_foxyface(&self, options: FoxyfaceOptions) -> Result<(), RouterError> {
        guard(|| Ok(general::discover_foxyface(&self.inner, options.to_core()?)?))
    }
    /// Sends iFacialMocap or Facemotion3D data to a known address, usually port 49983.
    pub fn connect_ifacialmocap(
        &self,
        address: String,
        options: IfacialmocapOptions,
    ) -> Result<u64, RouterError> {
        guard(|| {
            let to = socket(&address)?;
            Ok(general::connect_ifacialmocap(&self.inner, to, options.to_core()?)?.number())
        })
    }
    /// Sends MeowFace data to a known address.
    pub fn connect_meowface(
        &self,
        address: String,
        options: MeowfaceOptions,
    ) -> Result<u64, RouterError> {
        guard(|| {
            let to = socket(&address)?;
            Ok(general::connect_meowface(&self.inner, to, options.to_core()?)?.number())
        })
    }
    /// Sends FoxyFace data to a known address, usually port 25747.
    pub fn connect_foxyface(
        &self,
        address: String,
        options: FoxyfaceOptions,
    ) -> Result<u64, RouterError> {
        guard(|| {
            let to = socket(&address)?;
            Ok(general::connect_foxyface(&self.inner, to, options.to_core()?)?.number())
        })
    }
    /// Sends Live Link Face data to a known address, usually port 11111.
    pub fn connect_livelink(
        &self,
        address: String,
        options: LivelinkOptions,
    ) -> Result<u64, RouterError> {
        guard(|| {
            let to = socket(&address)?;
            Ok(general::connect_livelink(&self.inner, to, options.to_core()?)?.number())
        })
    }
    /// Sends Project Babble messages to a known address, usually port 8888.
    pub fn connect_babble(
        &self,
        address: String,
        options: BabbleOptions,
    ) -> Result<u64, RouterError> {
        guard(|| {
            let to = socket(&address)?;
            Ok(general::connect_babble(&self.inner, to, options.to_core()?)?.number())
        })
    }
}
