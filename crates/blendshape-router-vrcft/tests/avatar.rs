//! `VrchatCalculator`: parameters of an avatar and their values, without network.
use blendshape_router_core::{
    ConnectionConfig, DisableMode, OutputPart, Parameter, SolverMode, Timestamp,
};
use blendshape_router_vrcft::{AvatarParameter, OscType, VrchatCalculator, VrchatOutput};

fn avatar(parameters: &[(&str, OscType)]) -> Vec<AvatarParameter> {
    let parameter = |(name, value_type): &(&str, OscType)| AvatarParameter {
        address: format!("/avatar/parameters/{name}"),
        value_type: *value_type,
    };
    parameters.iter().map(parameter).collect()
}

/// Values by the short name for one frame of a new avatar.
fn show(
    parameters: &[(&str, OscType)],
    config: ConnectionConfig,
    face: &[(Parameter, f32)],
) -> Vec<(String, f32)> {
    let calculator = VrchatCalculator::new();
    calculator.set_avatar(&avatar(parameters), config).unwrap();
    let source = calculator.add_source(&face.iter().map(|f| f.0).collect::<Vec<_>>()).unwrap();
    let values: Vec<f32> = face.iter().map(|f| f.1).collect();
    let frame = calculator.calculate_at(source, Timestamp::from_nanos(1), &values).unwrap();
    let names = calculator.parameters().into_iter();
    names.map(|p| p.address.replace("/avatar/parameters/", "")).zip(frame.values).collect()
}
fn graph() -> ConnectionConfig {
    ConnectionConfig::new().with_mode(SolverMode::Graph)
}

/// `tests/data/avatar.tsv` has the results of an independent Python implementation.
#[test]
fn names_and_bits_match_the_reference() {
    let mut checked = 0;
    for line in include_str!("data/avatar.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        match fields[..] {
            ["name", address, letter, expected, part] => {
                let value_type = if letter == "f" { OscType::Float32 } else { OscType::Bool };
                let calculator = VrchatCalculator::new();
                let parameter = AvatarParameter { address: address.into(), value_type };
                calculator.set_avatar(&[parameter], graph()).unwrap();
                let found = calculator.parameters();
                let name = |id| VrchatOutput::formulas().info(id).unwrap().name;
                let found_name = found.first().map_or("-".into(), |p| name(p.output));
                // New here: outputs that exist only in the binary form.
                if !found_name.starts_with("CombinedEyeLidExpanded") {
                    assert_eq!(found_name, expected, "{address} {part}");
                }
            }
            ["bits", name, count, value, expected] => {
                let count: usize = count.parse().unwrap();
                let mut names: Vec<_> = (0..count).map(|i| format!("{name}{}", 1 << i)).collect();
                names.push(format!("{name}Negative"));
                let parameters: Vec<_> =
                    names.iter().map(|n| (n.as_str(), OscType::Bool)).collect();
                let value: f32 = value.parse().unwrap();
                let shape = if value < 0.0 { Parameter::JawLeft } else { Parameter::JawRight };
                let shown = show(&parameters, graph(), &[(shape, value.abs())]);
                let bits: String = shown[..count].iter().map(|v| v.1.to_string()).collect();
                assert_eq!(bits, expected, "{count} bits of {value}");
                assert_eq!(shown[count].1, f32::from(u8::from(value < 0.0)));
            }
            _ => panic!("{line}"),
        }
        checked += 1;
    }
    assert!(checked > 1000);
}

/// A bool is on above 0.5, and a value without a sign never shows the
/// opposite movement.
#[test]
fn bools_and_values_without_a_sign() {
    use OscType::{Bool, Float32};
    let cheeks = [
        ("v2/CheekPuffSuckLeft", Bool),
        ("v2/CheekPuffSuckLeft1", Bool),
        ("v2/CheekPuffSuckLeft2", Bool),
    ];
    let values = |face| show(&cheeks, graph(), face).iter().map(|v| v.1).collect::<Vec<_>>();
    assert_eq!(values(&[(Parameter::CheekPuffLeft, 0.6)]), [1.0, 0.0, 1.0]);
    assert_eq!(values(&[(Parameter::CheekPuffLeft, 0.5)]), [0.0, 0.0, 1.0]);
    assert_eq!(values(&[(Parameter::CheekSuckLeft, 1.0)]), [0.0, 0.0, 0.0]);
    // The float shows both sides, the bits next to it only one.
    let both = [("v2/JawX", Float32), ("v2/JawX1", Bool)];
    let shown = show(&both, graph(), &[(Parameter::JawLeft, 1.0)]);
    assert_eq!([shown[0].1, shown[1].1], [-1.0, 0.0]);
}

/// The solver knows that the avatar cannot show the lower half, and moves other shapes instead.
#[test]
fn a_half_that_the_avatar_cannot_show_is_replaced() {
    use OscType::{Bool, Float32};
    let suck = [(Parameter::CheekSuckLeft, 1.0)];
    // All shapes except the left cheek.
    let direct = VrchatOutput::formulas().outputs().iter().filter(|o| o.number < 1088);
    let others: Vec<_> = direct
        .map(|o| (o.name, Float32))
        .filter(|o| !["v2/CheekSuckLeft", "v2/CheekPuffLeft"].contains(&o.0))
        .collect();
    let moved = |cheek: &[(&'static str, OscType)], config| {
        let shown = show(&[cheek, &others].concat(), config, &suck);
        shown.iter().skip(cheek.len()).map(|v| v.1).sum::<f32>()
    };
    let exact = || ConnectionConfig::new().with_mode(SolverMode::Exact);
    let bit = ("v2/CheekPuffSuckLeft1", Bool);
    let sign = ("v2/CheekPuffSuckLeftNegative", Bool);
    assert!(moved(&[bit], exact()) > 0.1);
    assert!(moved(&[bit, sign], exact()) < 1e-6);
    // The user can say that the movement must disappear.
    let remove = exact().with_disabled(
        [VrchatOutput::V2CheekPuffSuckLeft],
        OutputPart::Lower,
        DisableMode::Remove,
    );
    assert!(moved(&[bit], remove) < 1e-6);

    // An eyelid with a neutral value above 0 must still close without a sign.
    let lid = [("LeftEyeLidExpandedSqueeze1", Bool), ("LeftEyeLidExpandedSqueeze2", Bool)];
    let closed = show(&lid, exact(), &[(Parameter::EyeClosedLeft, 1.0)]);
    assert_eq!([closed[0].1, closed[1].1], [0.0, 0.0]);
    let open = show(&lid, exact(), &[(Parameter::EyeClosedLeft, 0.0)]);
    assert_eq!([open[0].1, open[1].1], [1.0, 1.0]);
}

/// The binary form of the old eyelids has its own formula.
#[test]
fn old_eyelids_have_two_formulas() {
    use OscType::{Bool, Float32};
    let lid = [
        ("LeftEyeLidExpanded", Float32),
        ("LeftEyeLidExpanded1", Bool),
        ("LeftEyeLidExpanded2", Bool),
    ];
    let shown = show(&lid, graph(), &[(Parameter::EyeWideLeft, 0.5)]);
    let values: Vec<_> = shown.iter().map(|v| v.1).collect();
    // Float: (4 * 1 + 0.5) / 5. Bits: the eye is wide open, so they show 0.5.
    assert_eq!(values, [0.9, 0.0, 1.0]);
}

/// One value for both eyes is off while the avatar has a parameter for every eyelid.
#[test]
fn the_eyelids_replace_the_value_for_both_eyes() {
    use OscType::{Bool, Float32};
    const CLOSED: &str = "/tracking/eye/EyesClosedAmount";
    const AMOUNT: VrchatOutput = VrchatOutput::NativeEyesClosedAmount;
    const LIDS: [VrchatOutput; 2] = [VrchatOutput::V2EyeLidLeft, VrchatOutput::V2EyeLidRight];
    let wink = [(Parameter::EyeClosedLeft, 1.0)];
    let (left, right) = (("FT/v2/EyeLidLeft", Float32), ("FT/v2/EyeLidRight", Float32));
    let default = ConnectionConfig::new;
    let sent = |lids: &[(&'static str, OscType)], config| {
        let shown = show(&[lids, &[(CLOSED, Float32)]].concat(), config, &wink);
        shown.iter().any(|v| v.0.ends_with(CLOSED))
    };

    // A wink is exact: the closed eye 0, the open one 0.75.
    for mode in [SolverMode::Smooth, SolverMode::Exact, SolverMode::Graph] {
        let shown = show(&[left, right, (CLOSED, Float32)], default().with_mode(mode), &wink);
        let values: Vec<_> = shown.iter().map(|v| v.1).collect();
        assert!(values.len() == 2 && values[0].abs() < 1e-6, "{mode:?}: {values:?}");
        assert!((values[1] - 0.75).abs() < 1e-6, "{mode:?}: {values:?}");
    }
    let bits = [("v2/EyeLidLeft1", Bool), ("v2/EyeLidLeft2", Bool), ("v2/EyeLidRight1", Bool)];
    assert!(!sent(&bits, default()));
    // All names for one eyelid. Closed, then open.
    for (left, right, open) in [
        ("v2/EyeOpenLeft", "v2/EyeOpenRight", [0.0, 1.0]),
        ("v2/EyeClosedLeft", "v2/EyeClosedRight", [1.0, 0.0]),
        ("LeftEyeLid", "RightEyeLid", [0.0, 1.0]),
        ("LeftEyeLidExpanded", "RightEyeLidExpanded", [0.0, 0.8]),
        ("LeftEyeLidExpandedSqueeze", "RightEyeLidExpandedSqueeze", [0.0, 0.8]),
    ] {
        let shown = show(&[(left, Float32), (right, Float32), (CLOSED, Float32)], default(), &wink);
        let near = |v: &(String, f32), e: f32| (v.1 - e).abs() < 1e-6;
        assert!(
            shown.len() == 2 && near(&shown[0], open[0]) && near(&shown[1], open[1]),
            "{shown:?}"
        );
        assert!(sent(&[(left, Float32)], default()), "only {left}");
    }
    // These do not move one eyelid.
    let others = ["v2/EyeLid", "v2/EyeWideLeft", "v2/EyeWideRight", "LeftEyeSqueeze"];
    assert!(sent(&others.map(|name| (name, Float32)), default()));
    // It is on by itself without one of them, also if the user has disabled it.
    assert!(sent(&[], default()) && sent(&[left], default()) && sent(&[right], default()));
    let without = |outputs: &[VrchatOutput], part| {
        default().with_disabled(outputs.to_vec(), part, DisableMode::Replace)
    };
    assert!(sent(&[left, right], without(&LIDS[..1], OutputPart::Whole)));
    assert!(!sent(&[left, right], without(&LIDS[..1], OutputPart::Upper)));
    // By hand, and off again.
    let by_hand = default().with_enabled([AMOUNT]);
    assert_eq!(by_hand.enabled(), [AMOUNT.into()]);
    assert!(sent(&[left, right], by_hand.clone()));
    // A wink stays exact next to a value for both eyes: this one, or the one of the avatar.
    for both in [CLOSED, "v2/EyeClosed"] {
        for mode in [SolverMode::Smooth, SolverMode::Exact, SolverMode::Graph] {
            for (one, lids) in [(0, [0.0, 0.75]), (1, [0.75, 0.0])] {
                let eye = [Parameter::EyeClosedLeft, Parameter::EyeClosedRight][one];
                let avatar = [left, right, (both, Float32)];
                let shown = show(&avatar, by_hand.clone().with_mode(mode), &[(eye, 1.0)]);
                let value = |name| shown.iter().find(|v| v.0.ends_with(name)).unwrap().1;
                let found = [value("EyeLidLeft"), value("EyeLidRight"), value(both)];
                let right =
                    found.iter().zip([lids[0], lids[1], 0.5]).all(|(a, b)| (a - b).abs() < 1e-6);
                assert!(right, "{both} {mode:?}: {found:?}");
            }
        }
    }
    let off = by_hand.with_disabled([AMOUNT], OutputPart::Whole, DisableMode::Replace);
    assert!(off.enabled().is_empty());
    assert!(!sent(&[left, right], off.clone()) && !sent(&[], off));
}

#[test]
fn an_avatar_and_its_settings_can_change() {
    use OscType::Float32;
    let calculator = VrchatCalculator::new();
    let source = calculator.add_source(&[Parameter::JawOpen, Parameter::JawRight]).unwrap();
    let at = |k: i64| Timestamp::from_nanos(k * 16_000_000);
    assert!(calculator.calculate_at(source, at(0), &[1.0, 1.0]).unwrap().values.is_empty());

    let first = avatar(&[("v2/JawOpen", Float32), ("Hat", OscType::Bool), ("v2/JawX", Float32)]);
    calculator.set_avatar(&first, ConnectionConfig::new()).unwrap();
    let names =
        || calculator.parameters().iter().map(|p| p.address[19..].to_string()).collect::<Vec<_>>();
    assert_eq!(names(), ["v2/JawOpen", "v2/JawX"]);
    let frame = calculator.calculate_at(source, at(1), &[0.5, 1.0]).unwrap();
    assert_eq!((frame.time, frame.values), (at(1), vec![0.5, 1.0]));

    let config = ConnectionConfig::new().with_disabled(
        [VrchatOutput::V2JawX],
        OutputPart::Whole,
        DisableMode::Remove,
    );
    calculator.configure(config.clone()).unwrap();
    assert_eq!(names(), ["v2/JawOpen"]);
    // Only the smoothing: the solver goes on.
    let slow = config.with_smoothing(0.0, 1.0).unwrap();
    calculator.configure(slow.clone()).unwrap();
    assert_eq!(calculator.config(), slow);
    // A mistake changes nothing.
    let wrong = ConnectionConfig::new().with_disabled(
        [VrchatOutput::V2JawOpen],
        OutputPart::Lower,
        DisableMode::Remove,
    );
    assert!(
        calculator.configure(wrong.clone()).is_err() && calculator.set_avatar(&[], wrong).is_err()
    );
    assert_eq!((calculator.config(), names().len()), (slow, 1));

    calculator.set_avatar(&avatar(&[("JawOpen", Float32)]), ConnectionConfig::new()).unwrap();
    assert_eq!(names(), ["JawOpen"]);
}
