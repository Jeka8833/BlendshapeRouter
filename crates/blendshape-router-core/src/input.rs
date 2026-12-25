//! The input side: sources, checks of a frame, the last value of every parameter and the values that
//! are calculated from others.
use crate::chain::RunningChain;
use crate::formula::{Inputs, NUMBERS, Variable};
use crate::rotation::{Axis, EulerOrder, Rotation};
use crate::{Chain, Error, ErrorCode, Parameter, Quaternion, Result, Timestamp};
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;

/// Number of a data source inside one router.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SourceId(u32);

impl SourceId {
    /// From the number.
    pub const fn new(number: u32) -> Self {
        Self(number)
    }
    /// The number.
    pub const fn number(self) -> u32 {
        self.0
    }
}

const COUNT: usize = Parameter::ALL.len();

/// Everything that the application gives. Shared by `Router` and `VrchatCalculator`.
#[derive(Debug)]
pub struct InputState {
    sources: Vec<Vec<Parameter>>,
    /// The chains as they were given.
    chains: HashMap<Parameter, Chain>,
    /// The same with their states. `None`: the value does not change.
    running: [Option<RunningChain>; COUNT],
    last_time: Option<Timestamp>,
    /// Time of the last value of every parameter.
    times: [Option<Timestamp>; COUNT],
    /// Whether there is data.
    present: [bool; COUNT],
    /// The values as given, 0 and "no rotation" without data.
    given: Inputs,
    pupils: PupilRange,
    /// The complete values for the formulas.
    inputs: Inputs,
}

impl Default for InputState {
    fn default() -> Self {
        Self {
            sources: Vec::new(),
            chains: HashMap::new(),
            running: [const { None }; COUNT],
            last_time: None,
            times: [None; COUNT],
            present: [false; COUNT],
            given: Inputs::default(),
            pupils: PupilRange::default(),
            inputs: Inputs::default(),
        }
    }
}

fn invalid<T>(message: impl Into<String>) -> Result<T> {
    Err(Error::new(ErrorCode::InvalidArgument, message))
}

impl InputState {
    /// See `Router::add_source`.
    pub fn add_source(&mut self, parameters: &[Parameter]) -> Result<SourceId> {
        let mut unique = parameters.to_vec();
        unique.sort_unstable();
        unique.dedup();
        if parameters.is_empty() || unique.len() != parameters.len() {
            return invalid("parameters must be unique, one or more");
        }
        self.sources.push(parameters.to_vec());
        Ok(SourceId(self.sources.len() as u32 - 1))
    }

    /// See `Router::set_chain`. After an error nothing is changed.
    pub fn set_chain(&mut self, parameters: &[Parameter], chain: Chain) -> Result<()> {
        let started: Option<Vec<_>> = parameters.iter().map(|p| chain.start(*p)).collect();
        let Some(started) = started else {
            let message = "a step for numbers does not fit a rotation, and the other way round";
            return Err(Error::new(ErrorCode::Unsupported, message));
        };
        for (parameter, running) in parameters.iter().zip(started) {
            self.running[*parameter as usize] = (!chain.is_empty()).then_some(running);
            self.chains.insert(*parameter, chain.clone());
        }
        Ok(())
    }

    /// See `Router::chain`.
    pub fn chain(&self, parameter: Parameter) -> Chain {
        self.chains.get(&parameter).cloned().unwrap_or_default()
    }

    /// Time for a frame that was given without one: `now`, or a little later than the last frame.
    pub fn next_time(&self, now: Timestamp) -> Timestamp {
        match self.last_time {
            Some(last) if now <= last => Timestamp::from_nanos(last.as_nanos().saturating_add(1)),
            _ => now,
        }
    }

    /// Takes a frame. After an error nothing is changed.
    pub fn submit(&mut self, source: SourceId, time: Timestamp, values: &[f32]) -> Result<()> {
        let Some(parameters) = self.sources.get(source.0 as usize) else {
            return Err(Error::new(ErrorCode::NotFound, "no such source"));
        };
        let expected: usize = parameters.iter().map(|p| p.value_count()).sum();
        if values.len() != expected {
            return invalid(format!("expected {expected} values, got {}", values.len()));
        }
        if self.last_time.is_some_and(|last| time < last) {
            return Err(Error::new(ErrorCode::InvalidTime, "the time went back"));
        }
        for (parameter, values) in split(parameters, values) {
            if self.times[parameter as usize] == Some(time) {
                let message = format!("{parameter:?} was already given for this time");
                return Err(Error::new(ErrorCode::InvalidTime, message));
            }
            if values.iter().any(|v| !v.is_finite()) {
                return invalid(format!("{parameter:?} is not a finite number"));
            }
            if quaternion(values).is_some_and(|q| Rotation::new(q).is_none()) {
                return invalid(format!("{parameter:?} is not a rotation"));
            }
        }

        let mut pupils_changed = false;
        for (parameter, values) in split(parameters, values) {
            let index = parameter as usize;
            // A filter would turn "no data" into a small pupil, and the limits would remember it for ever.
            let no_data = PUPILS.contains(&parameter) && values[0] <= 0.0;
            let chain = self.running[index].as_mut().filter(|_| !no_data);
            // An own step could return a number that is not finite. Then the old value stays.
            let mut accepted = true;
            if let Some(new) = quaternion(values) {
                let new = chain.map_or(new, |c| c.rotation(new, time));
                match Rotation::new(new) {
                    Some(rotation) => self.given.rotations[index - NUMBERS] = rotation,
                    None => accepted = false,
                }
            } else {
                let (minimum, maximum) = parameter.range();
                let new = f64::from(values[0]);
                let new = chain.map_or(new, |c| c.number(new, time));
                if new.is_finite() {
                    let variable = Variable::Parameter(parameter);
                    self.given.set(variable, new.clamp(minimum, maximum));
                } else {
                    accepted = false;
                }
            }
            if !accepted {
                self.running[index].iter_mut().for_each(RunningChain::reset);
            }
            self.present[index] = true;
            self.times[index] = Some(time);
            pupils_changed |= PUPILS.contains(&parameter);
        }
        self.last_time = Some(time);
        if pupils_changed {
            self.pupils.add(PUPILS.map(|p| self.given.get(Variable::Parameter(p))));
        }
        self.complete();
        Ok(())
    }

    /// See `Router::clear`.
    pub fn clear(&mut self, parameters: &[Parameter]) {
        let neutral = Inputs::default();
        for parameter in parameters {
            let index = *parameter as usize;
            self.present[index] = false;
            self.running[index].iter_mut().for_each(RunningChain::reset);
            if parameter.is_rotation() {
                self.given.rotations[index - NUMBERS] = Rotation::IDENTITY;
            } else {
                let variable = Variable::Parameter(*parameter);
                self.given.set(variable, neutral.get(variable));
            }
        }
        if PUPILS.iter().all(|p| !self.present[*p as usize]) {
            self.pupils = PupilRange::default();
        }
        self.complete();
    }

    /// The same with the time of the last frame. `None`: there was no frame yet.
    pub(crate) fn current(&self) -> Option<(&Inputs, Timestamp)> {
        self.last_time.map(|time| (&self.inputs, time))
    }

    /// Values for the formulas, after the last frame.
    pub fn inputs(&self) -> &Inputs {
        &self.inputs
    }

    /// Calculates what was not given from what was given.
    fn complete(&mut self) {
        let mut inputs = self.given.clone();
        inputs.known = self.present;
        for eye in &EYES {
            let index = eye.rotation as usize;
            let known = self.present[index] || eye.look.iter().any(|p| self.present[*p as usize]);
            for parameter in eye.look.into_iter().chain([eye.rotation]) {
                inputs.known[parameter as usize] = known;
            }
            let [up, down, right, left] = eye.look.map(Variable::Parameter);
            // The rotation is above the four numbers.
            let gaze = if self.present[index] {
                let [x, y] = self.given.rotations[index - NUMBERS].gaze();
                for (variable, value) in [(up, y), (down, -y), (right, x), (left, -x)] {
                    inputs.set(variable, value.max(0.0));
                }
                [x, y]
            } else {
                let gaze = [(right, left), (up, down)].map(|(a, b)| inputs.get(a) - inputs.get(b));
                inputs.rotations[index - NUMBERS] = Rotation::from_gaze(gaze);
                gaze
            };
            inputs.set(eye.gaze[0], gaze[0]);
            inputs.set(eye.gaze[1], gaze[1]);
        }
        for (variable, axis) in HEAD {
            // 90 degrees are 1, as in VRCFaceTracking and in the avatars.
            let angle = Variable::Angle(Parameter::HeadRotation, HEAD_ORDER, axis);
            let part = inputs.get(angle) / FRAC_PI_2;
            inputs.set(variable, part.clamp(-1.0, 1.0));
        }
        inputs.set(Variable::PupilDilation, self.pupils.dilation());
        self.inputs = inputs;
    }
}

/// Parameters with their part of the array.
fn split<'a>(
    parameters: &'a [Parameter],
    values: &'a [f32],
) -> impl Iterator<Item = (Parameter, &'a [f32])> {
    parameters.iter().scan(values, |rest, parameter| {
        let (values, other) = rest.split_at_checked(parameter.value_count())?;
        *rest = other;
        Some((*parameter, values))
    })
}

/// `None` for a number.
fn quaternion(values: &[f32]) -> Option<Quaternion> {
    let [x, y, z, w] = *values.as_array()?;
    Some(Quaternion::new(x, y, z, w))
}

struct Eye {
    rotation: Parameter,
    /// Up, down, right, left.
    look: [Parameter; 4],
    gaze: [Variable; 2],
}

const EYES: [Eye; 2] = [
    Eye {
        rotation: Parameter::EyeRotationLeft,
        look: [
            Parameter::EyeLookUpLeft,
            Parameter::EyeLookDownLeft,
            Parameter::EyeLookInLeft,
            Parameter::EyeLookOutLeft,
        ],
        gaze: [Variable::GazeLeftX, Variable::GazeLeftY],
    },
    Eye {
        rotation: Parameter::EyeRotationRight,
        look: [
            Parameter::EyeLookUpRight,
            Parameter::EyeLookDownRight,
            Parameter::EyeLookOutRight,
            Parameter::EyeLookInRight,
        ],
        gaze: [Variable::GazeRightX, Variable::GazeRightY],
    },
];

const HEAD_ORDER: EulerOrder = EulerOrder { axes: [Axis::Z, Axis::X, Axis::Y], intrinsic: false };
const HEAD: [(Variable, Axis); 3] =
    [(Variable::HeadYaw, Axis::Y), (Variable::HeadPitch, Axis::X), (Variable::HeadRoll, Axis::Z)];
const PUPILS: [Parameter; 2] = [Parameter::PupilDiameterLeft, Parameter::PupilDiameterRight];

/// Smallest, largest and current pupil diameter. The only value with a memory.
#[derive(Debug, Default)]
struct PupilRange(Option<[f64; 3]>);

impl PupilRange {
    /// A diameter of 0 means "no data" and changes nothing.
    fn add(&mut self, pupils: [f64; 2]) {
        let known = pupils.iter().filter(|d| **d > 0.0);
        let count = known.clone().count();
        if count > 0 {
            let now = known.sum::<f64>() / count as f64;
            let [smallest, largest, _] = self.0.unwrap_or([now; 3]);
            self.0 = Some([smallest.min(now), largest.max(now), now]);
        }
    }
    fn dilation(&self) -> f64 {
        match self.0 {
            Some([smallest, largest, now]) if largest > smallest => {
                (now - smallest) / (largest - smallest)
            }
            _ => Variable::PupilDilation.neutral(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gaze_to_quaternion;
    use Parameter::*;

    fn at(nanos: i64) -> Timestamp {
        Timestamp::from_nanos(nanos)
    }
    fn state(sources: &[&[Parameter]]) -> (InputState, Vec<SourceId>) {
        let mut state = InputState::default();
        let ids = sources.iter().map(|s| state.add_source(s).unwrap()).collect();
        (state, ids)
    }
    fn get(state: &InputState, parameter: Parameter) -> f64 {
        state.inputs().get(Variable::Parameter(parameter))
    }
    fn gaze(state: &InputState) -> [f64; 4] {
        use Variable::*;
        [GazeLeftX, GazeLeftY, GazeRightX, GazeRightY].map(|v| state.inputs().get(v))
    }
    fn eye(x: f32, y: f32) -> [f32; 4] {
        let q = gaze_to_quaternion(x, y).unwrap();
        [q.x, q.y, q.z, q.w]
    }

    #[test]
    fn a_missing_parameter_keeps_its_value_and_clear_removes_it() {
        let (mut state, ids) = state(&[&[JawOpen, MouthClosed], &[TongueOut]]);
        state.submit(ids[0], at(1), &[0.5, 0.25]).unwrap();
        state.submit(ids[1], at(2), &[1.5]).unwrap();
        assert_eq!([JawOpen, MouthClosed, TongueOut].map(|p| get(&state, p)), [0.5, 0.25, 1.0]);
        state.clear(&[JawOpen]);
        assert_eq!([JawOpen, MouthClosed].map(|p| get(&state, p)), [0.0, 0.25]);
    }

    #[test]
    fn a_wrong_frame_changes_nothing() {
        let (mut state, ids) = state(&[&[JawOpen, HeadRotation], &[JawOpen]]);
        state.submit(ids[0], at(10), &[0.5, 0.0, 0.0, 0.0, 1.0]).unwrap();
        let before = state.inputs().clone();
        let code = |r: Result<()>| r.unwrap_err().code();
        for (values, expected) in [
            (&[0.1_f32, 0.0, 0.0, 0.0][..], ErrorCode::InvalidArgument),
            (&[f32::NAN, 0.0, 0.0, 0.0, 1.0], ErrorCode::InvalidArgument),
            (&[0.1, f32::INFINITY, 0.0, 0.0, 1.0], ErrorCode::InvalidArgument),
            (&[0.1, 0.0, 0.0, 0.0, 0.0], ErrorCode::InvalidArgument),
        ] {
            assert_eq!(code(state.submit(ids[0], at(11), values)), expected);
        }
        assert_eq!(code(state.submit(ids[1], at(9), &[0.1])), ErrorCode::InvalidTime);
        assert_eq!(code(state.submit(ids[1], at(10), &[0.1])), ErrorCode::InvalidTime);
        assert_eq!(code(state.submit(SourceId::new(7), at(11), &[0.1])), ErrorCode::NotFound);
        assert_eq!(*state.inputs(), before);
        // The rejected time 11 is still free.
        state.submit(ids[1], at(10 + 1), &[0.1]).unwrap();
    }

    #[test]
    fn two_sources_can_share_a_time() {
        let (mut state, ids) = state(&[&[JawOpen], &[EyeRotationLeft]]);
        state.submit(ids[0], at(5), &[0.5]).unwrap();
        state.submit(ids[1], at(5), &eye(0.5, 0.0)).unwrap();
        assert_eq!(state.next_time(at(3)), at(6));
        assert_eq!(state.next_time(at(8)), at(8));
    }

    #[test]
    fn sources_must_be_unique_and_not_empty() {
        let mut state = InputState::default();
        assert!(state.add_source(&[]).is_err());
        assert!(state.add_source(&[JawOpen, TongueOut, JawOpen]).is_err());
    }

    #[test]
    fn a_rotation_gives_the_eye_shapes_and_is_above_them() {
        let (mut state, ids) =
            state(&[&[EyeLookUpLeft, EyeLookInLeft], &[EyeRotationLeft, EyeRotationRight]]);
        state.submit(ids[0], at(1), &[1.0, 1.0]).unwrap();
        // Both eyes look to the right (+X): inwards for the left eye, outwards for the right one.
        state.submit(ids[1], at(2), &[eye(0.6, -0.3), eye(0.4, 0.2)].concat()).unwrap();
        let near = |a: f64, b: f64| assert!((a - b).abs() < 1e-6, "{a} {b}");
        for (parameter, value) in [
            (EyeLookInLeft, 0.6),
            (EyeLookOutLeft, 0.0),
            (EyeLookUpLeft, 0.0),
            (EyeLookDownLeft, 0.3),
            (EyeLookOutRight, 0.4),
            (EyeLookInRight, 0.0),
            (EyeLookUpRight, 0.2),
            (EyeLookDownRight, 0.0),
        ] {
            near(get(&state, parameter), value);
        }
        // Without the rotation the shapes work again.
        state.clear(&[EyeRotationLeft]);
        assert_eq!(gaze(&state)[..2], [1.0, 1.0]);
        near(gaze(&state)[2], 0.4);
    }

    #[test]
    fn eye_shapes_give_the_rotation() {
        let (mut state, ids) = state(&[&[EyeLookOutLeft, EyeLookDownLeft, EyeLookOutRight]]);
        state.submit(ids[0], at(1), &[0.5, 0.25, 1.0]).unwrap();
        assert_eq!(gaze(&state), [-0.5, -0.25, 1.0, 0.0]);
        let [_, right, left] = state.inputs().rotations;
        for (rotation, expected) in [(left, [-0.5, -0.25]), (right, [1.0, 0.0])] {
            let gaze = rotation.gaze();
            assert!((gaze[0] - expected[0]).abs() + (gaze[1] - expected[1]).abs() < 1e-12);
        }
        // Sources do not mix the eyes: without data the eye looks forward.
        state.clear(&[EyeLookOutRight]);
        assert_eq!(state.inputs().rotations[1], Rotation::IDENTITY);
    }

    #[test]
    fn thirty_degrees_are_the_edge_of_the_gaze() {
        let half = 15.0_f32.to_radians();
        let (mut state, ids) = state(&[&[EyeRotationLeft]]);
        state.submit(ids[0], at(1), &[0.0, half.sin(), 0.0, half.cos()]).unwrap();
        assert!((gaze(&state)[0] - 1.0).abs() < 1e-7 && gaze(&state)[1] == 0.0);
        state.submit(ids[0], at(2), &[0.0, 5.0 * 0.7, 0.0, 5.0]).unwrap();
        assert_eq!(gaze(&state)[0], 1.0);
    }

    /// Yaw, pitch and roll after a rotation by these degrees, in the order of Unity: `Ry * Rx * Rz`.
    fn head(yaw: f64, pitch: f64, roll: f64) -> [f64; 3] {
        let turn = |axis: usize, degrees: f64| {
            let mut vector = [0.0; 3];
            vector[axis] = degrees.to_radians();
            Rotation::from_vector(vector)
        };
        let rotation = turn(1, yaw).then_inner(turn(0, pitch)).then_inner(turn(2, roll));
        let q = Quaternion::from(rotation);
        let (mut state, ids) = state(&[&[HeadRotation]]);
        state.submit(ids[0], at(1), &[q.x, q.y, q.z, q.w]).unwrap();
        [Variable::HeadYaw, Variable::HeadPitch, Variable::HeadRoll].map(|v| state.inputs().get(v))
    }

    #[test]
    fn ninety_degrees_are_the_edge_of_the_head() {
        let near = |actual: [f64; 3], expected: [f64; 3]| {
            let close = actual.iter().zip(expected).all(|(a, b)| (a - b).abs() < 1e-6);
            assert!(close, "{actual:?}, not {expected:?}");
        };
        for degrees in [-90.0, -57.3, -45.0, -15.0, 0.0, 15.0, 45.0, 57.3, 90.0] {
            let part = degrees / 90.0;
            near(head(degrees, 0.0, 0.0), [part, 0.0, 0.0]);
            near(head(0.0, degrees, 0.0), [0.0, part, 0.0]);
            near(head(0.0, 0.0, degrees), [0.0, 0.0, part]);
        }
        // Farther than the edge.
        near(head(120.0, 0.0, 0.0), [1.0, 0.0, 0.0]);
        near(head(0.0, 0.0, -120.0), [0.0, 0.0, -1.0]);
        // Together: the angles that Unity puts together again in the avatar.
        for [yaw, pitch, roll] in [[30.0, 20.0, 10.0], [-40.0, 25.0, -15.0], [60.0, -30.0, 45.0]] {
            near(head(yaw, pitch, roll), [yaw, pitch, roll].map(|a| a / 90.0));
        }
    }

    #[test]
    fn pupil_dilation_remembers_the_limits() {
        let (mut state, ids) = state(&[&[PupilDiameterLeft, PupilDiameterRight]]);
        let dilation = |s: &InputState| s.inputs().get(Variable::PupilDilation);
        assert_eq!(dilation(&state), 0.5);
        for (time, (left, right, expected)) in [
            (0.5, 0.5, 0.5),
            (0.25, 0.25, 0.0),
            (0.375, 0.375, 0.5),
            (0.0, 0.0, 0.5), // closed eyes: the last value stays
            (0.0, 0.75, 1.0),
            (0.25, 0.5, 0.25),
            (9.0, 1.0, 1.0), // limited to 1 cm
            (0.25, 0.25, 0.0),
        ]
        .into_iter()
        .enumerate()
        {
            state.submit(ids[0], at(time as i64), &[left, right]).unwrap();
            assert_eq!(dilation(&state), expected, "{left} {right}");
        }
        state.clear(&[PupilDiameterLeft]);
        assert_eq!(dilation(&state), 0.0);
        state.clear(&[PupilDiameterRight]);
        assert_eq!(dilation(&state), 0.5);
    }

    /// 0 is "no data", so a filter must not see it as a pupil that gets smaller.
    #[test]
    fn a_blink_does_not_change_the_limits_of_a_filtered_pupil() {
        /// Moves half of the way.
        #[derive(Clone, Default)]
        struct Half(Option<f64>);
        impl crate::Step<f64> for Half {
            fn apply(&mut self, value: f64, _: Timestamp) -> f64 {
                let last = self.0.unwrap_or(value);
                *self.0.insert((last + value) / 2.0)
            }
        }
        let pupils = [PupilDiameterLeft, PupilDiameterRight];
        let (mut state, ids) = state(&[&pupils]);
        state.set_chain(&pupils, Chain::new().number(Half::default())).unwrap();
        let mut time = 0;
        let mut show = |diameter: f32, count: usize| {
            for _ in 0..count {
                time += 1;
                state.submit(ids[0], at(time), &[diameter; 2]).unwrap();
            }
            (get(&state, PupilDiameterLeft), state.inputs().get(Variable::PupilDilation))
        };
        show(0.25, 1);
        show(0.75, 60);
        let near = |a: (f64, f64), b: (f64, f64)| {
            assert!((a.0 - b.0).abs() + (a.1 - b.1).abs() < 1e-6, "{a:?}, not {b:?}");
        };
        near(show(0.5, 60), (0.5, 0.5));
        // The diameter is 0 at once, the dilation stays.
        near(show(0.0, 1), (0.0, 0.5));
        near(show(0.0, 9), (0.0, 0.5));
        near(show(0.5, 1), (0.5, 0.5));
        near(show(0.25, 60), (0.25, 0.0));
    }
}
