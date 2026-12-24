//! What the router tells about its connections.
use crate::error::ErrorCode;
use blendshape_router_core as core;
use boltffi::*;

/// A protocol. New protocols can appear.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum Protocol {
    /// VRChat and ChilloutVR.
    Vrchat = 1,
    /// iFacialMocap and Facemotion3D.
    Ifacialmocap = 2,
    /// MeowFace.
    Meowface = 3,
    /// FoxyFace.
    Foxyface = 4,
    /// Live Link Face of Unreal Engine.
    Livelink = 5,
    /// Project Babble.
    Babble = 6,
}

pub(crate) fn protocol(p: core::ProtocolId) -> Protocol {
    match p.number() {
        2 => Protocol::Ifacialmocap,
        3 => Protocol::Meowface,
        4 => Protocol::Foxyface,
        5 => Protocol::Livelink,
        6 => Protocol::Babble,
        _ => Protocol::Vrchat,
    }
}

/// State of a connection. New states can appear.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum ConnectionState {
    /// Frames are sent.
    Active = 0,
    /// Waits for the avatar or for the avatar callback. Frames are not sent yet.
    Preparing = 1,
}

/// An open connection.
#[data]
#[derive(Clone, Debug)]
pub struct ConnectionInfo {
    /// Number for the methods of the router. Never reused.
    pub id: u64,
    pub protocol: Protocol,
    /// Name in the network, or an empty string.
    pub name: String,
    /// Where the data is sent, `ip:port`.
    pub address: String,
    pub state: ConnectionState,
    /// The current avatar, only for VRChat.
    pub avatar_id: Option<String>,
}

impl From<core::ConnectionInfo> for ConnectionInfo {
    fn from(c: core::ConnectionInfo) -> Self {
        Self {
            id: c.id.number(),
            protocol: protocol(c.protocol),
            name: c.name,
            address: c.address.to_string(),
            state: match c.state {
                core::ConnectionState::Preparing => ConnectionState::Preparing,
                _ => ConnectionState::Active,
            },
            avatar_id: c.avatar_id,
        }
    }
}

/// Kind of an event. New kinds can appear: ignore the ones you do not know.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum EventKind {
    /// A connection is open.
    Connected = 1,
    /// The filter denied a program that was found.
    Denied = 2,
    /// A connection is lost or closed.
    Disconnected = 3,
    /// The avatar has changed.
    AvatarChanged = 4,
    /// Something failed. See the error code and the message.
    Failed = 5,
    /// The queue was full and older events are lost.
    EventsLost = 6,
}

/// Something that happened in the background.
#[data]
#[derive(Clone, Debug)]
pub struct Event {
    pub kind: EventKind,
    /// The connection, if there is one.
    pub connection: Option<u64>,
    /// The protocol, if it is known.
    pub protocol: Option<Protocol>,
    /// Name of the program, or an empty string.
    pub name: String,
    /// Address of the program, or an empty string.
    pub address: String,
    /// The avatar, only for `AvatarChanged`.
    pub avatar_id: Option<String>,
    /// The error, only for `Failed`.
    pub error: Option<ErrorCode>,
    /// Text for a human.
    pub message: String,
}

impl From<core::Event> for Event {
    fn from(e: core::Event) -> Self {
        Self {
            kind: match e.kind {
                core::EventKind::Connected => EventKind::Connected,
                core::EventKind::Denied => EventKind::Denied,
                core::EventKind::Disconnected => EventKind::Disconnected,
                core::EventKind::AvatarChanged => EventKind::AvatarChanged,
                core::EventKind::EventsLost => EventKind::EventsLost,
                _ => EventKind::Failed,
            },
            connection: e.connection.map(|c| c.number()),
            protocol: e.protocol.map(protocol),
            name: e.name,
            address: e.address.map(|a| a.to_string()).unwrap_or_default(),
            avatar_id: e.avatar_id,
            error: e.error.map(crate::error::code),
            message: e.message,
        }
    }
}

/// Counters of a connection since it was opened.
#[data]
#[derive(Clone, Copy, Debug)]
pub struct Diagnostics {
    /// Frames that were calculated.
    pub frames: u64,
    /// Frames that were replaced by a newer one before the connection took them.
    pub skipped_frames: u64,
    /// Packets that were sent, with repeats.
    pub packets: u64,
    /// Packets that could not be sent.
    pub send_errors: u64,
    /// Frames for which the solver had to return the previous answer. Must stay 0.
    pub solver_failures: u64,
}
