//! Core of BlendshapeRouter: inputs, processing chains, formulas, solver and the router itself.
//!
//!
//! The way of a frame: `input` (checks, chains, eyes) -> `shared` (all connections) -> `worker` (the thread
//! of one connection) -> `view` and `calculator` (solver, formulas) -> `delivery` (what is sent) -> a
//! [`Protocol`].

// The generator in `testing` names the library from the outside.
#[cfg(test)]
extern crate self as blendshape_router_core;

mod calculator;
mod chain;
mod clock;
mod config;
mod connection;
mod delivery;
mod error;
mod formula;
mod input;
mod matrix;
mod one_euro;
mod output;
mod parameter;
mod plan;
mod protocol;
mod rotation;
mod router;
mod shared;
mod solver;
mod steps;
mod threads;
mod value;
mod view;
mod worker;

pub use chain::{Chain, Step};
pub use clock::Timestamp;
pub use config::{ConnectionConfig, DisableMode, DisabledOutput, OutputPart, SolverMode};
pub use connection::{
    AvatarRequest, ConnectionId, ConnectionInfo, ConnectionRequest, ConnectionState, Decision,
    Diagnostics, Event, EventKind, ProtocolId,
};
pub use error::{Error, ErrorCode, Result};
pub use formula::Formulas;
pub use input::SourceId;
pub use one_euro::{OneEuro, RotationOneEuro};
pub use output::{OutputId, OutputInfo};
pub use parameter::Parameter;
pub use protocol::{Delivery, Packet, Protocol, Setup};
pub use router::Router;
pub use steps::{Calibration, Curve, NoiseFilter, RotationCalibration};
pub use value::{Quaternion, gaze_to_quaternion};

/// Not a part of the public API: used by the crates of this project and by the code that
/// `blendshape-router-build` generates. It can change in any version.
#[doc(hidden)]
pub mod internal {
    pub use crate::calculator::Calculator;
    pub use crate::formula::{Formula, Inputs, OutputFormula, Variable};
    pub use crate::input::InputState;
    pub use crate::matrix::movement;
    pub use crate::plan::Selected;
    pub use crate::rotation::{Axis, EulerOrder};
    pub use crate::shared::{Handle, is_this_computer};
    pub use crate::threads::Job;
    pub use crate::view::{Layout, Message, Show, View, ViewMessage};
    pub use crate::worker::PacketMessage;
}
