//! Generated face movement for tests and benchmarks: blinks, looks, speech and expressions that start
//! in 40 to 150 ms. There are no real recordings.
use blendshape_router_core::Parameter;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};

pub const FPS: f64 = 60.0;
/// Shapes of the face and the tongue: the first parameters.
pub const SHAPES: usize = 98;
/// Values of the shapes, by the number of the parameter.
pub type Frame = [f64; SHAPES];

/// A trailing `*` means both sides.
type Pose = &'static [(&'static str, f64)];

const BROWS: &[Pose] = &[
    &[("BrowInnerUp*", 0.9), ("BrowOuterUp*", 0.9), ("EyeWide*", 0.4)],
    &[("BrowInnerUp*", 1.0), ("BrowPinch*", 0.5)],
    &[("BrowLowerer*", 1.0), ("BrowPinch*", 0.8), ("EyeSquint*", 0.4)],
    &[("EyeWide*", 1.0), ("BrowOuterUp*", 0.6)],
    &[("BrowOuterUpLeft", 1.0), ("BrowLowererRight", 0.6)],
];
const SPEECH: &[Pose] = &[
    &[("JawOpen", 0.7), ("MouthLowerDown*", 0.4), ("MouthUpperUp*", 0.2)],
    &[("JawOpen", 0.25), ("MouthStretch*", 0.4), ("MouthCornerPull*", 0.2)],
    &[("JawOpen", 0.35), ("LipFunnelLower*", 0.7), ("LipFunnelUpper*", 0.7)],
    &[("JawOpen", 0.1), ("LipPuckerLower*", 0.8), ("LipPuckerUpper*", 0.8)],
    &[("MouthPress*", 0.6), ("LipSuckLower*", 0.3), ("LipSuckUpper*", 0.3)],
    &[("JawOpen", 0.3), ("MouthClosed", 0.3)],
    &[],
];
const EXPRESSIONS: &[Pose] = &[
    &[("MouthCornerPull*", 1.0), ("MouthCornerSlant*", 0.6), ("CheekSquint*", 0.7)],
    &[("MouthCornerPullLeft", 0.8), ("MouthCornerSlantLeft", 0.6), ("CheekSquintLeft", 0.4)],
    &[("MouthFrown*", 0.9), ("MouthRaiserLower", 0.7), ("MouthRaiserUpper", 0.4)],
    &[("NoseSneer*", 1.0), ("MouthUpperUp*", 0.6), ("MouthUpperDeepen*", 0.5)],
    &[("MouthTightener*", 0.9), ("MouthPress*", 0.5), ("NasalDilation*", 0.7)],
    &[("CheekPuff*", 1.0), ("MouthPress*", 0.4)],
    &[("CheekSuck*", 1.0), ("LipPuckerUpper*", 0.5), ("LipPuckerLower*", 0.5)],
    &[("MouthStretch*", 0.9), ("NeckFlex*", 0.8), ("MouthDimple*", 0.3)],
    &[("LipSuckCorner*", 0.9), ("LipSuckUpper*", 0.7), ("NasalConstrict*", 0.5)],
    &[("MouthUpperLeft", 0.8), ("MouthLowerLeft", 0.8), ("JawLeft", 0.4)],
    &[("MouthUpperRight", 0.8), ("MouthLowerRight", 0.8), ("JawRight", 0.4)],
];
const JAW: &[Pose] = &[
    &[("JawLeft", 0.8)],
    &[("JawRight", 0.8)],
    &[("JawForward", 0.8)],
    &[("JawBackward", 0.8)],
    &[("JawClench", 1.0), ("JawMandibleRaise", 0.5)],
    &[("ThroatSwallow", 1.0), ("JawMandibleRaise", 0.6)],
];
const TONGUE: &[Pose] = &[
    &[("TongueOut", 1.0), ("TongueUp", 0.8)],
    &[("TongueOut", 0.7), ("TongueDown", 0.8), ("TongueFlat", 0.4)],
    &[("TongueLeft", 0.9), ("TongueTwistLeft", 0.6)],
    &[("TongueRight", 0.9), ("TongueTwistRight", 0.6)],
    &[("TongueRoll", 1.0), ("TongueOut", 0.4)],
    &[("TongueCurlUp", 0.9), ("TongueSquish", 0.5)],
    &[("TongueBendDown", 0.9)],
];
const BLINK: &[Pose] = &[&[("EyeClosed*", 1.2), ("EyeSquint*", 0.2)]];

/// A face cannot do both at once: only the difference remains.
const OPPOSITES: &[(&str, &str)] = &[
    ("JawLeft", "JawRight"),
    ("JawForward", "JawBackward"),
    ("MouthUpperLeft", "MouthUpperRight"),
    ("MouthLowerLeft", "MouthLowerRight"),
    ("CheekPuffLeft", "CheekSuckLeft"),
    ("CheekPuffRight", "CheekSuckRight"),
    ("TongueLeft", "TongueRight"),
    ("TongueUp", "TongueDown"),
    ("TongueCurlUp", "TongueBendDown"),
    ("TongueFlat", "TongueSquish"),
];

/// How often poses start and how long they stay, in seconds.
struct Stream {
    poses: &'static [Pose],
    pause: (f64, f64),
    attack: (f64, f64),
    hold: (f64, f64),
}

const STREAMS: &[Stream] = &[
    Stream { poses: BROWS, pause: (0.2, 1.8), attack: (0.05, 0.15), hold: (0.03, 0.5) },
    Stream { poses: EXPRESSIONS, pause: (0.1, 1.5), attack: (0.05, 0.15), hold: (0.03, 0.5) },
    Stream { poses: JAW, pause: (0.4, 2.4), attack: (0.05, 0.15), hold: (0.03, 0.3) },
    Stream { poses: SPEECH, pause: (0.07, 0.15), attack: (0.07, 0.15), hold: (0.0, 0.01) },
    Stream { poses: BLINK, pause: (0.4, 2.5), attack: (0.06, 0.08), hold: (0.02, 0.04) },
    Stream { poses: TONGUE, pause: (0.1, 0.5), attack: (0.05, 0.15), hold: (0.0, 0.25) },
];

fn number(name: &str) -> usize {
    let found = Parameter::ALL[..SHAPES].iter().find(|p| format!("{p:?}") == name);
    found.unwrap_or_else(|| panic!("unknown shape {name}")).number() as usize
}

/// Smooth movement from 0 to 1.
fn ease(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * t * (10.0 + t * (6.0 * t - 15.0))
}

/// Frames of clean movement.
pub fn motion(frames: usize, seed: u64) -> Vec<Frame> {
    let mut random = StdRng::seed_from_u64(seed);
    let mut result = vec![[0.0; SHAPES]; frames];
    let end = frames as f64 / FPS;
    for stream in STREAMS {
        let mut start = random.random_range(-0.5..0.5);
        while start < end {
            let pose = stream.poses[random.random_range(0..stream.poses.len())];
            let strength = random.random_range(0.4..1.15);
            let attack = random.random_range(stream.attack.0..stream.attack.1);
            let leave = attack + random.random_range(stream.hold.0..stream.hold.1);
            let release = random.random_range(0.08..0.2);
            for (name, value) in pose {
                let stem = name.trim_end_matches('*');
                let sides: &[&str] = if stem == *name { &[""] } else { &["Left", "Right"] };
                for side in sides {
                    let shape = number(&format!("{stem}{side}"));
                    let value = value * strength * random.random_range(0.75..1.1);
                    let first = (start * FPS).max(0.0) as usize;
                    let last = ((start + leave + release) * FPS).max(0.0) as usize + 2;
                    for (k, frame) in result.iter_mut().enumerate().take(last).skip(first) {
                        let t = k as f64 / FPS - start;
                        frame[shape] += value * (ease(t / attack) - ease((t - leave) / release));
                    }
                }
            }
            start += random.random_range(stream.pause.0..stream.pause.1);
        }
    }
    look(&mut result, &mut random);
    let opposites: Vec<_> = OPPOSITES.iter().map(|(a, b)| (number(a), number(b))).collect();
    for frame in &mut result {
        for (a, b) in &opposites {
            let difference = frame[*a] - frame[*b];
            (frame[*a], frame[*b]) = (difference.max(0.0), (-difference).max(0.0));
        }
        frame.iter_mut().for_each(|v| *v = v.clamp(0.0, 1.0));
    }
    result
}

/// Fast looks to random points.
fn look(frames: &mut [Frame], random: &mut StdRng) {
    let shapes = |a: &str, b: &str| [a, b].map(|n| number(&format!("EyeLook{n}")));
    let (right, left) = (shapes("InLeft", "OutRight"), shapes("OutLeft", "InRight"));
    let (up, down) = (shapes("UpLeft", "UpRight"), shapes("DownLeft", "DownRight"));
    let (mut from, mut to, mut start, mut next) = ([0.0; 2], [0.0; 2], 0.0, 0.0);
    for (k, frame) in frames.iter_mut().enumerate() {
        let t = k as f64 / FPS;
        if t >= next {
            (from, start) = (to, t);
            to = [random.random_range(-0.9..0.9), random.random_range(-0.7..0.7)];
            next = t + random.random_range(0.15..0.9);
        }
        let part = ease((t - start) / 0.045);
        let [x, y] = [0, 1].map(|i| from[i] + (to[i] - from[i]) * part);
        for (shapes, value) in [(right, x), (left, -x), (up, y), (down, -y)] {
            shapes.iter().for_each(|s| frame[*s] = value.max(0.0));
        }
    }
}

/// `share` of the numbers from 0 to `count`, ordered.
pub fn choose(count: usize, share: f64, seed: u64) -> Vec<usize> {
    let mut random = StdRng::seed_from_u64(seed ^ 0x5eed);
    let mut order: Vec<(u32, usize)> = (0..count).map(|i| (random.random(), i)).collect();
    order.sort_unstable();
    order.truncate((count as f64 * share).round() as usize);
    let mut chosen: Vec<usize> = order.into_iter().map(|o| o.1).collect();
    chosen.sort_unstable();
    chosen
}
