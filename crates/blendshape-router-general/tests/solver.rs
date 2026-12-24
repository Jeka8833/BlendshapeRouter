//! The solver with the other protocols, and settings in the router.
use blendshape_router_core::internal::{Calculator, InputState, Selected};
use blendshape_router_core::{
    ConnectionConfig, DisableMode, ErrorCode, Formulas, OutputId, OutputPart, Parameter, Router,
    SolverMode, Timestamp,
};
use blendshape_router_general::*;

fn show(
    formulas: &'static Formulas,
    config: &ConnectionConfig,
    face: &[(Parameter, f32)],
) -> Vec<(String, f32)> {
    let selected = |n: i32| Selected { output: OutputId::new(n), value: true, binary: false };
    let selected: Vec<_> = formulas.outputs().iter().map(|o| selected(o.number)).collect();
    let mut calculator = Calculator::new(formulas, &selected, config).unwrap();
    let mut state = InputState::default();
    let source = state.add_source(&face.iter().map(|v| v.0).collect::<Vec<_>>()).unwrap();
    let values: Vec<f32> = face.iter().map(|v| v.1).collect();
    state.submit(source, Timestamp::from_nanos(0), &values).unwrap();
    calculator.calculate(state.inputs(), Timestamp::from_nanos(0));
    let name = |id: OutputId| formulas.info(id).unwrap().name;
    calculator.outputs().map(|o| name(o.0)).zip(calculator.values().iter().copied()).collect()
}
fn value(values: &[(String, f32)], name: &str) -> f32 {
    values.iter().find(|v| v.0 == name).unwrap_or_else(|| panic!("no {name}")).1
}

/// Not only 0.5, although a smile has two shapes in Unified Expressions.
#[test]
fn a_full_smile_is_a_full_smile() {
    let smile = [(Parameter::MouthCornerPullLeft, 1.0), (Parameter::MouthCornerPullRight, 1.0)];
    for mode in [SolverMode::Smooth, SolverMode::Exact, SolverMode::Graph] {
        let config = ConnectionConfig::new().with_mode(mode);
        for (formulas, name) in [
            (IfacialmocapOutput::formulas(), "mouthSmile_L"),
            (MeowfaceOutput::formulas(), "mouthSmileLeft"),
            (LivelinkOutput::formulas(), "MouthSmileLeft"),
            (BabbleOutput::formulas(), "/mouthSmileLeft"),
        ] {
            let smile = value(&show(formulas, &config, &smile), name);
            assert!((smile - 1.0).abs() < 1e-6, "{name} {mode:?}: {smile}");
        }
    }
}

/// FoxyFace has all shapes, so nothing may change on the way. The gaze always comes from the input.
#[test]
fn what_a_protocol_has_passes_unchanged() {
    let weight = |k: usize| (k * 37 % 101) as f32 / 101.0;
    let face: Vec<_> = Parameter::ALL[..98].iter().map(|p| (*p, weight(*p as usize))).collect();
    let config = ConnectionConfig::new();
    let foxyface = show(FoxyfaceOutput::formulas(), &config, &face);
    for (parameter, weight) in &face[..88] {
        assert_eq!(value(&foxyface, &format!("{parameter:?}")), *weight);
    }
    let livelink = show(LivelinkOutput::formulas(), &config, &face);
    for (parameter, weight) in &face[90..] {
        assert_eq!(value(&livelink, &format!("{parameter:?}")), *weight);
    }
}

#[test]
fn the_router_rejects_wrong_settings_and_keeps_the_old_ones() {
    let router = Router::new();
    let address = ([127, 0, 0, 1], 9).into();
    let id = connect_livelink(&router, address, LivelinkOptions::new()).unwrap();
    let half = |output: OutputId, part| {
        ConnectionConfig::new().with_disabled([output], part, DisableMode::Remove)
    };
    let jaw: OutputId = LivelinkOutput::JawOpen.into();
    let good = half(jaw, OutputPart::Whole);
    router.configure(id, good.clone()).unwrap();
    let count = router.outputs(id).unwrap().len();
    assert_eq!(count, LivelinkOutput::formulas().outputs().len() - 1);

    let error = |config| router.configure(id, config).unwrap_err().code();
    assert_eq!(error(half(jaw, OutputPart::Lower)), ErrorCode::Unsupported);
    assert_eq!(error(half(BabbleOutput::V2JawOpen.into(), OutputPart::Whole)), ErrorCode::NotFound);
    assert_eq!(router.config(id).unwrap(), good);
    let options = LivelinkOptions::new().with_config(half(jaw, OutputPart::Upper));
    assert_eq!(
        connect_livelink(&router, address, options).unwrap_err().code(),
        ErrorCode::Unsupported
    );
}
