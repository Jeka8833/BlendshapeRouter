//! What all protocols need: a socket, the values of an output together, short numbers and milliseconds.
use blendshape_router_core::{Error, ErrorCode, Formulas, OutputId, Result, Timestamp};
use std::net::{SocketAddr, UdpSocket};
use std::sync::LazyLock;
use std::time::{SystemTime, UNIX_EPOCH};

/// Numbers with their output, as in `Packet::values`.
pub(crate) type Values = [(OutputId, f32)];

pub(crate) fn network_error(error: impl std::fmt::Display) -> Error {
    Error::new(ErrorCode::Network, error.to_string())
}

/// Sends packets to one address.
pub(crate) struct Udp {
    socket: UdpSocket,
    address: SocketAddr,
}

impl Udp {
    pub(crate) fn new(address: SocketAddr) -> Result<Self> {
        let any: SocketAddr =
            if address.is_ipv4() { ([0, 0, 0, 0], 0).into() } else { ([0_u16; 8], 0).into() };
        // Not connected: otherwise an answer "nobody listens" would be an error of the next packet.
        let socket = UdpSocket::bind(any).map_err(network_error)?;
        socket.set_broadcast(true).map_err(network_error)?;
        Ok(Self { socket, address })
    }
    pub(crate) fn send(&self, packet: &[u8]) -> Result<()> {
        self.socket.send_to(packet, self.address).map(|_| ()).map_err(network_error)
    }
}

/// Number, name and values of every output of a packet. A rotation has three values.
pub(crate) fn outputs<'a>(
    formulas: &'static Formulas,
    values: &'a Values,
) -> impl Iterator<Item = (i32, &'static str, &'a Values)> {
    let together = values.chunk_by(|a, b| a.0 == b.0);
    together.filter_map(|v| formulas.find(v[0].0).map(|o| (o.number, o.name, v)))
}

/// The three angles of a rotation.
pub(crate) fn angles(values: &Values) -> [f32; 3] {
    std::array::from_fn(|k| values.get(k).map_or(0.0, |v| v.1))
}

/// 4 digits after the point are enough and make a JSON packet a third smaller.
pub(crate) fn short(value: f32) -> f64 {
    // `+ 0.0` turns -0 into 0.
    (f64::from(value) * 1e4).round() / 1e4 + 0.0
}

/// Nanoseconds of UTC now.
fn utc_now() -> i64 {
    let nanos = |d: std::time::Duration| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX);
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(after) => nanos(after),
        Err(before) => -nanos(before.duration()),
    }
}

/// The monotonic clock and UTC at the same moment, in nanoseconds. The system can stop the thread between them for
/// many milliseconds, so the shortest of five readings counts.
pub(crate) fn both_clocks() -> (i64, i64) {
    at_the_same_moment(utc_now)
}
fn at_the_same_moment(mut other: impl FnMut() -> i64) -> (i64, i64) {
    let mut read = || {
        let before = Timestamp::now().as_nanos();
        let other = other();
        (Timestamp::now().as_nanos() - before, before, other)
    };
    let mut best = read();
    for _ in 1..5 {
        best = best.min(read());
    }
    (best.1, best.2)
}

/// Milliseconds that never go back, also when the clock of the computer is changed: UTC at the first
/// use plus the monotonic clock. MeowFace and FoxyFace throw away a packet that is older than the last one.
#[derive(Default)]
pub(crate) struct Milliseconds {
    last: i64,
}

impl Milliseconds {
    pub(crate) fn of(&mut self, time: Timestamp) -> i64 {
        static START: LazyLock<i64> = LazyLock::new(|| {
            let (now, utc) = both_clocks();
            utc - now
        });
        let now = START.saturating_add(time.as_nanos()) / 1_000_000;
        // After a repeat or a test a frame can be a little older.
        self.last = self.last.max(now);
        self.last
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Live Link would take the pause for a change of the clock of the computer.
    #[test]
    fn a_pause_between_two_clocks_does_not_count() {
        let mut tries = 0;
        let (time, other) = at_the_same_moment(|| {
            tries += 1;
            if tries < 4 {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            Timestamp::now().as_nanos()
        });
        assert!(other - time < 10_000_000, "{}", other - time);
    }
}
