use crate::error::{RouterError, guard};
use crate::types::{ChainMemory, core_chain, core_parameters};
use crate::{ConnectionConfig, Output, Parameter, Step};
use blendshape_router_core as core;
use blendshape_router_vrcft as vrcft;
use boltffi::*;

/// Type of an OSC value.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OscType {
    Bool = 1,
    Int32 = 2,
    Float32 = 3,
    Text = 4,
    /// Bytes. Only the face tracking of VRChat itself has it, `/tracking/face/v1`.
    Blob = 5,
}

/// A parameter that the avatar has.
#[data]
#[derive(Clone, Debug)]
pub struct AvatarParameter {
    /// Full name, for example `/avatar/parameters/FT/v2/JawOpen`.
    pub address: String,
    pub value_type: OscType,
}

/// A parameter whose value the calculator gives.
#[data]
#[derive(Clone, Debug)]
pub struct CalculatedParameter {
    /// The address from `AvatarParameter`.
    pub address: String,
    pub value_type: OscType,
    /// The output it belongs to.
    pub output: Output,
}

/// Result of one frame.
#[data]
#[derive(Clone, Debug)]
pub struct CalculatedFrame {
    /// Time of the frame, exactly as given.
    pub time_ns: i64,
    /// Values in the order of `parameters()`. For a bool: 0 or 1.
    pub values: Vec<f32>,
}

impl From<vrcft::CalculatedFrame> for CalculatedFrame {
    fn from(frame: vrcft::CalculatedFrame) -> Self {
        Self { time_ns: frame.time.as_nanos(), values: frame.values }
    }
}

/// Calculates VRChat avatar parameters without any network and threads, for programs that have
/// their own, like VRCFaceTracking.
#[export]
pub struct VrchatCalculator {
    inner: vrcft::VrchatCalculator,
    chains: ChainMemory,
}

#[export]
impl VrchatCalculator {
    /// Creates a calculator without an avatar.
    pub fn new() -> Self {
        crate::journal::start();
        Self { inner: vrcft::VrchatCalculator::new(), chains: ChainMemory::default() }
    }
    /// Sets the avatar and its settings. The matrices are built inside this call, up to 5 ms.
    pub fn set_avatar(
        &self,
        parameters: Vec<AvatarParameter>,
        config: ConnectionConfig,
    ) -> Result<(), RouterError> {
        guard(|| {
            let parameters: Vec<_> = parameters
                .into_iter()
                .map(|p| vrcft::AvatarParameter {
                    address: p.address,
                    value_type: match p.value_type {
                        OscType::Bool => vrcft::OscType::Bool,
                        OscType::Int32 => vrcft::OscType::Int32,
                        OscType::Float32 => vrcft::OscType::Float32,
                        OscType::Text => vrcft::OscType::Text,
                        OscType::Blob => vrcft::OscType::Blob,
                    },
                })
                .collect();
            Ok(self.inner.set_avatar(&parameters, config.to_core()?)?)
        })
    }
    /// Replaces the settings and keeps the avatar.
    pub fn configure(&self, config: ConnectionConfig) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.configure(config.to_core()?)?))
    }
    /// The settings.
    pub fn config(&self) -> Result<ConnectionConfig, RouterError> {
        guard(|| Ok(ConnectionConfig::from_core(&self.inner.config())))
    }
    /// Parameters of the avatar that get values. The order stays until the avatar or the settings
    /// change.
    pub fn parameters(&self) -> Result<Vec<CalculatedParameter>, RouterError> {
        guard(|| {
            let parameters = self.inner.parameters().into_iter().filter_map(|p| {
                Some(CalculatedParameter {
                    address: p.address,
                    value_type: match p.value_type {
                        vrcft::OscType::Bool => OscType::Bool,
                        vrcft::OscType::Int32 => OscType::Int32,
                        vrcft::OscType::Text => OscType::Text,
                        vrcft::OscType::Blob => OscType::Blob,
                        _ => OscType::Float32,
                    },
                    output: Output::from_number(p.output.number())?,
                })
            });
            Ok(parameters.collect())
        })
    }
    /// Describes what one device gives and in which order. See `Router.add_source`.
    pub fn add_source(&self, parameters: Vec<Parameter>) -> Result<u32, RouterError> {
        guard(|| Ok(self.inner.add_source(&core_parameters(&parameters)?)?.number()))
    }
    /// Gives a frame with the current time and returns the result.
    pub fn calculate(&self, source: u32, values: &[f32]) -> Result<CalculatedFrame, RouterError> {
        // Not `calculate_at` with the current time: another thread could give a later frame before.
        guard(|| Ok(self.inner.calculate(core::SourceId::new(source), values)?.into()))
    }
    /// Gives a frame with the time of capture and returns the result. Any clock that never goes back
    /// is fine here, for example `now_ns()`.
    pub fn calculate_at(
        &self,
        source: u32,
        time_ns: i64,
        values: &[f32],
    ) -> Result<CalculatedFrame, RouterError> {
        guard(|| {
            let time = core::Timestamp::from_nanos(time_ns);
            Ok(self.inner.calculate_at(core::SourceId::new(source), time, values)?.into())
        })
    }
    /// Returns parameters to "no data".
    pub fn clear(&self, parameters: Vec<Parameter>) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.clear(&core_parameters(&parameters)?)?))
    }
    /// Returns all parameters to "no data".
    pub fn clear_all(&self) -> Result<(), RouterError> {
        guard(|| Ok(self.inner.clear_all()?))
    }
    /// Sets the processing steps of parameters. An empty list removes them.
    pub fn set_chain(
        &self,
        parameters: Vec<Parameter>,
        steps: Vec<Step>,
    ) -> Result<(), RouterError> {
        guard(|| {
            self.inner.set_chain(&core_parameters(&parameters)?, core_chain(&steps)?)?;
            self.chains.set(&parameters, &steps);
            Ok(())
        })
    }
    /// The processing steps of a parameter.
    pub fn chain(&self, parameter: Parameter) -> Result<Vec<Step>, RouterError> {
        guard(|| Ok(self.chains.get(parameter)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_frame_without_a_time_is_never_rejected() {
        let calculator = VrchatCalculator::new();
        let source = calculator.add_source(vec![Parameter::JawOpen]).unwrap();
        // The last frame is later than the clock.
        let later = core::Timestamp::now().as_nanos() + 3_600_000_000_000;
        calculator.calculate_at(source, later, &[0.5]).unwrap();
        assert_eq!(calculator.calculate(source, &[0.5]).unwrap().time_ns, later + 1);

        // Several threads: the time is taken in the same order as the frames.
        let calculator = VrchatCalculator::new();
        let source = calculator.add_source(vec![Parameter::JawOpen]).unwrap();
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    for _ in 0..5000 {
                        calculator.calculate(source, &[0.5]).unwrap();
                    }
                });
            }
        });
    }
}
