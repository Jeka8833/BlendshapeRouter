//! MeowFace: JSON with everything in every packet.
use crate::MeowfaceOutput;
use crate::send::{Milliseconds, Udp, Values, angles, outputs, short};
use blendshape_router_core::{Packet, Protocol, Result};
use serde_json::{Value, json};

pub(crate) struct Sender {
    udp: Udp,
    time: Milliseconds,
}

impl Sender {
    pub(crate) fn new(udp: Udp) -> Self {
        Self { udp, time: Milliseconds::default() }
    }
}

/// `face`: there is data. The receiver must not think during a repeat that the face is lost.
pub(crate) fn encode(values: &Values, face: bool, time: i64) -> Value {
    let vector = |v: [f32; 3]| json!({ "x": short(v[0]), "y": short(v[1]), "z": short(v[2]) });
    let zero = vector([0.0; 3]);
    let mut packet = json!({
        "Hotkey": -1, "FaceFound": face, "Timestamp": time,
        "Rotation": zero, "Position": zero, "VNyanPos": zero, "EyeLeft": zero, "EyeRight": zero,
    });
    let mut shapes = Vec::new();
    for (_, name, values) in outputs(MeowfaceOutput::formulas(), values) {
        let number = values[0].1;
        // `PositionX` is a part of `Position`, `Rotation` is a whole vector.
        let part = name.split_at_checked(name.len() - 1);
        match part.filter(|p| ["Position", "VNyanPos"].contains(&p.0)) {
            Some((name, axis)) => {
                packet[name][axis.to_ascii_lowercase()] = json!(short(number));
            }
            None if packet.get(name).is_some() => packet[name] = vector(angles(values)),
            None => shapes.push(json!({ "k": name, "v": short(number) })),
        }
    }
    packet["BlendShapes"] = shapes.into();
    packet
}

impl Protocol for Sender {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        let packet = encode(packet.values(), true, self.time.of(packet.time()));
        self.udp.send(packet.to_string().as_bytes())
    }
    fn send_idle(&mut self, neutral: &Packet<'_>) -> Result<()> {
        let packet = encode(neutral.values(), false, self.time.of(neutral.time()));
        self.udp.send(packet.to_string().as_bytes())
    }
}
