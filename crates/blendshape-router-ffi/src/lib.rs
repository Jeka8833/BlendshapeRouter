//! BoltFFI layer for C#, Java and Python. Only conversions, no logic.
//!
//! BoltFFI does not catch panics, so every exported function goes through `error::guard`.
#![allow(missing_docs, reason = "exported items are documented, the generated ones cannot be")]
#![allow(clippy::new_without_default, reason = "only the generated bindings create the objects")]

use boltffi::*;

// Components, see `[features]` in Cargo.toml.
#[cfg(not(any(feature = "vrcft", feature = "general")))]
compile_error!("choose at least one component: `vrcft`, `vrcft-network` or `general`");

#[cfg(feature = "vrcft")]
mod calculator;
#[cfg(any(feature = "vrcft-network", feature = "general"))]
mod connection;
mod error;
#[cfg(feature = "general")]
mod general;
mod journal;
mod options;
mod output;
mod parameter;
#[cfg(any(feature = "vrcft-network", feature = "general"))]
mod router;
mod types;
#[cfg(feature = "vrcft-network")]
mod vrchat;

#[cfg(feature = "vrcft")]
pub use calculator::*;
#[cfg(any(feature = "vrcft-network", feature = "general"))]
pub use connection::*;
pub use error::{ErrorCode, RouterError};
#[cfg(feature = "general")]
pub use general::*;
pub use options::*;
pub use output::Output;
pub use parameter::Parameter;
#[cfg(any(feature = "vrcft-network", feature = "general"))]
pub use router::*;
pub use types::*;
#[cfg(feature = "vrcft-network")]
pub use vrchat::*;

boltffi::scaffolding!();

/// Version of the native library.
#[export]
pub fn version() -> String {
    env!("CARGO_PKG_VERSION").to_string()
}

/// The current moment of the monotonic clock in nanoseconds, for `submit_at`. Changing the time of the
/// computer does not affect it. It is the clock of the operating system: QueryPerformanceCounter on
/// Windows, CLOCK_MONOTONIC on Linux, CLOCK_UPTIME_RAW on macOS.
#[export]
pub fn now_ns() -> i64 {
    blendshape_router_core::Timestamp::now().as_nanos()
}

/// Turns a gaze (x right, y up, both -1 to 1) into an eye rotation.
#[export]
pub fn gaze_to_quaternion(x: f32, y: f32) -> Result<Quaternion, RouterError> {
    error::guard(|| Ok(blendshape_router_core::gaze_to_quaternion(x, y)?.into()))
}

/// The 88 shapes of Unified Expressions, in the order of VRCFaceTracking.
#[export]
pub fn unified_expressions() -> Vec<Parameter> {
    blendshape_router_core::Parameter::unified_expressions()
        .iter()
        .filter_map(|p| types::parameter(*p))
        .collect()
}

/// Describes an output: its name, range and the shapes in each half.
#[export]
pub fn output_info(output: Output) -> Result<OutputInfo, RouterError> {
    error::guard(|| {
        let formulas = [
            #[cfg(feature = "vrcft")]
            blendshape_router_vrcft::VrchatOutput::formulas(),
            #[cfg(feature = "general")]
            blendshape_router_general::IfacialmocapOutput::formulas(),
            #[cfg(feature = "general")]
            blendshape_router_general::MeowfaceOutput::formulas(),
            #[cfg(feature = "general")]
            blendshape_router_general::FoxyfaceOutput::formulas(),
            #[cfg(feature = "general")]
            blendshape_router_general::LivelinkOutput::formulas(),
            #[cfg(feature = "general")]
            blendshape_router_general::BabbleOutput::formulas(),
        ];
        let id = blendshape_router_core::OutputId::new(output as i32);
        let found = formulas.iter().find_map(|f| f.info(id));
        let info = found.ok_or_else(|| error::invalid("unknown output"))?;
        let shapes = |list: Vec<_>| list.into_iter().filter_map(types::parameter).collect();
        Ok(OutputInfo {
            output,
            name: info.name,
            minimum: info.minimum,
            maximum: info.maximum,
            neutral: info.neutral,
            upper: shapes(info.upper),
            lower: shapes(info.lower),
        })
    })
}

/// Takes up to `maximum` log records from the queue, oldest first.
#[export]
pub fn poll_log(maximum: u32) -> Vec<LogRecord> {
    journal::poll(maximum as usize)
}

/// Sets the least important level that goes to the log queue. Default: warnings.
#[export]
pub fn set_log_level(level: LogLevel) {
    journal::set_level(level);
}
