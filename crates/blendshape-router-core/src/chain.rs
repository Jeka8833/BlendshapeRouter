//! Processing chain of a parameter: ordered activation functions and filters.
use crate::steps::Calibration;
use crate::{Error, ErrorCode, Parameter, Quaternion, Result, Timestamp};
use std::any::Any;
use std::fmt;
use std::sync::Arc;

/// One step of a processing chain: an activation function or a filter.
///
/// `V` is `f64` for numbers and [`Quaternion`] for rotations. Every parameter gets its own copy of
/// the step, so a step can keep its state in its fields.
///
/// ```
/// use blendshape_router_core::{Chain, Step, Timestamp};
///
/// /// Moves half of the way to the new value.
/// #[derive(Clone, Default)]
/// struct Half(Option<f64>);
///
/// impl Step<f64> for Half {
///     fn apply(&mut self, value: f64, _time: Timestamp) -> f64 {
///         let last = self.0.unwrap_or(value);
///         *self.0.insert((last + value) / 2.0)
///     }
///     fn reset(&mut self) {
///         self.0 = None; // the next value must pass unchanged
///     }
/// }
///
/// let chain = Chain::new().number(Half::default());
/// # let (router, jaw) = (blendshape_router_core::Router::new(), blendshape_router_core::Parameter::JawOpen);
/// # router.set_chain(&[jaw], chain).unwrap();
/// ```
pub trait Step<V>: Send {
    /// Processes one value. `time` is the time of the frame.
    fn apply(&mut self, value: V, time: Timestamp) -> V;
    /// Forgets the state. The next value must pass a filter unchanged.
    fn reset(&mut self) {}
}

pub(crate) fn invalid<T>(message: &str) -> Result<T> {
    Err(Error::new(ErrorCode::InvalidArgument, message))
}

type Factory<V> = Arc<dyn Fn() -> Box<dyn Step<V>> + Send + Sync>;

#[derive(Clone)]
enum Entry {
    Number(Factory<f64>),
    Rotation(Factory<Quaternion>),
    /// The only step that depends on the parameter: its lower side needs a sign.
    Calibration(Calibration),
}

/// Ordered list of steps for a parameter. Empty by default: the value does not change.
#[derive(Clone, Default)]
pub struct Chain {
    steps: Vec<Entry>,
}

impl Chain {
    /// An empty chain.
    pub fn new() -> Self {
        Self::default()
    }
    /// Adds a step for numbers.
    pub fn number(mut self, step: impl Step<f64> + Clone + Sync + 'static) -> Self {
        self.steps.push(match (&step as &dyn Any).downcast_ref::<Calibration>() {
            Some(calibration) => Entry::Calibration(*calibration),
            None => Entry::Number(Arc::new(move || Box::new(step.clone()))),
        });
        self
    }
    /// Adds a step for rotations.
    pub fn rotation(mut self, step: impl Step<Quaternion> + Clone + Sync + 'static) -> Self {
        self.steps.push(Entry::Rotation(Arc::new(move || Box::new(step.clone()))));
        self
    }
    /// Number of steps.
    pub fn len(&self) -> usize {
        self.steps.len()
    }
    /// Whether the chain has no steps.
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The steps with their own state for one parameter. `None` if a step does not fit.
    pub(crate) fn start(&self, parameter: Parameter) -> Option<RunningChain> {
        let steps = self.steps.iter();
        if parameter.is_rotation() {
            let rotation = |entry: &Entry| match entry {
                Entry::Rotation(factory) => Some(factory()),
                _ => None,
            };
            return steps.map(rotation).collect::<Option<_>>().map(RunningChain::Rotation);
        }
        let signed = parameter.range().0 < 0.0;
        let number = |entry: &Entry| match entry {
            Entry::Number(factory) => Some(factory()),
            Entry::Calibration(c) => {
                Some(Box::new(if signed { *c } else { c.upper() }) as Box<dyn Step<f64>>)
            }
            Entry::Rotation(_) => None,
        };
        steps.map(number).collect::<Option<_>>().map(RunningChain::Number)
    }
}

impl fmt::Debug for Chain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Chain({} steps)", self.steps.len())
    }
}

/// The steps of one parameter with their state.
pub(crate) enum RunningChain {
    Number(Vec<Box<dyn Step<f64>>>),
    Rotation(Vec<Box<dyn Step<Quaternion>>>),
}

impl RunningChain {
    pub(crate) fn number(&mut self, value: f64, time: Timestamp) -> f64 {
        match self {
            Self::Number(steps) => steps.iter_mut().fold(value, |v, step| step.apply(v, time)),
            Self::Rotation(_) => value,
        }
    }
    pub(crate) fn rotation(&mut self, value: Quaternion, time: Timestamp) -> Quaternion {
        match self {
            Self::Rotation(steps) => steps.iter_mut().fold(value, |v, step| step.apply(v, time)),
            Self::Number(_) => value,
        }
    }
    pub(crate) fn reset(&mut self) {
        match self {
            Self::Number(steps) => steps.iter_mut().for_each(|step| step.reset()),
            Self::Rotation(steps) => steps.iter_mut().for_each(|step| step.reset()),
        }
    }
}

impl fmt::Debug for RunningChain {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RunningChain")
    }
}
