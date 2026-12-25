//! The solver with the formulas of VRChat.
use blendshape_router_core::internal::{Calculator, InputState, Inputs, Selected, movement};
use blendshape_router_core::{
    ConnectionConfig, DisableMode, ErrorCode, OutputId, OutputPart, Parameter, SolverMode,
    Timestamp,
};
use blendshape_router_vrcft::VrchatOutput;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

const ALL_MODES: [SolverMode; 3] = [SolverMode::Exact, SolverMode::Smooth, SolverMode::Graph];
/// `v2/<shape>`: the 88 outputs that are equal to a shape.
const DIRECT: std::ops::Range<i32> = 1000..1088;

fn inputs(values: &[(Parameter, f32)]) -> Inputs {
    let mut state = InputState::default();
    let source = state.add_source(&values.iter().map(|v| v.0).collect::<Vec<_>>()).unwrap();
    let values: Vec<f32> = values.iter().map(|v| v.1).collect();
    state.submit(source, Timestamp::from_nanos(0), &values).unwrap();
    state.inputs().clone()
}

/// Independent weights of the face and the tongue, a third of them is 0. The eyes look forward.
fn random_weights(random: &mut StdRng) -> Vec<(Parameter, f32)> {
    let shapes = Parameter::ALL[..90].iter();
    shapes.map(|p| (*p, random.random_range(-0.5..1.0_f32).max(0.0))).collect()
}

fn ids(outputs: &[VrchatOutput]) -> Vec<OutputId> {
    outputs.iter().map(|o| (*o).into()).collect()
}
fn mode(mode: SolverMode) -> ConnectionConfig {
    ConnectionConfig::new().with_mode(mode)
}

struct Avatar {
    calculator: Calculator,
    time: i64,
}

impl Avatar {
    fn new(outputs: &[OutputId], config: &ConnectionConfig) -> Self {
        let selected: Vec<_> =
            outputs.iter().map(|o| Selected { output: *o, value: true, binary: false }).collect();
        let calculator = Calculator::new(VrchatOutput::formulas(), &selected, config).unwrap();
        Self { calculator, time: 0 }
    }
    /// All values of the next frame, 60 frames per second.
    fn show(&mut self, inputs: &Inputs) -> Vec<(OutputId, f64)> {
        self.time += 1_000_000_000 / 60;
        self.calculator.calculate(inputs, Timestamp::from_nanos(self.time));
        assert_eq!(self.calculator.failures(), 0);
        let values = self.calculator.values().iter().map(|v| f64::from(*v));
        self.calculator.outputs().map(|o| o.0).zip(values).collect()
    }
    fn value(&mut self, inputs: &Inputs, output: VrchatOutput) -> f64 {
        self.show(inputs).iter().find(|v| v.0 == output.into()).expect("enabled").1
    }
}

fn near(a: f64, b: f64, accuracy: f64, what: impl std::fmt::Debug) {
    assert!((a - b).abs() < accuracy, "{a}, not {b}: {what:?}");
}

/// Only this parameter is on the avatar.
#[test]
fn brow_up_alone() {
    use Parameter::{BrowInnerUpLeft as Inner, BrowOuterUpLeft as Outer};
    let output = VrchatOutput::V2BrowUpLeft;
    for (outer, inner, expected) in
        [(1.0, 0.0, 0.67), (0.0, 1.0, 0.33), (1.0, 1.0, 1.0), (0.5, 0.5, 0.5)]
    {
        let mut avatar = Avatar::new(&[output.into()], &mode(SolverMode::Exact));
        let value = avatar.value(&inputs(&[(Outer, outer), (Inner, inner)]), output);
        near(value, expected, 0.005, (outer, inner));
        // Only the formula.
        let mut graph = Avatar::new(&[output.into()], &mode(SolverMode::Graph));
        let value = graph.value(&inputs(&[(Outer, outer), (Inner, inner)]), output);
        near(value, f64::from(0.6 * outer + 0.4 * inner), 1e-6, (outer, inner));
    }
}

/// An avatar with all shapes, the cheeks go through the signed parameters.
fn cheeks() -> Vec<OutputId> {
    use VrchatOutput::*;
    let own = ids(&[V2CheekPuffRight, V2CheekPuffLeft, V2CheekSuckRight, V2CheekSuckLeft]);
    let mut all: Vec<_> = DIRECT.map(OutputId::new).filter(|o| !own.contains(o)).collect();
    all.extend(ids(&[V2CheekPuffSuckLeft, V2CheekPuffSuckRight, V2EyeOpenLeft, V2EyeOpenRight]));
    all
}

#[test]
fn a_disabled_half_is_replaced_or_removed() {
    use VrchatOutput::V2CheekPuffSuckRight as Cheek;
    let puff = inputs(&[(Parameter::CheekPuffRight, 1.0)]);
    let suck = inputs(&[(Parameter::CheekSuckRight, 1.0)]);
    let moved = |values: &[(OutputId, f64)]| {
        // Open eyes are 1 without any movement.
        let neutral = |o: &OutputId| VrchatOutput::formulas().info(*o).unwrap().neutral;
        let others = values.iter().filter(|v| v.0 != Cheek.into());
        others.map(|v| (v.1 - f64::from(neutral(&v.0))).abs()).sum::<f64>()
    };
    let show = |config: ConnectionConfig, inputs: &Inputs| {
        let mut avatar = Avatar::new(&cheeks(), &config);
        let values = avatar.show(inputs);
        let cheek = values.iter().find(|v| v.0 == Cheek.into()).map(|v| v.1);
        (cheek, moved(&values))
    };
    let exact = mode(SolverMode::Exact);
    let half = |mode| exact.clone().with_disabled([Cheek], OutputPart::Lower, mode);

    for (config, expected) in [(exact.clone(), -1.0), (half(DisableMode::Remove), 0.0)] {
        let (cheek, others) = show(config, &suck);
        near(cheek.unwrap(), expected, 1e-6, "suck");
        near(others, 0.0, 1e-6, "others");
    }
    let (cheek, others) = show(half(DisableMode::Replace), &suck);
    assert!(cheek.unwrap() >= 0.0 && others > 0.3, "{cheek:?} {others}");
    // The other half works as before.
    for mode in [DisableMode::Replace, DisableMode::Remove] {
        let (cheek, others) = show(half(mode), &puff);
        near(cheek.unwrap(), 1.0, 1e-6, mode);
        near(others, 0.0, 1e-6, mode);
        // Without the whole output there is no value at all.
        let whole = exact.clone().with_disabled([Cheek], OutputPart::Whole, mode);
        let (cheek, others) = show(whole, &puff);
        assert!(cheek.is_none() && (others > 0.3) == (mode == DisableMode::Replace), "{others}");
    }
    // Both halves one by one are the same as the whole output.
    let both =
        half(DisableMode::Remove).with_disabled([Cheek], OutputPart::Upper, DisableMode::Remove);
    let (cheek, others) = show(both, &puff);
    assert!(cheek.is_none() && others < 1e-6);
}

/// The value stays on its side for any input, also if another output sends the free shape.
#[test]
fn a_value_never_goes_to_the_disabled_side() {
    use VrchatOutput::*;
    let mut random = StdRng::seed_from_u64(1);
    let signed = [
        V2JawX,
        V2JawZ,
        V2CheekPuffSuckRight,
        V2BrowExpressionLeft,
        V2EyeLidLeft,
        V2SmileFrownLeft,
        V2MouthX,
        V2TongueX,
        V2EyeX,
        V2HeadYaw,
        JawOpenApe,
        SmileSadLeft,
        LeftEyeLidExpandedSqueeze,
    ];
    for part in [OutputPart::Upper, OutputPart::Lower] {
        for mode_ in ALL_MODES {
            for other in
                [&[][..], &[V2CheekSuck, V2CheekPuffRight, V2JawRight, V2EyeWide, V2MouthLowerX]]
            {
                let config = mode(mode_).with_disabled(signed, part, DisableMode::Replace);
                let outputs = [ids(&signed), ids(other)].concat();
                let mut avatar = Avatar::new(&outputs, &config);
                for _ in 0..40 {
                    let mut weights = random_weights(&mut random);
                    let turn = random.random_range(-1.0..1.0_f32);
                    let turn = [0.0, turn.sin(), 0.0, turn.cos()];
                    let mut state = InputState::default();
                    weights.push((Parameter::HeadRotation, 0.0));
                    weights.push((Parameter::EyeRotationLeft, 0.0));
                    let names: Vec<_> = weights.iter().map(|w| w.0).collect();
                    let source = state.add_source(&names).unwrap();
                    let mut values: Vec<f32> = weights[..90].iter().map(|w| w.1).collect();
                    values.extend(turn.iter().chain(&turn));
                    state.submit(source, Timestamp::from_nanos(0), &values).unwrap();
                    for (output, value) in avatar.show(state.inputs()).iter().take(signed.len()) {
                        let neutral = VrchatOutput::formulas().info(*output).unwrap().neutral;
                        let over = (value - f64::from(neutral))
                            * if part == OutputPart::Upper { 1.0 } else { -1.0 };
                        assert!(
                            over <= 0.0,
                            "{output:?} {part:?} {mode_:?}: {value}, neutral {neutral}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn an_eyelid_without_the_upper_half_ends_at_open() {
    use Parameter::{EyeClosedLeft, EyeWideLeft};
    let lid = VrchatOutput::V2EyeLidLeft;
    for mode_ in ALL_MODES {
        let config = mode(mode_).with_disabled([lid], OutputPart::Upper, DisableMode::Replace);
        let value = |closed, wide| {
            let mut avatar = Avatar::new(&[lid.into()], &config);
            avatar.value(&inputs(&[(EyeClosedLeft, closed), (EyeWideLeft, wide)]), lid)
        };
        assert_eq!(value(0.0, 0.0), 0.75);
        assert_eq!(value(0.0, 1.0), 0.75);
        near(value(1.0, 0.0), 0.0, 1e-6, mode_);
    }
}

/// `Remove` hides a movement, but not from the outputs that still send it.
#[test]
fn a_removed_shape_stays_if_another_output_sends_it() {
    use VrchatOutput::*;
    let config = mode(SolverMode::Exact).with_disabled(
        [V2BrowExpressionLeft],
        OutputPart::Whole,
        DisableMode::Remove,
    );
    let mut avatar =
        Avatar::new(&ids(&[V2BrowExpressionLeft, V2BrowOuterUpLeft, V2JawOpen]), &config);
    let face = inputs(&[(Parameter::BrowOuterUpLeft, 0.8), (Parameter::BrowInnerUpLeft, 0.9)]);
    // BrowInnerUpLeft is gone, so BrowOuterUpLeft does not imitate it.
    near(avatar.value(&face, V2BrowOuterUpLeft), 0.8, 1e-6, "sent");
    // With `Replace` it does.
    let config = mode(SolverMode::Exact);
    let mut avatar = Avatar::new(&ids(&[V2BrowOuterUpLeft, V2JawOpen]), &config);
    assert!(avatar.value(&face, V2BrowOuterUpLeft) > 0.85);
}

#[test]
fn settings_that_do_not_fit_are_errors() {
    use VrchatOutput::*;
    let error = |config: &ConnectionConfig| {
        Calculator::new(VrchatOutput::formulas(), &[], config).unwrap_err().code()
    };
    let half = |output: OutputId| {
        ConnectionConfig::new().with_disabled([output], OutputPart::Lower, DisableMode::Replace)
    };
    assert_eq!(error(&half(V2JawOpen.into())), ErrorCode::Unsupported);
    assert_eq!(error(&half(V2EyeOpenLeft.into())), ErrorCode::Unsupported);
    assert_eq!(error(&half(OutputId::new(3000))), ErrorCode::NotFound);
    let enabled = ConnectionConfig::new().with_enabled([OutputId::new(3000)]);
    assert_eq!(error(&enabled), ErrorCode::NotFound);
    assert!(Calculator::new(VrchatOutput::formulas(), &[], &half(V2JawX.into())).is_ok());
}

/// Movement that is sent only by a formula with `max` must not appear a second time.
#[test]
fn shapes_of_other_formulas_are_not_imitated() {
    use VrchatOutput::*;
    let smile = inputs(&[(Parameter::MouthCornerPullLeft, 1.0)]);
    let direct = ids(&[V2CheekSquintLeft, V2MouthDimpleRight, V2MouthStretchLeft]);
    for mode_ in [SolverMode::Exact, SolverMode::Smooth] {
        let mut avatar =
            Avatar::new(&[ids(&[MouthSmileLeft]), direct.clone()].concat(), &mode(mode_));
        let values: Vec<f64> = avatar.show(&smile).iter().map(|v| v.1).collect();
        near(values[0], 0.8, 1e-6, mode_);
        assert_eq!(values[1..], [0.0; 3]);
        // Without it the others do what they can.
        let mut avatar = Avatar::new(&direct, &mode(mode_));
        assert!(avatar.show(&smile).iter().any(|v| v.1 > 0.1));
    }
}

/// The face model moves the eyelids together with the eyes. VRChat gets the gaze by itself.
#[test]
fn a_look_does_not_move_the_eyelids() {
    use VrchatOutput::*;
    let look = inputs(&[(Parameter::EyeLookDownLeft, 1.0), (Parameter::EyeLookDownRight, 1.0)]);
    for outputs in
        [&[V2EyeLidLeft, V2EyeSquintLeft][..], &[V2EyeLidLeft, V2EyeSquintLeft, V2EyeLeftY]]
    {
        let mut avatar = Avatar::new(&ids(outputs), &mode(SolverMode::Exact));
        let values: Vec<f64> = avatar.show(&look).iter().map(|v| v.1).collect();
        assert_eq!(values, [0.75, 0.0, -1.0][..outputs.len()]);
    }
}

/// Without signed outputs the solver is never worse than the formulas with the same outputs.
#[test]
fn exact_is_not_worse_than_the_formulas() {
    let formulas = VrchatOutput::formulas();
    let mut random = StdRng::seed_from_u64(2);
    // Linear, only shapes, only one side, and not about the eyelids: their formulas are upside down.
    let fits = |id: &OutputId| {
        let info = formulas.info(*id).unwrap();
        info.neutral == 0.0
            && info.lower.is_empty()
            && !info.upper.is_empty()
            && info
                .upper
                .iter()
                .all(|p| (p.number() as usize) < 90 && *p != Parameter::SoftPalateClose)
    };
    let outputs: Vec<_> = (1000..1182).map(OutputId::new).filter(fits).collect();
    assert!(outputs.len() > 120);
    let (mut better, mut frames) = (0, 0);
    for _ in 0..60 {
        // Outputs without common shapes, so that the pose of the avatar is clear.
        let (mut chosen, mut used) = (Vec::new(), Vec::new());
        for _ in 0..80 {
            let id = outputs[random.random_range(0..outputs.len())];
            let shapes = formulas.info(id).unwrap().upper;
            if !shapes.iter().any(|s| used.contains(s)) {
                used.extend(&shapes);
                chosen.push((id, shapes));
            }
        }
        let list: Vec<_> = chosen.iter().map(|c| c.0).collect();
        let error = |mode_, weights: &[(Parameter, f32)]| {
            let values = Avatar::new(&list, &mode(mode_)).show(&inputs(weights));
            let mut rest: Vec<_> = weights.iter().map(|(p, w)| (*p, -f64::from(*w))).collect();
            for ((_, shapes), (_, value)) in chosen.iter().zip(values) {
                shapes.iter().for_each(|s| rest[s.number() as usize].1 += value);
            }
            movement(&rest)
        };
        for _ in 0..5 {
            let weights = random_weights(&mut random);
            let (exact, graph) =
                (error(SolverMode::Exact, &weights), error(SolverMode::Graph, &weights));
            assert!(exact <= graph + 1e-4, "{exact} {graph}");
            (better, frames) = (better + usize::from(exact < 0.99 * graph), frames + 1);
        }
    }
    assert!(better > frames / 2, "{better} of {frames}");
}

/// A signed output cannot show both of its sides. The default mode must not be worse than the formulas there.
#[test]
fn a_smile_with_dimples_is_shown_well_in_every_mode() {
    use VrchatOutput::*;
    let outputs = ids(&[
        V2EyeLidLeft,
        V2EyeLidRight,
        V2BrowExpressionLeft,
        V2BrowExpressionRight,
        V2JawOpen,
        V2JawX,
        V2SmileFrownLeft,
        V2SmileFrownRight,
        V2LipPucker,
        V2LipFunnel,
        V2MouthX,
        V2MouthUpperUp,
        V2MouthLowerDown,
        V2MouthRaiserLower,
        V2CheekPuffSuckLeft,
        V2CheekPuffSuckRight,
    ]);
    let smile = [
        (Parameter::MouthDimpleLeft, 0.8),
        (Parameter::MouthDimpleRight, 0.8),
        (Parameter::MouthCornerPullLeft, 0.5),
        (Parameter::MouthCornerPullRight, 0.5),
        (Parameter::CheekSquintLeft, 0.5),
        (Parameter::CheekSquintRight, 0.5),
    ];
    // What the avatar shows for the sent numbers, without the smile itself.
    let distance = |mode_| {
        let mut avatar = Avatar::new(&outputs, &mode(mode_));
        let mut rest = vec![0.0; 98];
        smile.iter().for_each(|(p, w)| rest[p.number() as usize] = -f64::from(*w));
        for (output, value) in avatar.show(&inputs(&smile)) {
            let info = VrchatOutput::formulas().info(output).unwrap();
            // Of an eyelid 0.75 parts close the eye and 0.25 parts open it wide.
            let moved = value - f64::from(info.neutral);
            let (shapes, part) = if moved > 0.0 {
                (info.upper, moved / f64::from(info.maximum - info.neutral))
            } else {
                (info.lower, moved / f64::from(info.minimum - info.neutral))
            };
            shapes.iter().for_each(|s| rest[s.number() as usize] += part);
        }
        let shapes: Vec<_> = Parameter::ALL[..98].iter().copied().zip(rest).collect();
        movement(&shapes)
    };
    let [exact, smooth, graph] = ALL_MODES.map(distance);
    // In millimetres 1.06, 1.07 and 1.78.
    assert!(
        exact <= smooth && smooth < 1.02 * exact && smooth < 0.7 * graph,
        "{exact} {smooth} {graph}"
    );
}

/// The worker repeats the last input until the smoothing has arrived.
#[test]
fn smoothing_arrives_when_the_frames_stop() {
    let mut random = StdRng::seed_from_u64(3);
    let outputs: Vec<_> = DIRECT.step_by(2).map(OutputId::new).collect();
    let (start, end) = (inputs(&random_weights(&mut random)), inputs(&random_weights(&mut random)));
    let mut smooth =
        Avatar::new(&outputs, &mode(SolverMode::Smooth).with_smoothing(0.2, 2.0).unwrap());
    let mut exact = Avatar::new(&outputs, &mode(SolverMode::Exact));
    smooth.show(&start);
    let mut last = smooth.show(&end);
    assert!(!smooth.calculator.is_settled());
    let mut steps = 0;
    while !smooth.calculator.is_settled() {
        last = smooth.show(&end);
        steps += 1;
        assert!(steps < 60);
    }
    for (a, b) in last.iter().zip(exact.show(&end)) {
        near(a.1, b.1, 1e-6, a.0);
    }
    assert!(exact.calculator.is_settled());
}

#[test]
fn a_processor_without_avx2_gives_the_same() {
    let mut random = StdRng::seed_from_u64(5);
    let outputs: Vec<_> = (1040..1182).map(OutputId::new).collect();
    for mode_ in [SolverMode::Exact, SolverMode::Smooth] {
        let [mut fast, mut old] = [0; 2].map(|_| Avatar::new(&outputs, &mode(mode_)));
        old.calculator.forget_avx2();
        for _ in 0..100 {
            let face = inputs(&random_weights(&mut random));
            for (a, b) in fast.show(&face).iter().zip(old.show(&face)) {
                near(a.1, b.1, 1e-6, a.0);
            }
        }
    }
}

/// All outputs together: overlapping ones, old ones and the binary forms.
#[test]
fn everything_at_once_stays_in_range() {
    let formulas = VrchatOutput::formulas();
    let selected: Vec<_> = formulas
        .outputs()
        .iter()
        .map(|o| Selected { output: OutputId::new(o.number), value: true, binary: true })
        .collect();
    let mut random = StdRng::seed_from_u64(4);
    for mode_ in ALL_MODES {
        let mut calculator = Calculator::new(formulas, &selected, &mode(mode_)).unwrap();
        let binary = calculator.outputs().filter(|o| o.1).count();
        assert_eq!(binary, formulas.outputs().iter().filter(|o| o.binary.is_some()).count());
        for frame in 0..50 {
            let face = inputs(&random_weights(&mut random));
            calculator.calculate(&face, Timestamp::from_nanos(frame * 16_000_000));
            for ((output, _), value) in calculator.outputs().zip(calculator.values()) {
                let info = formulas.info(output).unwrap();
                assert!((info.minimum..=info.maximum).contains(value), "{}: {value}", info.name);
            }
            // Every shape has an own output, so the answer is the input in every mode.
            let first = calculator.values()[0];
            assert_eq!(
                f64::from(first),
                face.get(blendshape_router_core::internal::Variable::Parameter(
                    Parameter::EyeSquintRight
                ))
            );
        }
        assert_eq!(calculator.failures(), 0);
    }
}
