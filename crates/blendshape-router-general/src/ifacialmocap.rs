//! iFacialMocap and Facemotion3D: one line of text, <https://www.ifacialmocap.com/for-developer/>.
use crate::IfacialmocapOutput::{self, *};
use crate::send::{Udp, Values, angles, outputs};
use blendshape_router_core::{Packet, Protocol, Result};
use std::fmt::Write;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

/// Where a receiver waits for the data.
pub(crate) const RECEIVER_PORT: u16 = 49983;

pub(crate) struct Sender {
    udp: Udp,
    /// The variant of Facemotion3D: `&` before a number. A receiver can ask for the other one later.
    facemotion3d: Arc<AtomicBool>,
    text: String,
}

impl Sender {
    pub(crate) fn new(udp: Udp, facemotion3d: Arc<AtomicBool>) -> Self {
        Self { udp, facemotion3d, text: String::new() }
    }
}

pub(crate) fn encode(values: &Values, facemotion3d: bool, text: &mut String) -> std::fmt::Result {
    let sign = if facemotion3d { '&' } else { '-' };
    // Angles and position.
    let mut head: Option<[f32; 6]> = None;
    let (mut right, mut left) = ([0.0; 3], [0.0; 3]);
    text.clear();
    for (number, name, values) in outputs(IfacialmocapOutput::formulas(), values) {
        const ROTATION: i32 = HeadRotation as i32;
        const X: i32 = HeadPositionX as i32;
        const Z: i32 = HeadPositionZ as i32;
        const RIGHT: i32 = RightEyeRotation as i32;
        const LEFT: i32 = LeftEyeRotation as i32;
        match number {
            ROTATION => head.get_or_insert_default()[..3].copy_from_slice(&angles(values)),
            X..=Z => head.get_or_insert_default()[3 + (number - X) as usize] = values[0].1,
            RIGHT => right = angles(values),
            LEFT => left = angles(values),
            _ => write!(text, "{name}{sign}{}|", (values[0].1 * 100.0).round() as i32)?,
        }
    }
    let head = head.as_ref().map(|head| ("=head", &head[..]));
    for (name, numbers) in head.into_iter().chain([("rightEye", &right[..]), ("leftEye", &left)]) {
        for (k, number) in numbers.iter().enumerate() {
            // `+ 0.0` turns -0 into 0.
            let number = number + 0.0;
            if k == 0 { write!(text, "{name}#{number}")? } else { write!(text, ",{number}")? }
        }
        text.push('|');
    }
    Ok(())
}

impl Protocol for Sender {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        // Writing into a text cannot fail.
        let _ = encode(packet.values(), self.facemotion3d.load(Relaxed), &mut self.text);
        self.udp.send(self.text.as_bytes())
    }
}
