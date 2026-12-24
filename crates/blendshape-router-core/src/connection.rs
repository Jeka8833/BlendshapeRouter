use crate::{ErrorCode, OutputId};
use std::net::SocketAddr;

/// Number of a connection inside one router. Never reused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ConnectionId(u64);

impl ConnectionId {
    /// From the number.
    pub const fn new(number: u64) -> Self {
        Self(number)
    }
    /// The number.
    pub const fn number(self) -> u64 {
        self.0
    }
}

/// Stable number of a protocol. The built-in protocols use 1 to 999, use a larger number for yours.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ProtocolId(i32);

impl ProtocolId {
    /// VRChat and ChilloutVR.
    pub const VRCHAT: Self = Self(1);
    /// iFacialMocap and Facemotion3D.
    pub const IFACIALMOCAP: Self = Self(2);
    /// MeowFace.
    pub const MEOWFACE: Self = Self(3);
    /// FoxyFace.
    pub const FOXYFACE: Self = Self(4);
    /// Live Link Face of Unreal Engine.
    pub const LIVELINK: Self = Self(5);
    /// Project Babble.
    pub const BABBLE: Self = Self(6);
    /// From the number.
    pub const fn new(number: i32) -> Self {
        Self(number)
    }
    /// The number.
    pub const fn number(self) -> i32 {
        self.0
    }
}

/// State of a connection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(i32)]
pub enum ConnectionState {
    /// Frames are sent.
    Active = 0,
    /// Waits for the avatar or for the avatar callback. Frames are not sent yet.
    Preparing = 1,
}

/// An open connection.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ConnectionInfo {
    /// The connection.
    pub id: ConnectionId,
    /// The protocol.
    pub protocol: ProtocolId,
    /// Name in the network, or an empty string.
    pub name: String,
    /// Where the data is sent.
    pub address: SocketAddr,
    /// The state.
    pub state: ConnectionState,
    /// The current avatar, only for VRChat.
    pub avatar_id: Option<String>,
}

/// Question to the connection filter: may the library send data to this program?
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct ConnectionRequest {
    /// The protocol.
    pub protocol: ProtocolId,
    /// Name in the network, or an empty string.
    pub name: String,
    /// Address of the program.
    pub address: SocketAddr,
    /// The program runs on this computer.
    pub this_computer: bool,
}

/// Answer of the connection filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum Decision {
    /// Do not connect.
    Deny = 0,
    /// Connect.
    Allow = 1,
}

/// Question to the avatar callback: which settings does this avatar need?
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct AvatarRequest {
    /// The connection.
    pub connection: ConnectionId,
    /// ID of the avatar as the game reports it.
    pub avatar_id: String,
    /// Outputs that the avatar has and the library can send.
    pub outputs: Vec<OutputId>,
}

/// Kind of an [`Event`]. New kinds can appear: ignore the ones you do not know.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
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
#[derive(Clone, Debug)]
#[non_exhaustive]
pub struct Event {
    /// What happened.
    pub kind: EventKind,
    /// The connection, if there is one.
    pub connection: Option<ConnectionId>,
    /// The protocol, if it is known.
    pub protocol: Option<ProtocolId>,
    /// Name of the program, or an empty string.
    pub name: String,
    /// Address of the program, if it is known.
    pub address: Option<SocketAddr>,
    /// The avatar, only for [`EventKind::AvatarChanged`].
    pub avatar_id: Option<String>,
    /// The error, only for [`EventKind::Failed`].
    pub error: Option<ErrorCode>,
    /// Text for a human.
    pub message: String,
}

/// Counters of a connection since it was opened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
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
