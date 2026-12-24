use crate::{OscType, VrchatOutput, avatar};
use blendshape_router_core::internal::{InputState, Layout, View, ViewMessage};
use blendshape_router_core::{
    Chain, ConnectionConfig, OutputId, Parameter, Result, SourceId, Timestamp,
};
use std::sync::{Mutex, MutexGuard, PoisonError};

/// A parameter that the avatar has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AvatarParameter {
    /// Full name, for example `/avatar/parameters/FT/v2/JawOpen`. The part before the name of the
    /// parameter can be anything.
    pub address: String,
    /// Its type.
    pub value_type: OscType,
}

/// A parameter whose value the calculator gives.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CalculatedParameter {
    /// The address from [`AvatarParameter`].
    pub address: String,
    /// Its type.
    pub value_type: OscType,
    /// The output it belongs to.
    pub output: OutputId,
}

/// Result of one frame.
#[derive(Clone, Debug, PartialEq)]
#[non_exhaustive]
pub struct CalculatedFrame {
    /// Time of the frame, exactly as given.
    pub time: Timestamp,
    /// Values in the order of [`VrchatCalculator::parameters`]. For a bool: 0 or 1.
    pub values: Vec<f32>,
}

/// Calculates avatar parameters without any network and threads, for programs that have their own.
#[derive(Default)]
pub struct VrchatCalculator {
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    input: InputState,
    config: ConnectionConfig,
    avatar: Vec<AvatarParameter>,
    layout: Layout,
    /// `None`: there is no avatar yet.
    view: Option<View>,
}

impl State {
    fn calculate(
        &mut self,
        source: SourceId,
        time: Timestamp,
        values: &[f32],
    ) -> Result<CalculatedFrame> {
        self.input.submit(source, time, values)?;
        let Some(view) = &mut self.view else {
            return Ok(CalculatedFrame { time, values: Vec::new() });
        };
        view.calculate(self.input.inputs(), time);
        Ok(CalculatedFrame { time, values: view.values().to_vec() })
    }

    fn configure(&mut self, config: ConnectionConfig) -> Result<()> {
        // Only the smoothing: the solver keeps its state.
        let same = self.config.clone().with_smoothing(config.gain(), config.drift())? == config;
        match &mut self.view {
            Some(view) if same => view.calculator().set_smoothing(config.gain(), config.drift()),
            _ => self.view = Some(View::new(VrchatOutput::formulas(), &self.layout, &config)?),
        }
        self.config = config;
        Ok(())
    }
}

impl VrchatCalculator {
    /// Creates a calculator without an avatar.
    pub fn new() -> Self {
        Self::default()
    }
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
    /// Sets the avatar and its settings. The matrices are built inside this call. After an error the
    /// old avatar stays.
    pub fn set_avatar(
        &self,
        parameters: &[AvatarParameter],
        config: ConnectionConfig,
    ) -> Result<()> {
        let list = parameters.iter();
        let list = list.map(|p| (p.address.as_str(), std::slice::from_ref(&p.value_type)));
        let layout = avatar::layout(&list.collect::<Vec<_>>());
        let view = View::new(VrchatOutput::formulas(), &layout, &config)?;
        let mut state = self.lock();
        state.avatar = parameters.to_vec();
        (state.config, state.layout, state.view) = (config, layout, Some(view));
        Ok(())
    }
    /// Replaces the settings and keeps the avatar. After an error the old settings stay.
    pub fn configure(&self, config: ConnectionConfig) -> Result<()> {
        self.lock().configure(config)
    }
    /// The settings.
    pub fn config(&self) -> ConnectionConfig {
        self.lock().config.clone()
    }
    /// Parameters of the avatar that get values. The order stays until the avatar or the settings
    /// change. The face tracking of VRChat itself, `/tracking/face/v1` with the type `Blob`, gives one
    /// entry for every key: `output - VrchatOutput::NativeFaceEyeLookOutRight` is the byte in the
    /// message, and the byte is `value * 255`. A key that is absent is 0.
    pub fn parameters(&self) -> Vec<CalculatedParameter> {
        let state = self.lock();
        let messages = state.view.as_ref().map_or(&[][..], |v| v.messages());
        let parameter = |message: &ViewMessage| {
            // Behind the list: the keys of the face, all in one message.
            let found = state.avatar.get(message.tag as usize);
            let (address, value_type) =
                found.map_or((avatar::FACE, OscType::Blob), |p| (p.address.as_str(), p.value_type));
            CalculatedParameter { address: address.into(), value_type, output: message.output }
        };
        messages.iter().map(parameter).collect()
    }
    /// See [`Router::add_source`](blendshape_router_core::Router::add_source).
    pub fn add_source(&self, parameters: &[Parameter]) -> Result<SourceId> {
        self.lock().input.add_source(parameters)
    }
    /// Gives a frame with the current time and returns the result.
    pub fn calculate(&self, source: SourceId, values: &[f32]) -> Result<CalculatedFrame> {
        let mut state = self.lock();
        let time = state.input.next_time(Timestamp::now());
        state.calculate(source, time, values)
    }
    /// Gives a frame with the time of capture and returns the result. Any clock that does not go back
    /// fits, so a recording can be calculated too.
    pub fn calculate_at(
        &self,
        source: SourceId,
        time: Timestamp,
        values: &[f32],
    ) -> Result<CalculatedFrame> {
        self.lock().calculate(source, time, values)
    }
    /// See [`Router::clear`](blendshape_router_core::Router::clear).
    pub fn clear(&self, parameters: &[Parameter]) -> Result<()> {
        self.lock().input.clear(parameters);
        Ok(())
    }
    /// See [`Router::clear_all`](blendshape_router_core::Router::clear_all).
    pub fn clear_all(&self) -> Result<()> {
        self.clear(&Parameter::ALL)
    }
    /// See [`Router::set_chain`](blendshape_router_core::Router::set_chain).
    pub fn set_chain(&self, parameters: &[Parameter], chain: Chain) -> Result<()> {
        self.lock().input.set_chain(parameters, chain)
    }
    /// See [`Router::chain`](blendshape_router_core::Router::chain).
    pub fn chain(&self, parameter: Parameter) -> Result<Chain> {
        Ok(self.lock().input.chain(parameter))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use blendshape_router_core::ErrorCode;

    #[test]
    fn any_clock_that_does_not_go_back_fits() {
        let calculator = VrchatCalculator::new();
        let source = calculator.add_source(&[Parameter::JawOpen]).unwrap();
        let at = |nanos| calculator.calculate_at(source, Timestamp::from_nanos(nanos), &[0.5]);
        assert_eq!(at(5).unwrap().time, Timestamp::from_nanos(5));
        assert_eq!(at(i64::MAX / 2).unwrap().time.as_nanos(), i64::MAX / 2);
        assert_eq!(at(6).unwrap_err().code(), ErrorCode::InvalidTime);
        // Without a time the frame is never rejected.
        assert_eq!(calculator.calculate(source, &[0.5]).unwrap().time.as_nanos(), i64::MAX / 2 + 1);
    }
}
