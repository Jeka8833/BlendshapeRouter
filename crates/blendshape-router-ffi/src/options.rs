//! Settings. They are records and not classes because a Python callback can return only a record.
//! Rules for 1.x: a new field goes to the end, has a default value and gets a `with_` method.
use crate::Output;
use crate::error::{RouterError, guard};
use blendshape_router_core as core;
use boltffi::*;

/// How the values for a connection are calculated.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum SolverMode {
    /// Smallest error, but outputs cannot move much faster than the input.
    Smooth = 0,
    /// Smallest error.
    Exact = 1,
    /// Only the formulas.
    Graph = 2,
}

/// Which part of an output is disabled.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum OutputPart {
    /// The whole output.
    Whole = 0,
    /// Values above the neutral value.
    Upper = 1,
    /// Values below the neutral value.
    Lower = 2,
}

/// What happens to the movement of a disabled output.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(i32)]
pub enum DisableMode {
    /// Other outputs imitate the movement.
    Replace = 0,
    /// The movement disappears.
    Remove = 1,
}

/// One disabled output.
#[data]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DisabledOutput {
    pub output: Output,
    pub part: OutputPart,
    pub mode: DisableMode,
}

/// Settings of one connection. Start with `defaults()` and change what you need.
#[data]
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectionConfig {
    pub disabled: Vec<DisabledOutput>,
    /// Outputs that the library does not switch off by itself.
    pub enabled: Vec<Output>,
    #[boltffi::default(SolverMode::Smooth)]
    pub mode: SolverMode,
    /// How many times faster than the fastest input an output can move.
    #[boltffi::default(1.5)]
    pub gain: f64,
    /// Additional speed per second.
    #[boltffi::default(2.0)]
    pub drift: f64,
}

#[data(impl)]
impl ConnectionConfig {
    /// The default settings.
    pub fn defaults() -> Self {
        Self {
            disabled: Vec::new(),
            enabled: Vec::new(),
            mode: SolverMode::Smooth,
            gain: 1.5,
            drift: 2.0,
        }
    }
    /// Sets the way of calculation.
    pub fn with_mode(&self, mode: SolverMode) -> ConnectionConfig {
        Self { mode, ..self.clone() }
    }
    /// Sets the smoothing: gain from 0 (default 1.5), drift per second above 0 (default 2).
    pub fn with_smoothing(&self, gain: f64, drift: f64) -> Result<ConnectionConfig, RouterError> {
        guard(|| {
            core::ConnectionConfig::new().with_smoothing(gain, drift)?;
            Ok(Self { gain, drift, ..self.clone() })
        })
    }
    /// Disables outputs or halves of them.
    pub fn with_disabled(
        &self,
        outputs: Vec<Output>,
        part: OutputPart,
        mode: DisableMode,
    ) -> ConnectionConfig {
        let mut config = self.clone();
        config.disabled.retain(|d| d.part != part || !outputs.contains(&d.output));
        config.disabled.extend(outputs.iter().map(|&output| DisabledOutput { output, part, mode }));
        config.enabled.retain(|o| part != OutputPart::Whole || !outputs.contains(o));
        config
    }
    /// Enables outputs again, with both halves. Also the ones that the library switches off by itself,
    /// like `/tracking/eye/EyesClosedAmount` of VRChat.
    pub fn with_enabled(&self, outputs: Vec<Output>) -> ConnectionConfig {
        let mut config = self.clone();
        config.disabled.retain(|d| !outputs.contains(&d.output));
        config.enabled.retain(|o| !outputs.contains(o));
        config.enabled.extend(outputs);
        config
    }
}

impl ConnectionConfig {
    pub(crate) fn to_core(&self) -> Result<core::ConnectionConfig, RouterError> {
        let mode = match self.mode {
            SolverMode::Smooth => core::SolverMode::Smooth,
            SolverMode::Exact => core::SolverMode::Exact,
            SolverMode::Graph => core::SolverMode::Graph,
        };
        let config =
            core::ConnectionConfig::new().with_mode(mode).with_smoothing(self.gain, self.drift)?;
        let config =
            config.with_enabled(self.enabled.iter().map(|o| core::OutputId::new(*o as i32)));
        Ok(self.disabled.iter().fold(config, |config, d| {
            let part = match d.part {
                OutputPart::Whole => core::OutputPart::Whole,
                OutputPart::Upper => core::OutputPart::Upper,
                OutputPart::Lower => core::OutputPart::Lower,
            };
            let mode = match d.mode {
                DisableMode::Replace => core::DisableMode::Replace,
                DisableMode::Remove => core::DisableMode::Remove,
            };
            config.with_disabled([core::OutputId::new(d.output as i32)], part, mode)
        }))
    }

    pub(crate) fn from_core(config: &core::ConnectionConfig) -> Self {
        let disabled = config.disabled().iter().filter_map(|d| {
            Some(DisabledOutput {
                output: Output::from_number(d.output.number())?,
                part: match d.part {
                    core::OutputPart::Whole => OutputPart::Whole,
                    core::OutputPart::Upper => OutputPart::Upper,
                    core::OutputPart::Lower => OutputPart::Lower,
                },
                mode: match d.mode {
                    core::DisableMode::Replace => DisableMode::Replace,
                    core::DisableMode::Remove => DisableMode::Remove,
                },
            })
        });
        Self {
            disabled: disabled.collect(),
            enabled: config
                .enabled()
                .iter()
                .filter_map(|o| Output::from_number(o.number()))
                .collect(),
            mode: match config.mode() {
                core::SolverMode::Exact => SolverMode::Exact,
                core::SolverMode::Graph => SolverMode::Graph,
                _ => SolverMode::Smooth,
            },
            gain: config.gain(),
            drift: config.drift(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The record is the only thing that a binding sees, so it must keep everything.
    #[test]
    fn settings_come_back_unchanged() {
        let mut outputs = (0..9999).filter_map(Output::from_number);
        let (first, second) = (outputs.next().unwrap(), outputs.next().unwrap());
        let same = |config: &ConnectionConfig| {
            assert_eq!(ConnectionConfig::from_core(&config.to_core().unwrap()), *config);
        };
        let start = ConnectionConfig::defaults().with_mode(SolverMode::Exact);
        let start = start.with_smoothing(0.5, 3.0).unwrap();
        same(&start);
        let disabled =
            start.with_disabled(vec![first, second], OutputPart::Whole, DisableMode::Remove);
        same(&disabled);
        let enabled = disabled.with_enabled(vec![first]);
        same(&enabled);
        assert_eq!((enabled.disabled.len(), &enabled.enabled), (1, &vec![first]));
        // A half stays enabled by hand, the whole output does not.
        let half = enabled.with_disabled(vec![first], OutputPart::Lower, DisableMode::Replace);
        same(&half);
        assert_eq!(half.enabled, [first]);
        let whole = half.with_disabled(vec![first], OutputPart::Whole, DisableMode::Replace);
        same(&whole);
        assert!(whole.enabled.is_empty());
    }
}
