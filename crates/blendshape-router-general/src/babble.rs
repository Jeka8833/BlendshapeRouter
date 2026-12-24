//! Project Babble: OSC messages with one number.
use crate::BabbleOutput;
use crate::send::{Udp, Values, outputs};
use blendshape_router_core::{OutputId, Packet, Protocol, Result};

/// The first output of version 2.
const FIRST_V2: i32 = BabbleOutput::V2CheekPuffLeft as i32;

pub(crate) fn is_v1(output: OutputId) -> bool {
    output.number() < FIRST_V2
}

pub(crate) struct Sender(pub(crate) Udp);

/// One packet for every message. Project Babble does the same, and its module for VRCFaceTracking reads
/// only the first message of a bundle.
pub(crate) fn packets(values: &Values) -> impl Iterator<Item = Vec<u8>> {
    outputs(BabbleOutput::formulas(), values).map(|(_, address, values)| {
        let mut packet = address.as_bytes().to_vec();
        // At least one zero, then up to a multiple of 4.
        packet.resize((packet.len() + 4) & !3, 0);
        packet.extend(b",f\0\0");
        packet.extend(values[0].1.to_be_bytes());
        packet
    })
}

impl Protocol for Sender {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        packets(packet.values()).try_for_each(|p| self.0.send(&p))
    }
}
