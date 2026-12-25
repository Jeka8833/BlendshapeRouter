//! All formulas of all protocols against values that were calculated independently in Python.
#![cfg(all(feature = "vrcft", feature = "general"))]

use blendshape_router_core::internal::{Formula, InputState, OutputFormula, Variable};
use blendshape_router_core::{Formulas, Parameter, Timestamp};
use blendshape_router_general::{
    BabbleOutput, FoxyfaceOutput, IfacialmocapOutput, LivelinkOutput, MeowfaceOutput,
};
use blendshape_router_vrcft::VrchatOutput;
use std::collections::{BTreeMap, BTreeSet};

/// The value 255 of a component means the binary form.
const BINARY: u8 = 255;

/// Reads `data/formulas.bin`, made by `tools/reference/formulas.py`. All numbers are little-endian:
/// - "BRRF", the number of frames (`u32`), the number of rows (`u32`);
/// - for every frame 115 `f32`: `Parameter::ALL` in its order, a rotation of four zeros means "not given";
/// - for every row the protocol and the output (a length as `u8` and the text) and the component (`u8`);
/// - for every row one `f64` per frame, the right value.
struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn bytes(&mut self, count: usize) -> &'a [u8] {
        let (now, later) = self.0.split_at(count);
        self.0 = later;
        now
    }
    fn array<const N: usize>(&mut self) -> [u8; N] {
        self.bytes(N).try_into().unwrap()
    }
    fn number(&mut self) -> usize {
        u32::from_le_bytes(self.array()) as usize
    }
    fn text(&mut self) -> &'a str {
        let [length] = self.array();
        str::from_utf8(self.bytes(length.into())).unwrap()
    }
}

fn protocols() -> [(&'static str, &'static Formulas); 6] {
    [
        ("vrchat", VrchatOutput::formulas()),
        ("ifacialmocap", IfacialmocapOutput::formulas()),
        ("meowface", MeowfaceOutput::formulas()),
        ("foxyface", FoxyfaceOutput::formulas()),
        ("livelink", LivelinkOutput::formulas()),
        ("babble", BabbleOutput::formulas()),
    ]
}

/// Every formula with its protocol, output and component.
fn formulas() -> impl Iterator<Item = (&'static str, &'static OutputFormula, u8, &'static Formula)>
{
    protocols().into_iter().flat_map(|(protocol, formulas)| {
        formulas.outputs().iter().flat_map(move |output| {
            let values = output.values.iter().enumerate().map(|(k, f)| (k as u8, f));
            let all = values.chain(output.binary.iter().map(|f| (BINARY, f)));
            all.map(move |(component, formula)| (protocol, output, component, formula))
        })
    })
}

#[test]
fn every_formula_matches_the_reference() {
    let mut file = Reader(include_bytes!("data/formulas.bin"));
    assert_eq!(&file.array(), b"BRRF");
    let (frames, rows) = (file.number(), file.number());

    let rotations = &Parameter::ALL[103..];
    let mut state = InputState::default();
    let numbers = state.add_source(&Parameter::ALL[..103]).unwrap();
    let sources: Vec<_> = rotations.iter().map(|p| state.add_source(&[*p]).unwrap()).collect();
    let mut inputs = Vec::new();
    for frame in 0..frames {
        let time = Timestamp::from_nanos(frame as i64);
        let values: Vec<f32> = (0..115).map(|_| f32::from_le_bytes(file.array())).collect();
        state.submit(numbers, time, &values[..103]).unwrap();
        for (k, source) in sources.iter().enumerate() {
            let rotation = &values[103 + 4 * k..][..4];
            if rotation == [0.0; 4] {
                state.clear(&[rotations[k]]);
            } else {
                state.submit(*source, time, rotation).unwrap();
            }
        }
        inputs.push(state.inputs().clone());
    }

    let names: Vec<_> =
        (0..rows).map(|_| (file.text(), file.text(), file.array::<1>()[0])).collect();
    let mut expected = BTreeMap::new();
    for name in names {
        let values: Vec<_> = (0..frames).map(|_| f64::from_le_bytes(file.array())).collect();
        assert!(expected.insert(name, values).is_none(), "{name:?} twice");
    }
    assert!(file.0.is_empty());

    let mut wrong = Vec::new();
    for (protocol, output, component, formula) in formulas() {
        // The order in the packet is the name for Live Link: there are no names in the protocol.
        let Some(expected) = expected.remove(&(protocol, output.name, component)) else {
            wrong.push(format!("{protocol} {} {component}: no reference", output.name));
            continue;
        };
        for (frame, (inputs, expected)) in inputs.iter().zip(expected).enumerate() {
            let value = formula.value(inputs);
            let in_range = (output.minimum - 1e-9..=output.maximum + 1e-9).contains(&value);
            if !in_range || (value - expected).abs() > 1e-9 {
                let name = output.name;
                wrong.push(format!(
                    "{protocol} {name} {component}, frame {frame}: {value}, not {expected}"
                ));
                break;
            }
        }
    }
    wrong.extend(expected.keys().map(|k| format!("{k:?}: there is no such output")));
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

/// VRChat avatars and the module of FoxyFace turn the head by 90 degrees for 1.
#[test]
fn head_outputs_are_parts_of_90_degrees() {
    let vrchat = [VrchatOutput::V2HeadPitch, VrchatOutput::V2HeadYaw, VrchatOutput::V2HeadRoll];
    let foxyface = [FoxyfaceOutput::HeadPitch, FoxyfaceOutput::HeadYaw, FoxyfaceOutput::HeadRoll];
    for axis in 0..3 {
        for degrees in [-90.0_f32, -45.0, 0.0, 45.0, 90.0] {
            let (sine, cosine) = (degrees.to_radians() / 2.0).sin_cos();
            let mut rotation = [0.0, 0.0, 0.0, cosine];
            rotation[axis] = sine;
            let mut state = InputState::default();
            let source = state.add_source(&[Parameter::HeadRotation]).unwrap();
            state.submit(source, Timestamp::from_nanos(0), &rotation).unwrap();
            for other in 0..3 {
                let expected = if other == axis { f64::from(degrees) / 90.0 } else { 0.0 };
                for (formulas, output) in [
                    (VrchatOutput::formulas(), vrchat[other].into()),
                    (FoxyfaceOutput::formulas(), foxyface[other].into()),
                ] {
                    let found = formulas.find(output).unwrap();
                    let value = found.values[0].value(state.inputs());
                    assert!((value - expected).abs() < 1e-6, "{} {degrees}: {value}", found.name);
                }
            }
        }
    }
}

/// Without data every output is neutral. Only the ones about open eyes and "in the middle" are not 0.
#[test]
fn neutral_values() {
    let mut other = BTreeMap::new();
    for (protocol, formulas) in protocols() {
        for output in formulas.outputs() {
            let info = formulas.info(blendshape_router_core::OutputId::new(output.number)).unwrap();
            assert_eq!(info.name, output.name);
            assert!(info.minimum <= info.neutral && info.neutral <= info.maximum);
            // A half exists exactly when there is room for it, except the constant outputs.
            let constant = info.upper.is_empty() && info.lower.is_empty();
            assert_eq!(info.neutral < info.maximum, !info.upper.is_empty() || constant, "{info:?}");
            assert_eq!(info.neutral > info.minimum, !info.lower.is_empty() || constant, "{info:?}");
            if constant {
                assert!(protocol == "meowface" && info.name.starts_with("Position"), "{info:?}");
            }
            if info.neutral != 0.0 {
                other.insert(format!("{protocol} {}", info.name), info.neutral);
            }
        }
    }
    let expect = |name: &str, value| assert_eq!(other.get(name), Some(&value), "{name}");
    expect("vrchat v2/EyeOpenLeft", 1.0);
    expect("vrchat v2/EyeLidLeft", 0.75);
    expect("vrchat v2/PupilDilation", 0.5);
    expect("vrchat EyeLidExpanded", 0.8);
    expect("vrchat TongueSteps", -1.0);
    expect("vrchat CombinedEyeLidExpanded", 1.0);
    expect("foxyface EyeOpennessRight", 1.0);
    expect("babble /leftEyeLid", 1.0);
    let known = ["Open", "Lid", "Dilation", "TongueSteps"];
    assert!(other.keys().all(|n| known.iter().any(|k| n.contains(k))), "{other:?}");
}

/// The solver needs linear formulas of shapes: all composite `v2/` formulas are linear, and the ones with
/// `min`, `max` and `pow` are not.
#[test]
fn linear_formulas() {
    let mut functions = BTreeSet::new();
    for (protocol, output, component, formula) in formulas() {
        if let Formula::Function { .. } = formula {
            assert!(protocol == "meowface" || !output.name.starts_with("v2/"), "{}", output.name);
            functions.insert((protocol, output.name, component));
        }
    }
    assert!(functions.contains(&("vrchat", "MouthSmileLeft", 0)));
    assert!(!functions.contains(&("vrchat", "PuffSuckLeft", 0)));
    assert!(functions.iter().all(|(p, n, _)| *p != "meowface" || n.starts_with("head")));

    let find = |name| formulas().find(|(_, o, ..)| o.name == name).unwrap().3;
    let Formula::Linear { constant, terms } = find("v2/BrowExpressionLeft") else { panic!() };
    let shape = Variable::Parameter;
    assert_eq!(*constant, 0.0);
    assert_eq!(
        *terms,
        [
            (0.5, shape(Parameter::BrowInnerUpLeft)),
            (0.5, shape(Parameter::BrowOuterUpLeft)),
            (-0.75, shape(Parameter::BrowLowererLeft)),
            (-0.25, shape(Parameter::BrowPinchLeft)),
        ]
    );
}

#[test]
fn halves() {
    use Parameter::*;
    let info = |output: VrchatOutput| VrchatOutput::formulas().info(output.into()).unwrap();
    let halves = |output| (info(output).upper, info(output).lower);
    assert_eq!(
        halves(VrchatOutput::V2CheekPuffSuckRight),
        (vec![CheekPuffRight], vec![CheekSuckRight])
    );
    assert_eq!(halves(VrchatOutput::V2EyeLidLeft), (vec![EyeWideLeft], vec![EyeClosedLeft]));
    assert_eq!(halves(VrchatOutput::V2EyeOpenLeft), (vec![], vec![EyeClosedLeft]));
    assert_eq!(halves(VrchatOutput::V2JawOpen), (vec![JawOpen], vec![]));
    assert_eq!(
        halves(VrchatOutput::V2EyeLeftX),
        (vec![EyeLookInLeft, EyeRotationLeft], vec![EyeLookOutLeft, EyeRotationLeft])
    );
    assert_eq!(halves(VrchatOutput::V2HeadYaw), (vec![HeadRotation], vec![HeadRotation]));
    assert_eq!(halves(VrchatOutput::JawOpenApe), (vec![JawOpen], vec![MouthClosed]));
    // Both are needed at once.
    assert_eq!(
        halves(VrchatOutput::LeftEyeSqueezeToggle),
        (vec![EyeSquintLeft, EyeClosedLeft], vec![])
    );
    assert!(VrchatOutput::formulas().info(blendshape_router_core::OutputId::new(1)).is_none());
}
