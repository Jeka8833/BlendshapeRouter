use crate::worker::PacketMessage;
use crate::{ConnectionConfig, Formulas, OutputId, ProtocolId, Result, Timestamp};
use std::any::Any;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

/// How the packets of a protocol must be repeated, because UDP can lose them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Delivery {
    /// Every packet has all values. Sent when something has changed, then repeated.
    Snapshot,
    /// The same, but every frame is sent because it carries the time.
    EveryFrame,
    /// Only changed values are sent. The others are refreshed in turn.
    Changes,
}

/// Values to encode and send.
#[derive(Debug)]
pub struct Packet<'a> {
    pub(crate) time: Timestamp,
    pub(crate) values: &'a [(OutputId, f32)],
    pub(crate) messages: &'a [PacketMessage],
    pub(crate) repeated: bool,
}

impl<'a> Packet<'a> {
    /// Time of the frame. For a repeat it already follows the rules of the protocol.
    pub fn time(&self) -> Timestamp {
        self.time
    }
    /// Values to send: all of them or the changed ones, see [`Delivery`]. An output of several numbers,
    /// for example a rotation, takes several places in a row with the same [`OutputId`].
    pub fn values(&self) -> &'a [(OutputId, f32)] {
        self.values
    }
    /// Only for the protocol crates of this project.
    #[doc(hidden)]
    pub fn internal_messages(&self) -> &'a [PacketMessage] {
        self.messages
    }
    /// The packet repeats values that were already sent.
    pub fn is_repeated(&self) -> bool {
        self.repeated
    }
}

/// Encoder and sender of one connection. Always called from the single worker thread of the
/// connection, so it can own the socket and any state.
pub trait Protocol: Send {
    /// Encodes and sends the values.
    fn send(&mut self, packet: &Packet<'_>) -> Result<()>;
    /// Called instead of [`Protocol::send`] while the application has not given any data.
    /// By default the neutral values are sent with [`Protocol::send`].
    fn send_idle(&mut self, neutral: &Packet<'_>) -> Result<()> {
        self.send(neutral)
    }
    /// Only for the protocol crates of this project: something was put into the queue of the protocol.
    #[doc(hidden)]
    fn internal_work(&mut self) -> Result<()> {
        Ok(())
    }
}

/// Everything the router needs to open a connection of your own protocol.
#[derive(Clone, Debug)]
pub struct Setup {
    pub(crate) protocol: ProtocolId,
    pub(crate) address: SocketAddr,
    pub(crate) delivery: Delivery,
    pub(crate) name: String,
    pub(crate) refresh: Duration,
    pub(crate) config: ConnectionConfig,
    pub(crate) formulas: Option<&'static Formulas>,
    pub(crate) fits: fn(OutputId) -> bool,
    pub(crate) by_avatar: bool,
    pub(crate) extension: Option<Arc<dyn Any + Send + Sync>>,
}

impl Setup {
    /// Required parts. Add the formulas with [`Setup::with_formulas`].
    pub fn new(protocol: ProtocolId, address: SocketAddr, delivery: Delivery) -> Self {
        Self {
            protocol,
            address,
            delivery,
            name: String::new(),
            refresh: Duration::from_millis(250),
            config: ConnectionConfig::default(),
            formulas: None,
            fits: |_| true,
            by_avatar: false,
            extension: None,
        }
    }
    /// Sets the outputs and their formulas: `formulas()` of the enum that `blendshape-router-build`
    /// makes from a TOML file.
    pub fn with_formulas(mut self, formulas: &'static Formulas) -> Self {
        self.formulas = Some(formulas);
        self
    }
    /// Only for the protocol crates of this project: the receiver takes only a part of the outputs.
    #[doc(hidden)]
    pub fn internal_only(mut self, fits: fn(OutputId) -> bool) -> Self {
        self.fits = fits;
        self
    }
    /// Only for the protocol crates of this project: `Handle::extension` gives this object back.
    #[doc(hidden)]
    pub fn internal_extension(mut self, extension: Arc<dyn Any + Send + Sync>) -> Self {
        self.extension = Some(extension);
        self
    }
    /// Only for the protocol crates of this project: the messages come later from
    /// `Handle::set_avatar`. With the extension like [`Setup::internal_extension`].
    #[doc(hidden)]
    pub fn internal_by_avatar(mut self, extension: Arc<dyn Any + Send + Sync>) -> Self {
        self.by_avatar = true;
        self.internal_extension(extension)
    }
    /// Sets the name.
    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = name.into();
        self
    }
    /// Sets how often unchanged values are sent again. Default: 250 ms.
    pub fn with_refresh(mut self, refresh: Duration) -> Self {
        self.refresh = refresh;
        self
    }
    /// Sets the first settings of the connection.
    pub fn with_config(mut self, config: ConnectionConfig) -> Self {
        self.config = config;
        self
    }
}
