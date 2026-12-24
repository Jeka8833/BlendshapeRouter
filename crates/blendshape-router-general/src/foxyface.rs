//! FoxyFace: JSON with everything in every packet.
use crate::FoxyfaceOutput;
use crate::send::{Milliseconds, Udp, Values, outputs, short};
use blendshape_router_core::{Packet, Protocol, Result};
use serde_json::{Map, Value, json};

pub(crate) struct Sender {
    udp: Udp,
    time: Milliseconds,
    read_timeout_ms: u16,
}

impl Sender {
    pub(crate) fn new(udp: Udp, read_timeout_ms: u16) -> Self {
        Self { udp, time: Milliseconds::default(), read_timeout_ms }
    }
}

pub(crate) fn encode(values: &Values, time: i64, read_timeout_ms: u16) -> Value {
    let values = outputs(FoxyfaceOutput::formulas(), values);
    let values: Map<_, _> = values.map(|(_, n, v)| (n.into(), short(v[0].1).into())).collect();
    json!({ "Timestamp": time, "Config": { "UdpReadTimeoutMs": read_timeout_ms }, "Values": values })
}

/// Keeps the connection. The receiver throws away a face that it has already read, so this is only for
/// the time before the first data.
pub(crate) fn ping(read_timeout_ms: u16) -> Value {
    json!({ "PingPacket": true, "Config": { "UdpReadTimeoutMs": read_timeout_ms } })
}

impl Protocol for Sender {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        let time = self.time.of(packet.time());
        let packet = encode(packet.values(), time, self.read_timeout_ms);
        self.udp.send(packet.to_string().as_bytes())
    }
    fn send_idle(&mut self, _neutral: &Packet<'_>) -> Result<()> {
        self.udp.send(ping(self.read_timeout_ms).to_string().as_bytes())
    }
}
