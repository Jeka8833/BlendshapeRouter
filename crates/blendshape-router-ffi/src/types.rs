use crate::error::{RouterError, guard, invalid};
use crate::{Output, Parameter};
use blendshape_router_core as core;
use boltffi::*;
use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

pub(crate) fn parameter(p: core::Parameter) -> Option<Parameter> {
    Parameter::from_number(p.number())
}

pub(crate) fn core_parameters(list: &[Parameter]) -> Result<Vec<core::Parameter>, RouterError> {
    list.iter()
        .map(|p| {
            core::Parameter::from_number(*p as i32).ok_or_else(|| invalid("unknown parameter"))
        })
        .collect()
}

/// Rotation. Order of the components: x, y, z, w.
#[data]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Quaternion {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl From<core::Quaternion> for Quaternion {
    fn from(q: core::Quaternion) -> Self {
        Self { x: q.x, y: q.y, z: q.z, w: q.w }
    }
}

/// Kind of a processing step.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum StepKind {
    /// Values: minimum, neutral, maximum.
    Calibration = 1,
    /// Values: input 1, output 1, input 2, output 2 and so on.
    Curve = 2,
    /// Values: minimum cutoff, beta, derivative cutoff.
    OneEuro = 3,
    /// Values: threshold.
    NoiseFilter = 4,
    /// Values: x, y, z, w of the neutral rotation, gain.
    RotationCalibration = 5,
    /// Values: minimum cutoff, beta, derivative cutoff.
    RotationOneEuro = 6,
}

/// One step of a processing chain. Create it with the functions, for example `one_euro`. The kind
/// and the values are enough to save a step and to create it again.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub kind: StepKind,
    pub values: Vec<f64>,
}

impl Step {
    fn checked(kind: StepKind, values: Vec<f64>) -> Result<Step, RouterError> {
        let step = Step { kind, values };
        step.add_to(core::Chain::new())?;
        Ok(step)
    }

    pub(crate) fn add_to(&self, chain: core::Chain) -> Result<core::Chain, RouterError> {
        let v = self.values.as_slice();
        Ok(match (self.kind, v) {
            (StepKind::Calibration, &[a, b, c]) => chain.number(core::Calibration::new(a, b, c)?),
            (StepKind::Curve, _) if v.len().is_multiple_of(2) => {
                let points: Vec<_> = v.as_chunks::<2>().0.iter().map(|p| (p[0], p[1])).collect();
                chain.number(core::Curve::new(&points)?)
            }
            (StepKind::OneEuro, &[a, b, c]) => chain.number(core::OneEuro::new(a, b, c)?),
            (StepKind::NoiseFilter, &[a]) => chain.number(core::NoiseFilter::new(a)?),
            (StepKind::RotationCalibration, &[x, y, z, w, gain]) => {
                let q = core::Quaternion::new(x as f32, y as f32, z as f32, w as f32);
                chain.rotation(core::RotationCalibration::new(q, gain)?)
            }
            (StepKind::RotationOneEuro, &[a, b, c]) => {
                chain.rotation(core::RotationOneEuro::new(a, b, c)?)
            }
            _ => return Err(invalid("wrong number of values for this step")),
        })
    }
}

#[data(impl)]
impl Step {
    /// Activation by three points: minimum gives -1, neutral gives 0, maximum gives 1.
    pub fn calibration(minimum: f64, neutral: f64, maximum: f64) -> Result<Self, RouterError> {
        guard(|| Step::checked(StepKind::Calibration, vec![minimum, neutral, maximum]))
    }
    /// Monotonic curve through the points (`inputs[i]`, `outputs[i]`).
    pub fn curve(inputs: Vec<f64>, outputs: Vec<f64>) -> Result<Self, RouterError> {
        guard(|| {
            if inputs.len() != outputs.len() {
                return Err(invalid("a curve needs as many inputs as outputs"));
            }
            let values = inputs.iter().zip(&outputs).flat_map(|(i, o)| [*i, *o]).collect();
            Step::checked(StepKind::Curve, values)
        })
    }
    /// One Euro filter for numbers. Usual start: 1, 0, 1.
    pub fn one_euro(
        minimum_cutoff: f64,
        beta: f64,
        derivative_cutoff: f64,
    ) -> Result<Self, RouterError> {
        guard(|| Step::checked(StepKind::OneEuro, vec![minimum_cutoff, beta, derivative_cutoff]))
    }
    /// Removes small trembling. The threshold is 1.5 to 2 times the noise level. Tuned for 60 frames
    /// per second, the time between frames is not used.
    pub fn noise_filter(threshold: f64) -> Result<Self, RouterError> {
        guard(|| Step::checked(StepKind::NoiseFilter, vec![threshold]))
    }
    /// Activation for rotations: the neutral rotation and the gain of the angle.
    pub fn rotation_calibration(neutral: Quaternion, gain: f64) -> Result<Self, RouterError> {
        let q = [neutral.x, neutral.y, neutral.z, neutral.w].map(f64::from);
        guard(|| Step::checked(StepKind::RotationCalibration, vec![q[0], q[1], q[2], q[3], gain]))
    }
    /// One Euro filter for rotations. Usual start: 1, 0, 1.
    pub fn rotation_one_euro(
        minimum_cutoff: f64,
        beta: f64,
        derivative_cutoff: f64,
    ) -> Result<Self, RouterError> {
        let values = vec![minimum_cutoff, beta, derivative_cutoff];
        guard(|| Step::checked(StepKind::RotationOneEuro, values))
    }
}

pub(crate) fn core_chain(steps: &[Step]) -> Result<core::Chain, RouterError> {
    steps.iter().try_fold(core::Chain::new(), |chain, step| step.add_to(chain))
}

/// Processing steps as the application gave them, to read them back.
#[derive(Default)]
pub(crate) struct ChainMemory(Mutex<HashMap<i32, Vec<Step>>>);

impl ChainMemory {
    pub(crate) fn set(&self, parameters: &[Parameter], steps: &[Step]) {
        let mut memory = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        for parameter in parameters {
            memory.insert(*parameter as i32, steps.to_vec());
        }
    }
    pub(crate) fn get(&self, parameter: Parameter) -> Vec<Step> {
        let memory = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        memory.get(&(parameter as i32)).cloned().unwrap_or_default()
    }
}

/// Description of an output.
#[data]
#[derive(Clone, Debug)]
pub struct OutputInfo {
    pub output: Output,
    /// Name in the protocol, for example `v2/JawOpen`.
    pub name: String,
    pub minimum: f32,
    pub maximum: f32,
    /// Value of a neutral face. The upper half is above it, the lower half is below it.
    pub neutral: f32,
    /// Shapes that move the value up. Empty: there is no upper half.
    pub upper: Vec<Parameter>,
    /// Shapes that move the value down. Empty: there is no lower half.
    pub lower: Vec<Parameter>,
}

/// Importance of a log record.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum LogLevel {
    Off = 0,
    Error = 1,
    Warning = 2,
    Information = 3,
    Debug = 4,
}

/// A log record.
#[data]
#[derive(Clone, Debug)]
pub struct LogRecord {
    /// Time of the computer when it was written: nanoseconds since the Unix epoch, UTC.
    pub unix_time_ns: i64,
    pub level: LogLevel,
    pub message: String,
}
