use crate::{Error, ErrorCode, OutputId, Result};

/// How the values for a connection are calculated.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(i32)]
pub enum SolverMode {
    /// Smallest error, but outputs cannot move much faster than the input.
    #[default]
    Smooth = 0,
    /// Smallest error.
    Exact = 1,
    /// Only the formulas.
    Graph = 2,
}

/// Which part of an output is disabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum DisableMode {
    /// Other outputs imitate the movement.
    Replace = 0,
    /// The movement disappears.
    Remove = 1,
}

/// One disabled output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct DisabledOutput {
    /// The output.
    pub output: OutputId,
    /// The disabled part.
    pub part: OutputPart,
    /// What happens to the movement.
    pub mode: DisableMode,
}

/// Settings of one connection. Changing them rebuilds the matrices at most once.
#[derive(Clone, Debug, PartialEq)]
pub struct ConnectionConfig {
    mode: SolverMode,
    gain: f64,
    drift: f64,
    disabled: Vec<DisabledOutput>,
    enabled: Vec<OutputId>,
}

impl Default for ConnectionConfig {
    fn default() -> Self {
        Self {
            mode: SolverMode::Smooth,
            gain: 1.5,
            drift: 2.0,
            disabled: Vec::new(),
            enabled: Vec::new(),
        }
    }
}

impl ConnectionConfig {
    /// The default settings.
    pub fn new() -> Self {
        Self::default()
    }
    /// Sets the way of calculation. Default: [`SolverMode::Smooth`].
    pub fn with_mode(mut self, mode: SolverMode) -> Self {
        self.mode = mode;
        self
    }
    /// Sets the smoothing of [`SolverMode::Smooth`]: `gain` is how many times faster than the
    /// fastest input an output can move (from 0, default 1.5), `drift` is the additional speed per
    /// second (above 0, default 2).
    pub fn with_smoothing(mut self, gain: f64, drift: f64) -> Result<Self> {
        if !(gain.is_finite() && gain >= 0.0 && drift.is_finite() && drift > 0.0) {
            return Err(Error::new(
                ErrorCode::InvalidArgument,
                "gain must be finite and at least 0, drift must be finite and above 0",
            ));
        }
        (self.gain, self.drift) = (gain, drift);
        Ok(self)
    }
    /// Disables outputs or halves of them.
    pub fn with_disabled(
        mut self,
        outputs: impl IntoIterator<Item = impl Into<OutputId>>,
        part: OutputPart,
        mode: DisableMode,
    ) -> Self {
        for output in outputs {
            let output = output.into();
            self.disabled.retain(|d| d.output != output || d.part != part);
            self.disabled.push(DisabledOutput { output, part, mode });
            self.enabled.retain(|o| *o != output || part != OutputPart::Whole);
        }
        self
    }
    /// Enables outputs again, with both halves. Also the ones that the library switches off by itself,
    /// like `/tracking/eye/EyesClosedAmount` of VRChat.
    pub fn with_enabled(mut self, outputs: impl IntoIterator<Item = impl Into<OutputId>>) -> Self {
        for output in outputs {
            let output = output.into();
            self.disabled.retain(|d| d.output != output);
            if !self.enabled.contains(&output) {
                self.enabled.push(output);
            }
        }
        self
    }
    /// The way of calculation.
    pub fn mode(&self) -> SolverMode {
        self.mode
    }
    /// The smoothing gain.
    pub fn gain(&self) -> f64 {
        self.gain
    }
    /// The smoothing drift, per second.
    pub fn drift(&self) -> f64 {
        self.drift
    }
    /// The disabled outputs.
    pub fn disabled(&self) -> &[DisabledOutput] {
        &self.disabled
    }
    /// The outputs from [`with_enabled`](Self::with_enabled): the library does not switch them off by
    /// itself.
    pub fn enabled(&self) -> &[OutputId] {
        &self.enabled
    }
    /// The user has disabled the whole output.
    pub(crate) fn is_disabled(&self, output: OutputId) -> bool {
        let parts = || self.disabled.iter().filter(|d| d.output == output);
        parts().any(|d| d.part != OutputPart::Lower) && parts().any(|d| d.part != OutputPart::Upper)
    }
}
