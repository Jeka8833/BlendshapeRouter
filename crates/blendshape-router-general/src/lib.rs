//! iFacialMocap and Facemotion3D, MeowFace, FoxyFace, Live Link Face, Project Babble.

mod babble;
mod discovery;
mod foxyface;
mod ifacialmocap;
mod livelink;
mod meowface;
mod send;
#[cfg(test)]
mod tests;

mod outputs {
    include!(concat!(env!("OUT_DIR"), "/ifacialmocap.rs"));
    include!(concat!(env!("OUT_DIR"), "/meowface.rs"));
    include!(concat!(env!("OUT_DIR"), "/foxyface.rs"));
    include!(concat!(env!("OUT_DIR"), "/livelink.rs"));
    include!(concat!(env!("OUT_DIR"), "/babble.rs"));
}

pub use outputs::{
    BabbleOutput, FoxyfaceOutput, IfacialmocapOutput, LivelinkOutput, MeowfaceOutput,
};

use blendshape_router_core::internal::Handle;
use blendshape_router_core::{
    ConnectionConfig, ConnectionId, Delivery, Error, ErrorCode, Formulas, ProtocolId, Result,
    Router, Setup,
};
use send::Udp;
use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;
use std::time::Duration;

#[derive(Clone, Debug, PartialEq)]
struct Common {
    config: ConnectionConfig,
    refresh: Duration,
}

impl Common {
    fn new(refresh_ms: u64) -> Self {
        Self { config: ConnectionConfig::default(), refresh: Duration::from_millis(refresh_ms) }
    }
}

macro_rules! options {
    ($(#[$doc:meta])* $name:ident, $refresh:expr, { $($(#[$fdoc:meta])* $setter:ident $field:ident: $ty:ty = $default:expr,)* }) => {
        $(#[$doc])*
        #[derive(Clone, Debug, PartialEq)]
        pub struct $name { common: Common, $($field: $ty,)* }
        impl Default for $name {
            fn default() -> Self { Self { common: Common::new($refresh), $($field: $default,)* } }
        }
        impl $name {
            /// The default settings.
            pub fn new() -> Self { Self::default() }
            /// Sets the first settings of every new connection.
            pub fn with_config(mut self, config: ConnectionConfig) -> Self { self.common.config = config; self }
            /// Sets how often unchanged values are sent again.
            pub fn with_refresh(mut self, period: Duration) -> Self { self.common.refresh = period; self }
            $($(#[$fdoc])* pub fn $setter(mut self, $field: $ty) -> Self { self.$field = $field; self })*
        }
    };
}

options!(
    /// Settings of iFacialMocap connections.
    IfacialmocapOptions, 250, {
    /// Sends the Facemotion3D variant. Discovery finds out by itself, also for a connection that was opened by its
    /// address. Default: true.
    with_facemotion3d facemotion3d: bool = true,
    /// Sets the port where receivers are awaited.
    with_discovery_port discovery_port: u16 = 49983,
});
options!(
    /// Settings of MeowFace connections.
    MeowfaceOptions, 250, {
    /// Sets the port where receivers are awaited. Default: 21412.
    with_discovery_port discovery_port: u16 = 21412,
});
options!(
    /// Settings of FoxyFace connections.
    FoxyfaceOptions, 250, {
    /// Sets the port where receivers are awaited. Default: 57130.
    with_discovery_port discovery_port: u16 = 57130,
    /// Sets after what silence the receiver considers the connection lost. Default: 1 s.
    with_read_timeout read_timeout: Duration = Duration::from_secs(1),
});
options!(
    /// Settings of Live Link Face connections.
    LivelinkOptions, 250, {
    /// Sets the name of the subject in Unreal Engine.
    with_subject subject: String = "BlendshapeRouterInterface".into(),
    /// Sets the device ID. Default: a new random one.
    with_device_id device_id: Option<String> = None,
    /// Sets the frame rate of the timecode as a fraction. Default: (60, 1). 29.97 is (30000, 1001).
    with_frame_rate frame_rate: (u32, u32) = (60, 1),
});
options!(
    /// Settings of Project Babble connections.
    BabbleOptions, 1000, {
    /// Sets which messages are sent. Default: both versions.
    with_version version: BabbleVersion = BabbleVersion::Both,
});

/// Which messages of Project Babble are sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(i32)]
pub enum BabbleVersion {
    /// Both versions.
    Both = 0,
    /// Version 1.
    V1 = 1,
    /// Version 2.
    V2 = 2,
}

fn setup(
    protocol: ProtocolId,
    address: SocketAddr,
    delivery: Delivery,
    formulas: &'static Formulas,
    common: &Common,
) -> Setup {
    Setup::new(protocol, address, delivery)
        .with_formulas(formulas)
        .with_refresh(common.refresh)
        .with_config(common.config.clone())
}

fn open_ifacialmocap(
    handle: &Handle,
    address: SocketAddr,
    name: &str,
    facemotion3d: Arc<AtomicBool>,
    common: &Common,
) -> Result<ConnectionId> {
    let formulas = IfacialmocapOutput::formulas();
    let setup = setup(ProtocolId::IFACIALMOCAP, address, Delivery::Snapshot, formulas, common);
    // A discovery that finds the connection already open needs the switch too.
    let setup = setup.internal_extension(facemotion3d.clone());
    let sender = ifacialmocap::Sender::new(Udp::new(address)?, facemotion3d);
    handle.open(setup.with_name(name), Box::new(sender))
}

fn open_meowface(
    handle: &Handle,
    address: SocketAddr,
    name: &str,
    options: &MeowfaceOptions,
) -> Result<ConnectionId> {
    let formulas = MeowfaceOutput::formulas();
    let setup = setup(ProtocolId::MEOWFACE, address, Delivery::Snapshot, formulas, &options.common);
    handle.open(setup.with_name(name), Box::new(meowface::Sender::new(Udp::new(address)?)))
}

fn open_foxyface(
    handle: &Handle,
    address: SocketAddr,
    name: &str,
    options: &FoxyfaceOptions,
) -> Result<ConnectionId> {
    let formulas = FoxyfaceOutput::formulas();
    let setup = setup(ProtocolId::FOXYFACE, address, Delivery::Snapshot, formulas, &options.common);
    let sender = foxyface::Sender::new(Udp::new(address)?, options.read_timeout_ms()?);
    handle.open(setup.with_name(name), Box::new(sender))
}

impl FoxyfaceOptions {
    /// Checks the times.
    fn read_timeout_ms(&self) -> Result<u16> {
        let wrong = |text| Err(Error::new(ErrorCode::InvalidArgument, text));
        if self.common.refresh >= self.read_timeout {
            return wrong("the refresh period must be shorter than the read timeout");
        }
        match u16::try_from(self.read_timeout.as_millis()) {
            Ok(0) | Err(_) => wrong("the read timeout must be from 1 to 65535 ms"),
            Ok(milliseconds) => Ok(milliseconds),
        }
    }
}

/// Waits for iFacialMocap receivers and connects to the ones that the filter allows.
///
/// A receiver takes the data on the port 49983, where also the discovery waits. So a receiver on this
/// computer cannot start next to it: use [`connect_ifacialmocap`] with `127.0.0.1:49983` for it.
pub fn discover_ifacialmocap(router: &Router, options: IfacialmocapOptions) -> Result<()> {
    let port = options.discovery_port;
    let open = move |handle: &Handle, found: &discovery::Found, facemotion3d| {
        open_ifacialmocap(handle, found.address, &found.name, facemotion3d, &options.common)
    };
    let kind = discovery::Kind {
        protocol: ProtocolId::IFACIALMOCAP,
        port,
        shared: false,
        silence: Duration::ZERO,
        read: discovery::ifacialmocap,
        open: Box::new(open),
    };
    discovery::start(router, kind)
}
/// Waits for MeowFace receivers and connects to the ones that the filter allows.
pub fn discover_meowface(router: &Router, options: MeowfaceOptions) -> Result<()> {
    let port = options.discovery_port;
    let open = move |handle: &Handle, found: &discovery::Found, _| {
        open_meowface(handle, found.address, &found.name, &options)
    };
    let kind = discovery::Kind {
        protocol: ProtocolId::MEOWFACE,
        port,
        shared: true,
        silence: Duration::ZERO,
        read: discovery::meowface,
        open: Box::new(open),
    };
    discovery::start(router, kind)
}
/// Waits for FoxyFace receivers and connects to the ones that the filter allows.
pub fn discover_foxyface(router: &Router, options: FoxyfaceOptions) -> Result<()> {
    options.read_timeout_ms()?;
    let (port, silence) = (options.discovery_port, options.read_timeout);
    let open = move |handle: &Handle, found: &discovery::Found, _| {
        open_foxyface(handle, found.address, &found.name, &options)
    };
    let kind = discovery::Kind {
        protocol: ProtocolId::FOXYFACE,
        port,
        shared: true,
        silence,
        read: discovery::foxyface,
        open: Box::new(open),
    };
    discovery::start(router, kind)
}
/// Sends iFacialMocap or Facemotion3D data to a known address, usually port 49983.
pub fn connect_ifacialmocap(
    router: &Router,
    address: SocketAddr,
    options: IfacialmocapOptions,
) -> Result<ConnectionId> {
    let facemotion3d = Arc::new(AtomicBool::new(options.facemotion3d));
    open_ifacialmocap(&router.internal_handle(), address, "", facemotion3d, &options.common)
}
/// Sends MeowFace data to a known address.
pub fn connect_meowface(
    router: &Router,
    address: SocketAddr,
    options: MeowfaceOptions,
) -> Result<ConnectionId> {
    open_meowface(&router.internal_handle(), address, "", &options)
}
/// Sends FoxyFace data to a known address, usually port 25747.
pub fn connect_foxyface(
    router: &Router,
    address: SocketAddr,
    options: FoxyfaceOptions,
) -> Result<ConnectionId> {
    open_foxyface(&router.internal_handle(), address, "", &options)
}
/// Sends Live Link Face data to a known address, usually port 11111.
pub fn connect_livelink(
    router: &Router,
    address: SocketAddr,
    options: LivelinkOptions,
) -> Result<ConnectionId> {
    let device = options.device_id.as_deref();
    let sender =
        livelink::Sender::new(Udp::new(address)?, &options.subject, device, options.frame_rate)?;
    let formulas = LivelinkOutput::formulas();
    let setup =
        setup(ProtocolId::LIVELINK, address, Delivery::EveryFrame, formulas, &options.common);
    router.add_connection(setup, Box::new(sender))
}
/// Sends Project Babble messages to a known address, usually port 8888.
pub fn connect_babble(
    router: &Router,
    address: SocketAddr,
    options: BabbleOptions,
) -> Result<ConnectionId> {
    let formulas = BabbleOutput::formulas();
    let setup = setup(ProtocolId::BABBLE, address, Delivery::Changes, formulas, &options.common);
    let setup = match options.version {
        BabbleVersion::Both => setup,
        BabbleVersion::V1 => setup.internal_only(babble::is_v1),
        BabbleVersion::V2 => setup.internal_only(|output| !babble::is_v1(output)),
    };
    router.add_connection(setup, Box::new(babble::Sender(Udp::new(address)?)))
}
