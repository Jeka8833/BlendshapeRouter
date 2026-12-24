//! Activation, filters and chains.
use blendshape_router_core::internal::{InputState, Variable};
use blendshape_router_core::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

fn at(nanos: i64) -> Timestamp {
    Timestamp::from_nanos(nanos)
}
fn near(a: f64, b: f64, accuracy: f64) {
    assert!((a - b).abs() <= accuracy, "{a}, not {b}");
}
/// The same rotation: `q` and `-q` are equal.
fn near_rotation(a: Quaternion, b: [f64; 4], accuracy: f64) {
    let a = [a.x, a.y, a.z, a.w].map(f64::from);
    let sign = if a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>() < 0.0 { -1.0 } else { 1.0 };
    a.iter().zip(b).for_each(|(a, b)| near(a * sign, b, accuracy));
}
fn rotation(q: [f64; 4]) -> Quaternion {
    let [x, y, z, w] = q.map(|v| v as f32);
    Quaternion::new(x, y, z, w)
}
/// A turn around the axis Y.
fn turn(degrees: f64) -> [f64; 4] {
    let half = degrees.to_radians() / 2.0;
    [0.0, half.sin(), 0.0, half.cos()]
}
fn once(mut step: impl Step<f64>, value: f64) -> f64 {
    step.apply(value, at(0))
}

/// Values of an independent Python implementation of the One Euro filters and of SciPy.
#[test]
fn filters_match_the_reference() {
    let file = include_bytes!("data/filters.bin");
    assert_eq!(&file[..4], b"BRFR");
    let [cases, steps] = [4, 8].map(|k| u32::from_le_bytes(file[k..k + 4].try_into().unwrap()));
    let mut file = &file[12..];
    let mut word = || f64::from_le_bytes(file.split_off(..8).unwrap().try_into().unwrap());
    for _ in 0..cases {
        let settings = [word(), word(), word()];
        let [minimum, beta, derivative] = settings;
        let mut number = OneEuro::new(minimum, beta, derivative).unwrap();
        let mut turns = RotationOneEuro::new(minimum, beta, derivative).unwrap();
        for _ in 0..steps {
            let time = at(word().to_bits() as i64);
            let (value, expected) = (word(), word());
            near(number.apply(value, time), expected, 1e-12);
            let (value, expected) = ([0; 4].map(|_| word()), [0; 4].map(|_| word()));
            near_rotation(turns.apply(rotation(value), time), expected, 1e-6);
        }
    }
    let (neutral, gain) = ([0; 4].map(|_| word()), word());
    let mut calibration = RotationCalibration::new(rotation(neutral), gain).unwrap();
    let mut file = &file[4..];
    let mut word = || f64::from_le_bytes(file.split_off(..8).unwrap().try_into().unwrap());
    for _ in 0..40 {
        let (value, expected) = ([0; 4].map(|_| word()), [0; 4].map(|_| word()));
        near_rotation(calibration.apply(rotation(value), at(0)), expected, 1e-6);
    }
    assert!(file.is_empty());
}

#[test]
fn calibration_uses_three_points() {
    let step = Calibration::new(-0.2, 0.1, 0.6).unwrap();
    for (value, expected) in
        [(0.1, 0.0), (0.35, 0.5), (0.6, 1.0), (0.9, 1.0), (-0.05, -0.5), (-0.2, -1.0), (-1.0, -1.0)]
    {
        near(once(step, value), expected, 1e-12);
    }
    // No lower side.
    let step = Calibration::new(0.1, 0.1, 0.6).unwrap();
    assert_eq!([once(step, 0.05), once(step, -5.0)], [0.0, 0.0]);
    for (a, b, c) in
        [(0.2, 0.1, 1.0), (0.0, 1.0, 1.0), (0.0, 0.5, f64::NAN), (f64::INFINITY, 0.0, 1.0)]
    {
        assert_eq!(Calibration::new(a, b, c).unwrap_err().code(), ErrorCode::InvalidArgument);
    }
}

#[test]
fn a_curve_goes_through_its_points() {
    let step =
        Curve::new(&[(-1.0, -1.0), (-0.1, 0.0), (0.1, 0.0), (0.5, 0.8), (1.0, 1.0)]).unwrap();
    for (value, expected) in [
        (-3.0, -1.0),
        (-1.0, -1.0),
        (-0.55, -0.5),
        (0.0, 0.0),
        (0.1, 0.0),
        (0.3, 0.4),
        (0.5, 0.8),
        (0.75, 0.9),
        (1.0, 1.0),
        (7.0, 1.0),
    ] {
        near(once(step.clone(), value), expected, 1e-12);
    }
    let falling = Curve::new(&[(0.0, 1.0), (1.0, 0.0)]).unwrap();
    near(once(falling, 0.25), 0.75, 1e-12);
    let wrong: [&[(f64, f64)]; 5] = [
        &[(0.0, 0.0)],
        &[(0.0, 0.0), (0.0, 1.0)],
        &[(1.0, 0.0), (0.0, 1.0)],
        &[(0.0, 0.0), (0.5, 1.0), (1.0, 0.5)],
        &[(0.0, 0.0), (1.0, f64::NAN)],
    ];
    assert!(wrong.iter().all(|points| Curve::new(points).is_err()));
}

/// What the filter is for: trembling becomes smaller, a blink is not late.
#[test]
fn the_noise_filter_keeps_fast_movement() {
    let mut step = NoiseFilter::new(0.1).unwrap();
    let mut expected = 0.3;
    for (k, value) in [0.3, 0.32, 0.9, 0.88, 0.0, 0.01].into_iter().enumerate() {
        let e: f64 = value - expected;
        expected += e * f64::max(e * e / (e * e + 0.01), 0.1);
        near(step.apply(value, at(k as i64)), expected, 1e-15);
    }

    let mut random = StdRng::seed_from_u64(1);
    let (mut before, mut after) = (0.0, 0.0);
    let mut step = NoiseFilter::new(0.05).unwrap();
    for k in 0..2000 {
        let noise = random.random_range(-0.04..0.04);
        let result = step.apply(0.5 + noise, at(k)) - 0.5;
        (before, after) = (before + noise * noise, after + result * result);
    }
    assert!(after < before / 3.0, "{before} {after}");
    // A closing eye arrives in the same frame.
    assert!(step.apply(1.0, at(3000)) > 0.98);
    assert!(NoiseFilter::new(0.0).is_err() && NoiseFilter::new(f64::NAN).is_err());
}

#[test]
fn rotation_calibration() {
    let neutral = rotation(turn(30.0));
    let show = |gain, degrees| {
        RotationCalibration::new(neutral, gain).unwrap().apply(rotation(turn(degrees)), at(0))
    };
    near_rotation(show(1.0, 30.0), turn(0.0), 1e-6);
    near_rotation(show(2.0, 40.0), turn(20.0), 1e-6);
    near_rotation(show(0.5, -10.0), turn(-20.0), 1e-6);
    near_rotation(show(-1.0, 40.0), turn(-10.0), 1e-6);
    near_rotation(show(0.0, 90.0), turn(0.0), 1e-6);
    // 100 degrees with the gain 3 would come out on the other side.
    near_rotation(show(3.0, 130.0), turn(180.0), 1e-6);
    assert!(RotationCalibration::new(Quaternion::new(0.0, 0.0, 0.0, 0.0), 1.0).is_err());
    assert!(RotationCalibration::new(neutral, f64::INFINITY).is_err());
}

/// The first value passes unchanged, and a repeated time does not break a filter.
#[test]
fn filters_start_with_the_first_value() {
    let mut steps: [Box<dyn Step<f64>>; 2] =
        [Box::new(OneEuro::new(1.0, 0.0, 1.0).unwrap()), Box::new(NoiseFilter::new(0.5).unwrap())];
    for step in &mut steps {
        for start in [0.8, 0.2] {
            assert_eq!(step.apply(start, at(10)), start);
            let second = step.apply(start + 0.1, at(20_000_000));
            assert!(second > start && second < start + 0.1);
            assert!(step.apply(0.9, at(20_000_000)).is_finite());
            step.reset();
        }
    }
    assert!(OneEuro::new(0.0, 0.0, 1.0).is_err() && OneEuro::new(1.0, -1.0, 1.0).is_err());
    assert!(RotationOneEuro::new(1.0, 0.0, 0.0).is_err());
}

fn input(parameters: &[Parameter]) -> (InputState, SourceId) {
    let mut state = InputState::default();
    let source = state.add_source(parameters).unwrap();
    (state, source)
}
fn get(state: &InputState, parameter: Parameter) -> f64 {
    state.inputs().get(Variable::Parameter(parameter))
}

/// The three orders give different results, equal to the steps one by one.
#[test]
fn the_order_of_steps_matters() {
    let calibration = Calibration::new(0.0, 0.2, 0.5).unwrap();
    let curve = Curve::new(&[(0.0, 0.0), (0.5, 0.2), (1.0, 1.0)]).unwrap();
    let filter = OneEuro::new(1.0, 0.0, 1.0).unwrap();
    let values = [0.3_f32, 0.7, 0.9, 0.4, 0.4];
    let time = |k: usize| at(k as i64 * 16_000_000);
    let run = |chain: Chain| {
        let (mut state, source) = input(&[Parameter::JawOpen]);
        state.set_chain(&[Parameter::JawOpen], chain).unwrap();
        let mut frame = |(k, v): (usize, &f32)| {
            state.submit(source, time(k), &[*v]).unwrap();
            get(&state, Parameter::JawOpen)
        };
        values.iter().enumerate().map(&mut frame).collect::<Vec<f64>>()
    };
    let by_hand = |order: [usize; 3]| {
        let mut steps: [Box<dyn Step<f64>>; 3] =
            [Box::new(calibration), Box::new(curve.clone()), Box::new(filter)];
        let mut frame = |(k, v): (usize, &f32)| {
            order.iter().fold(f64::from(*v), |v, s| steps[*s].apply(v, time(k)))
        };
        values.iter().enumerate().map(&mut frame).collect::<Vec<f64>>()
    };
    let (a, b, c) = (calibration, || curve.clone(), filter);
    let results = [
        (run(Chain::new().number(a).number(b()).number(c)), by_hand([0, 1, 2])),
        (run(Chain::new().number(a).number(c).number(b())), by_hand([0, 2, 1])),
        (run(Chain::new().number(c).number(a).number(b())), by_hand([2, 0, 1])),
    ];
    for (k, (chain, steps)) in results.iter().enumerate() {
        chain.iter().zip(steps).for_each(|(a, b)| near(*a, *b, 1e-12));
        for other in &results[k + 1..] {
            let far = chain.iter().zip(&other.0).any(|(a, b)| (a - b).abs() > 0.01);
            assert!(far, "{chain:?} {:?}", other.0);
        }
    }
    // One kind can be used several times, every copy has its own state.
    let twice = run(Chain::new().number(filter).number(filter));
    let once = run(Chain::new().number(filter));
    assert!(twice[1] < once[1]);
}

/// `minimum` works only for a parameter with a sign.
#[test]
fn the_lower_side_needs_a_sign() {
    // The second step shows what comes out of the first one before the limits of the parameter.
    let shift = Curve::new(&[(-1.0, 0.0), (1.0, 1.0)]).unwrap();
    let chain = Chain::new().number(Calibration::new(-1.0, 0.5, 1.0).unwrap()).number(shift);
    let both = [Parameter::JawOpen, Parameter::HeadPositionX];
    let (mut state, source) = input(&both);
    state.set_chain(&both, chain).unwrap();
    state.submit(source, at(0), &[0.0, 0.0]).unwrap();
    near(get(&state, Parameter::JawOpen), 0.5, 1e-12);
    near(get(&state, Parameter::HeadPositionX), 0.5 - 0.5 / 3.0, 1e-12);
}

#[test]
fn values_are_limited_only_after_the_chain() {
    let gain = |k: f64| Curve::new(&[(-9.0, -9.0 * k), (9.0, 9.0 * k)]).unwrap();
    let (mut state, source) = input(&[Parameter::JawOpen]);
    state
        .set_chain(&[Parameter::JawOpen], Chain::new().number(gain(4.0)).number(gain(0.25)))
        .unwrap();
    state.submit(source, at(0), &[0.8]).unwrap();
    near(get(&state, Parameter::JawOpen), 0.8, 1e-7);
    state.set_chain(&[Parameter::JawOpen], Chain::new().number(gain(4.0))).unwrap();
    // The new chain works from the next value on.
    near(get(&state, Parameter::JawOpen), 0.8, 1e-7);
    state.submit(source, at(1), &[0.8]).unwrap();
    assert_eq!(get(&state, Parameter::JawOpen), 1.0);
}

/// "No data" and a new chain make the filters forget, a missing parameter does not.
#[test]
fn when_filters_forget() {
    use Parameter::{JawOpen, TongueOut};
    let filter = || Chain::new().number(OneEuro::new(0.5, 0.0, 1.0).unwrap());
    let mut state = InputState::default();
    let both = state.add_source(&[JawOpen, TongueOut]).unwrap();
    let jaw = state.add_source(&[JawOpen]).unwrap();
    // One chain for a group, but own states.
    state.set_chain(&[JawOpen, TongueOut], filter()).unwrap();
    let time = |k: i64| at(k * 16_000_000);
    state.submit(both, time(0), &[0.2, 0.6]).unwrap();
    assert_eq!([JawOpen, TongueOut].map(|p| get(&state, p) as f32), [0.2, 0.6]);
    state.submit(jaw, time(1), &[1.0]).unwrap();
    let tongue = get(&state, TongueOut);
    assert!(get(&state, JawOpen) < 0.4 && tongue as f32 == 0.6);

    state.clear(&[JawOpen]);
    assert_eq!(get(&state, JawOpen), 0.0);
    state.submit(jaw, time(2), &[1.0]).unwrap();
    assert_eq!(get(&state, JawOpen), 1.0);

    state.set_chain(&[JawOpen], filter()).unwrap();
    state.submit(both, time(3), &[0.0, 1.0]).unwrap();
    assert_eq!(get(&state, JawOpen), 0.0);
    assert!(get(&state, TongueOut) > tongue && get(&state, TongueOut) < 0.8);
}

#[test]
fn a_wrong_step_leaves_the_old_chain() {
    use Parameter::{HeadRotation, JawOpen};
    let (mut state, source) = input(&[JawOpen]);
    let half = Chain::new().number(Curve::new(&[(0.0, 0.0), (1.0, 0.5)]).unwrap());
    state.set_chain(&[JawOpen], half.clone()).unwrap();
    let turns = Chain::new().rotation(RotationOneEuro::new(1.0, 0.0, 1.0).unwrap());
    for (parameters, chain) in [
        (&[JawOpen][..], turns),
        (&[JawOpen, HeadRotation], Chain::new().number(NoiseFilter::new(1.0).unwrap())),
    ] {
        assert_eq!(state.set_chain(parameters, chain).unwrap_err().code(), ErrorCode::Unsupported);
    }
    state.submit(source, at(0), &[1.0]).unwrap();
    assert_eq!(get(&state, JawOpen), 0.5);
    assert_eq!((state.chain(JawOpen).len(), state.chain(HeadRotation).len()), (1, 0));
}

/// An own step in Rust. If it is broken, the last good value stays.
#[test]
fn an_own_step() {
    #[derive(Clone)]
    struct Broken(u32);
    impl Step<f64> for Broken {
        fn apply(&mut self, value: f64, _: Timestamp) -> f64 {
            self.0 += 1;
            if self.0 == 2 { f64::NAN } else { value * 0.5 }
        }
        fn reset(&mut self) {
            self.0 = 0;
        }
    }
    let (mut state, source) = input(&[Parameter::JawOpen]);
    state.set_chain(&[Parameter::JawOpen], Chain::new().number(Broken(0))).unwrap();
    let mut results = Vec::new();
    for (k, value) in [0.4, 0.8, 1.0].into_iter().enumerate() {
        state.submit(source, at(k as i64), &[value]).unwrap();
        results.push(get(&state, Parameter::JawOpen) as f32);
    }
    assert_eq!(results, [0.2, 0.2, 0.5]);
}

/// Eyes 200 and a face 60 times a second: the filters give the same as for every device alone.
#[test]
fn two_devices_do_not_disturb_each_other() {
    use Parameter::{EyeClosedLeft, EyeRotationLeft, JawOpen, MouthClosed};
    let (eye, face) = ([EyeClosedLeft, EyeRotationLeft], [JawOpen, MouthClosed]);
    let numbers = Chain::new()
        .number(OneEuro::new(1.0, 0.5, 1.0).unwrap())
        .number(NoiseFilter::new(0.02).unwrap());
    let turns = Chain::new().rotation(RotationOneEuro::new(1.0, 0.5, 1.0).unwrap());
    let set = |state: &mut InputState, all: &[Parameter]| {
        for parameter in all {
            let chain = if parameter.is_rotation() { &turns } else { &numbers };
            state.set_chain(&[*parameter], chain.clone()).unwrap();
        }
    };
    let (mut eye_alone, eye_source) = input(&eye);
    let (mut face_alone, face_source) = input(&face);
    let mut together = InputState::default();
    let sources = [together.add_source(&eye).unwrap(), together.add_source(&face).unwrap()];
    set(&mut eye_alone, &eye);
    set(&mut face_alone, &face);
    set(&mut together, &[eye, face].concat());

    let mut random = StdRng::seed_from_u64(2);
    // In units of 1/600 s: eyes every 3, face every 10. Every 30 the times are equal.
    for tick in 0..3000 {
        let time = at(tick * 1_666_667);
        if tick % 3 == 0 {
            let mut values = vec![random.random()];
            let q = turn(random.random_range(-30.0..30.0));
            values.extend(q.map(|v| v as f32));
            eye_alone.submit(eye_source, time, &values).unwrap();
            together.submit(sources[0], time, &values).unwrap();
        }
        if tick % 10 == 0 {
            let values = [random.random(), random.random()];
            face_alone.submit(face_source, time, &values).unwrap();
            together.submit(sources[1], time, &values).unwrap();
        }
        assert_eq!(get(&together, EyeClosedLeft), get(&eye_alone, EyeClosedLeft));
        let gaze = |state: &InputState| state.inputs().get(Variable::GazeLeftX);
        assert_eq!(gaze(&together), gaze(&eye_alone));
        for parameter in face {
            assert_eq!(get(&together, parameter), get(&face_alone, parameter));
        }
    }
    // A late frame is an error and changes nothing.
    let before = together.inputs().clone();
    assert!(together.submit(sources[1], at(0), &[0.5, 0.5]).is_err());
    assert_eq!(*together.inputs(), before);
}

/// `gaze_to_quaternion` and the calculation back give the same gaze.
#[test]
fn a_gaze_survives_the_way_there_and_back() {
    let (mut state, source) = input(&[Parameter::EyeRotationRight]);
    for k in 0..=400 {
        let (x, y) = ((k % 21) as f32 / 10.0 - 1.0, (k / 21) as f32 / 10.0 - 1.0);
        let q = gaze_to_quaternion(x, y.min(1.0)).unwrap();
        state.submit(source, at(k), &[q.x, q.y, q.z, q.w]).unwrap();
        near(state.inputs().get(Variable::GazeRightX), x.into(), 1e-6);
        near(state.inputs().get(Variable::GazeRightY), y.min(1.0).into(), 1e-6);
    }
    assert!(gaze_to_quaternion(1.1, 0.0).is_err() && gaze_to_quaternion(0.0, f32::NAN).is_err());
}
