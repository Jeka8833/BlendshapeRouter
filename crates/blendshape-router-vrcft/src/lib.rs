//! VRChat and ChilloutVR.
//!
//! [`VrchatCalculator`] works without network. The feature `network` adds discovery, OSC and OSCQuery.

mod avatar;
mod calculator;
mod outputs {
    include!(concat!(env!("OUT_DIR"), "/vrchat.rs"));
}
#[cfg(feature = "network")]
mod network;

pub use calculator::{AvatarParameter, CalculatedFrame, CalculatedParameter, VrchatCalculator};
#[cfg(feature = "network")]
pub use network::{
    OscNode, OscReadResult, OscWrite, VrchatOptions, connect_vrchat, discover_vrchat, osc_nodes,
    osc_read, osc_write, osc_write_unchecked,
};
pub use outputs::VrchatOutput;

/// Type of an OSC value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(i32)]
pub enum OscType {
    /// True or false.
    Bool = 1,
    /// 32-bit integer.
    Int32 = 2,
    /// 32-bit floating-point number.
    Float32 = 3,
    /// Text.
    Text = 4,
    /// Bytes. Only the native face tracking of VRChat has it, `/tracking/face/v1`.
    Blob = 5,
}

/// An OSC value.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub enum OscValue {
    /// True or false.
    Bool(bool),
    /// 32-bit integer.
    Int32(i32),
    /// 32-bit floating-point number.
    Float32(f32),
    /// Text.
    Text(String),
}
