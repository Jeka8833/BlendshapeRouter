//! Finds out what the parameters of an avatar show: numbers, bits of a number, or a switch.
use crate::{OscType, VrchatOutput};
use blendshape_router_core::OutputId;
use blendshape_router_core::internal::{Layout, Message, OutputFormula, Show};
use std::collections::HashMap;
use std::sync::LazyLock;

/// The face tracking of VRChat itself: one message with one byte for every key.
pub(crate) const FACE: &str = "/tracking/face/v1";
/// Keys of [`FACE`].
pub(crate) const FACE_KEYS: u32 = 102;
/// The output of the first key, the others follow in the order of the bytes.
const FIRST_KEY: i32 = VrchatOutput::NativeFaceEyeLookOutRight as i32;

/// Parameters that move one eyelid, left and right.
const EYELIDS: [[VrchatOutput; 2]; 6] = {
    use VrchatOutput::*;
    [
        [V2EyeLidLeft, V2EyeLidRight],
        [V2EyeOpenLeft, V2EyeOpenRight],
        [V2EyeClosedLeft, V2EyeClosedRight],
        [LeftEyeLid, RightEyeLid],
        [LeftEyeLidExpanded, RightEyeLidExpanded],
        [LeftEyeLidExpandedSqueeze, RightEyeLidExpandedSqueeze],
    ]
};

/// More bits are not accepted.
const MAXIMUM_BITS: u32 = 32;

/// All outputs, the longest names first: `v2/JawOpen` must be found before `JawOpen`.
static OUTPUTS: LazyLock<Vec<&'static OutputFormula>> = LazyLock::new(|| {
    let outputs = VrchatOutput::formulas().outputs().iter();
    // The keys have no own addresses.
    let mut outputs: Vec<_> = outputs.filter(|o| !o.name.starts_with(FACE)).collect();
    outputs.sort_by_key(|o| std::cmp::Reverse(o.name.len()));
    outputs
});

/// The part of a value that one parameter shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Number,
    Bool,
    Negative,
    /// Number of the bit.
    Bit(u8),
}

/// Whether the avatar takes the face tracking of VRChat itself.
pub(crate) fn has_face(parameters: &[(&str, &[OscType])]) -> bool {
    parameters.contains(&(FACE, &[OscType::Blob]))
}

/// The messages for the parameters that the library can send. The tag is the place in `parameters`, the
/// keys of [`FACE`] come after all of them.
pub(crate) fn layout(parameters: &[(&str, &[OscType])]) -> Layout {
    let has_face = has_face(parameters);
    let mut found = Vec::new();
    // Per output: number of bits and whether there is a sign.
    let mut binary: HashMap<i32, (u8, bool)> = HashMap::new();
    for (tag, (address, types)) in parameters.iter().enumerate() {
        // The face has the eyes too, and VRChat would take the direction from the other address.
        if has_face && address.starts_with("/tracking/eye/") {
            continue;
        }
        let Some((output, part)) = find(address, types) else { continue };
        let (bits, signed) = binary.entry(output.number).or_default();
        match part {
            Part::Bit(index) => *bits = (*bits).max(index + 1),
            Part::Negative => *signed = true,
            _ => {}
        }
        found.push((tag as u32, output.number, part));
    }
    let message = |(tag, number, part): (u32, i32, Part)| {
        let (count, signed) = binary[&number];
        let show = match part {
            Part::Number => Show::Numbers,
            Part::Bool => Show::AboveHalf,
            Part::Negative => Show::Negative,
            Part::Bit(index) => Show::Bit { index, count, signed },
        };
        Message { tag, output: OutputId::new(number), show }
    };
    let mut messages: Vec<_> = found.into_iter().map(message).collect();
    if has_face {
        messages.extend((0..FACE_KEYS).map(|key| Message {
            tag: parameters.len() as u32 + key,
            output: OutputId::new(FIRST_KEY + key as i32),
            show: Show::Numbers,
        }));
    }
    // One value for both eyes. VRChat needs it only if the avatar has no parameter for every eyelid, and
    // the solver would take it first, so a wink would move both eyelids.
    let has = |lid: &OutputId| messages.iter().any(|m| m.output == *lid);
    let lids = EYELIDS.map(|pair| pair.map(OutputId::from)).into_iter();
    let lids = lids.filter(|pair| pair.iter().all(has));
    let replaced =
        lids.map(|pair| (VrchatOutput::NativeEyesClosedAmount.into(), pair.into())).collect();
    // Without them VRChat blinks and looks around by itself, after 10 s. Zeros from a tracker that sees only the
    // mouth would stop that.
    let only_with_data =
        [VrchatOutput::NativeEyesClosedAmount, VrchatOutput::NativeLeftRightPitchYaw]
            .map(OutputId::from)
            .into();
    Layout { messages, replaced, only_with_data }
}

fn find(address: &str, types: &[OscType]) -> Option<(&'static OutputFormula, Part)> {
    // Any name with this ending fits, also `MyJawOpen`.
    match types {
        [OscType::Float32] => {
            let fits = |o: &&&OutputFormula| o.values.len() == 1 && address.ends_with(o.name);
            OUTPUTS.iter().find(fits).map(|o| (*o, Part::Number))
        }
        [OscType::Bool] => {
            let without_sign = address.strip_suffix("Negative");
            let bit = bit(address);
            OUTPUTS.iter().find_map(|o| {
                let part = if !o.values.is_empty() && address.ends_with(o.name) {
                    Part::Bool
                } else if without_sign.is_some_and(|a| a.ends_with(o.name)) {
                    Part::Negative
                } else {
                    let (address, index) = bit?;
                    if !address.ends_with(o.name) {
                        return None;
                    }
                    Part::Bit(index)
                };
                Some((*o, part))
            })
        }
        // `/tracking/eye/LeftRightPitchYaw`.
        [OscType::Float32, ..] if types.iter().all(|t| *t == OscType::Float32) => {
            let fits = |o: &&&OutputFormula| o.values.len() == types.len() && o.name == address;
            OUTPUTS.iter().find(fits).map(|o| (*o, Part::Number))
        }
        _ => None,
    }
}

/// `JawOpen4` is the bit number 2 of `JawOpen`.
fn bit(address: &str) -> Option<(&str, u8)> {
    let name = address.trim_end_matches(|c: char| c.is_ascii_digit());
    let value: u64 = address[name.len()..].parse().ok()?;
    let index = value.trailing_zeros();
    (value.is_power_of_two() && index < MAXIMUM_BITS).then_some((name, index as u8))
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOAT: &[OscType] = &[OscType::Float32];
    const BOOL: &[OscType] = &[OscType::Bool];

    fn one(address: &str, types: &[OscType]) -> Option<(&'static str, Show)> {
        let layout = layout(&[(address, types)]);
        let message = layout.messages.first()?;
        let name = OUTPUTS.iter().find(|o| o.number == message.output.number()).unwrap().name;
        Some((name, message.show))
    }

    #[test]
    fn names_are_found_with_any_beginning() {
        let numbers = |name| Some((name, Show::Numbers));
        assert_eq!(one("/avatar/parameters/v2/JawOpen", FLOAT), numbers("v2/JawOpen"));
        assert_eq!(one("/avatar/parameters/FT/v2/JawOpen", FLOAT), numbers("v2/JawOpen"));
        assert_eq!(one("/avatar/parameters/JawOpen", FLOAT), numbers("JawOpen"));
        // Only the ending counts.
        assert_eq!(one("/avatar/parameters/MyJawOpen", FLOAT), numbers("JawOpen"));
        assert_eq!(one("/avatar/parameters/v2/Head/Yaw", FLOAT), numbers("v2/Head/Yaw"));
        assert_eq!(one("/avatar/parameters/JawOpenn", FLOAT), None);
        assert_eq!(one("/avatar/parameters/v2/JawOpen", &[OscType::Int32]), None);
        assert_eq!(one("/avatar/parameters/v2/JawOpen", &[]), None);
        let eyes = "/tracking/eye/LeftRightPitchYaw";
        assert_eq!(one(eyes, &[OscType::Float32; 4]), numbers(eyes));
        assert_eq!(one(eyes, FLOAT), None);
        let closed = "/tracking/eye/EyesClosedAmount";
        assert_eq!(one(closed, FLOAT), numbers(closed));
    }

    #[test]
    fn bools_and_bits() {
        let show = |address| one(address, BOOL).unwrap().1;
        assert_eq!(show("/avatar/parameters/v2/JawX"), Show::AboveHalf);
        assert_eq!(show("/avatar/parameters/v2/JawXNegative"), Show::Negative);
        let bit = |index| Show::Bit { index, count: index + 1, signed: false };
        assert_eq!(show("/avatar/parameters/v2/JawX1"), bit(0));
        assert_eq!(show("/avatar/parameters/v2/JawX16"), bit(4));
        assert_eq!(show("/avatar/parameters/v2/JawX2147483648"), bit(31));
        for wrong in ["v2/JawX3", "v2/JawX0", "v2/JawX4294967296", "v2/JawX12", "v2/JawXPositive"] {
            assert_eq!(one(wrong, BOOL), None, "{wrong}");
        }
        // Only the binary form exists.
        let combined = "/avatar/parameters/CombinedEyeLidExpandedSqueeze";
        assert_eq!(one(&format!("{combined}2"), BOOL).unwrap().0, "CombinedEyeLidExpandedSqueeze");
    }

    #[test]
    fn bits_know_their_neighbours() {
        let names = ["v2/JawX1", "Hat", "v2/JawX4", "v2/JawXNegative", "v2/JawX"];
        let types = [BOOL, BOOL, BOOL, BOOL, FLOAT];
        let parameters: Vec<_> = names.into_iter().zip(types).collect();
        let messages = layout(&parameters).messages;
        let shows: Vec<_> = messages.iter().map(|m| (m.tag, m.show)).collect();
        // The missing bit 2 still counts.
        let bit = |index| Show::Bit { index, count: 3, signed: true };
        assert_eq!(shows, [(0, bit(0)), (2, bit(2)), (3, Show::Negative), (4, Show::Numbers)]);
    }

    #[test]
    fn the_native_face_replaces_the_native_eyes() {
        let eyes = [OscType::Float32; 4];
        let closed = "/tracking/eye/EyesClosedAmount";
        let list: [(&str, &[OscType]); 4] = [
            ("/tracking/eye/LeftRightPitchYaw", &eyes),
            (FACE, &[OscType::Blob]),
            (closed, FLOAT),
            ("/avatar/parameters/v2/JawOpen", FLOAT),
        ];
        let messages = layout(&list).messages;
        assert_eq!((messages[0].tag, messages[0].output), (3, VrchatOutput::V2JawOpen.into()));
        // The order of the documentation, and a tag for every key.
        let keys = include_str!("../tests/data/vrchat-face-v1.txt").lines().skip(1);
        let mut count = 0;
        for (place, (line, message)) in keys.zip(&messages[1..]).enumerate() {
            let info = VrchatOutput::formulas().info(message.output).unwrap();
            let key = info.name.strip_prefix("/tracking/face/v1/").unwrap();
            assert_eq!(line, format!("{place} {key}"));
            assert_eq!((message.tag, message.show), (4 + place as u32, Show::Numbers));
            assert_eq!((info.minimum, info.neutral, info.maximum), (0.0, 0.0, 1.0));
            count += 1;
        }
        assert_eq!((count, messages.len()), (FACE_KEYS as usize, 103));
        // Without the face the eyes have their own addresses.
        assert_eq!(layout(&[list[0], list[2]]).messages.len(), 2);
        assert_eq!(one(FACE, FLOAT), None);
        assert_eq!(one("/tracking/face/v1/JawOpen", FLOAT).unwrap().0, "JawOpen");
    }
}
