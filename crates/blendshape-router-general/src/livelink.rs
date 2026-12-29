//! Live Link Face of Unreal Engine: 61 numbers with a timecode of UTC. If the clock of the computer is
//! changed, the timecode follows it: forward, or back by more than 1 s, at once. Back by 1 s or less it runs at
//! half speed until the clock has caught up, so it does not go back.
use crate::LivelinkOutput;
use crate::send::{Udp, Values, both_clocks};
use blendshape_router_core::{Error, ErrorCode, Packet, Protocol, Result};
use std::collections::hash_map::RandomState;
use std::hash::BuildHasher;

/// Numbers in a packet, in the order of the outputs.
const COUNT: usize = 61;
const FIRST: i32 = LivelinkOutput::EyeBlinkLeft as i32;
const VERSION: u8 = 6;
/// Unreal Engine 5.8 reads at most 1286 bytes and throws longer packets away without a word. This is the rest
/// for the version, the device and the subject.
const MAXIMUM_START: usize = 1286 - 4 * 4 - 1 - 4 * COUNT;
const SECOND: i64 = 1_000_000_000;
const DAY: i64 = 86_400 * SECOND;

/// Turns the monotonic time of a frame into UTC. The clock of the computer can be changed at any moment.
#[derive(Debug, Default)]
struct UtcClock {
    /// UTC minus the monotonic clock, and when it was compared last.
    offset: Option<(i64, i64)>,
    /// The last frame with its result: two sources can give the same moment.
    last: Option<(i64, i64)>,
}

impl UtcClock {
    /// `now` and `utc` are the same moment.
    fn convert(&mut self, frame: i64, now: i64, utc: i64) -> i64 {
        const SMALL: i64 = 1_000_000;
        if let Some((_, result)) = self.last.filter(|last| last.0 == frame) {
            return result;
        }
        let real = utc.saturating_sub(now);
        let offset = match self.offset {
            // A small difference is only the noise of two clocks.
            Some((old, _)) if (real - old).abs() < SMALL => old,
            // Back by a second or less: the timecode runs at half speed until the clock catches up.
            Some((old, then)) if (0..=SECOND).contains(&(old - real)) => {
                old - (old - real).min((now - then).max(0) / 2)
            }
            _ => real,
        };
        self.offset = Some((offset, now));
        let result = frame.saturating_add(offset);
        self.last = Some((frame, result));
        result
    }
}

/// Number of the frame since midnight UTC and the part of the next one. Only whole numbers until the end.
fn timecode(utc: i64, rate: (u32, u32)) -> (u32, f32) {
    let scale = SECOND as u128 * u128::from(rate.1);
    let scaled = utc.rem_euclid(DAY) as u128 * u128::from(rate.0);
    let part = ((scaled % scale) as f64 / scale as f64) as f32;
    // `new` checks that the largest number fits.
    ((scaled / scale) as u32, part.min(1.0_f32.next_down()))
}

pub(crate) struct Sender {
    udp: Udp,
    /// Version, device and subject: the same in every packet.
    start: Vec<u8>,
    rate: (u32, u32),
    clock: UtcClock,
}

impl Sender {
    pub(crate) fn new(
        udp: Udp,
        subject: &str,
        device: Option<&str>,
        rate: (u32, u32),
    ) -> Result<Self> {
        let wrong = |text| Err(Error::new(ErrorCode::InvalidArgument, text));
        if rate.0 == 0 || rate.1 == 0 {
            return wrong("the frame rate must be above 0");
        }
        if u64::from(rate.0) * 86_400 / u64::from(rate.1) > i32::MAX as u64 {
            return wrong("the frame rate is too high for a timecode");
        }
        if subject.is_empty() {
            return wrong("the subject must have a name");
        }
        let device = device.map_or_else(random_id, Into::into);
        let mut start = vec![VERSION];
        for text in [device.as_str(), subject] {
            start.extend((text.len() as u32).to_be_bytes());
            start.extend(text.as_bytes());
        }
        if start.len() > MAXIMUM_START {
            return wrong("the subject and the device ID can have 1016 bytes together");
        }
        Ok(Self { udp, start, rate, clock: UtcClock::default() })
    }

    pub(crate) fn encode(&self, values: &Values, utc: i64) -> Vec<u8> {
        let mut numbers = [0.0; COUNT];
        for (output, value) in values {
            if let Some(number) = numbers.get_mut((output.number() - FIRST) as usize) {
                *number = *value;
            }
        }
        let (frame, part) = timecode(utc, self.rate);
        let mut packet = self.start.clone();
        packet.extend(frame.to_be_bytes());
        packet.extend(part.to_be_bytes());
        packet.extend(self.rate.0.to_be_bytes());
        packet.extend(self.rate.1.to_be_bytes());
        packet.push(COUNT as u8);
        packet.extend(numbers.iter().flat_map(|n| n.to_be_bytes()));
        packet
    }
}

/// A new ID in the form of a UUID. The keys of a hash map are the random numbers of `std`.
fn random_id() -> String {
    let bits: [u64; 2] = std::array::from_fn(|k| RandomState::new().hash_one(k));
    let [a, b] = bits;
    // The digits of version 4.
    let (version, variant) = (a & 0xfff | 0x4000, b >> 48 & 0x3fff | 0x8000);
    format!(
        "{:08x}-{:04x}-{version:04x}-{variant:04x}-{:012x}",
        a >> 32,
        a >> 16 & 0xffff,
        b & 0xffff_ffff_ffff
    )
}

impl Protocol for Sender {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        // A pause between the two clocks would look like a change of the clock of the computer.
        let (now, utc) = both_clocks();
        let utc = self.clock.convert(packet.time().as_nanos(), now, utc);
        self.udp.send(&self.encode(packet.values(), utc))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 60 frames per second, captured 20 ms before they
    /// are given, the clock of the computer jumps after 2 s.
    fn simulate(jump: impl Fn(i64) -> i64) -> (usize, i64) {
        const START: i64 = 1_800_000_000 * SECOND;
        let (mut clock, mut last) = (UtcClock::default(), None);
        let (mut back, mut wrong) = (0, 0);
        for k in 1..360 {
            let now = k * SECOND / 60;
            let frame = now - 20_000_000;
            let real = |now: i64| START + now + jump(now);
            let time = clock.convert(frame, now, real(now));
            // Another source with the same moment.
            assert_eq!(clock.convert(frame, now + 3000, real(now + 3000)), time);
            back += usize::from(last.is_some_and(|last| time < last));
            if (time - (frame + real(now) - now)).abs() >= 1_000_000 {
                wrong = now - 2 * SECOND;
            }
            last = Some(time);
        }
        (back, wrong / 1_000_000)
    }

    #[test]
    fn the_clock_of_the_computer_can_change() {
        let step = |nanos: i64| move |now: i64| if now >= 2 * SECOND { nanos } else { 0 };
        assert_eq!(simulate(|_| 0), (0, 0));
        // 50 ppm: another speed of the clock.
        assert_eq!(simulate(|now| now / 20_000), (0, 0));
        // Forward: at once.
        assert_eq!(simulate(step(3 * SECOND / 10)), (0, 0));
        assert_eq!(simulate(step(3600 * SECOND)), (0, 0));
        // Back by not more than a second: never back, half speed.
        let (back, wrong) = simulate(step(-SECOND / 50));
        assert!(back == 0 && wrong < 50, "{wrong} ms");
        let (back, wrong) = simulate(step(-9 * SECOND / 10));
        assert!(back == 0 && (1700..1900).contains(&wrong), "{wrong} ms");
        // Far back: at once, one step back.
        assert_eq!(simulate(step(-5 * SECOND)), (1, 0));
        assert_eq!(simulate(step(-3600 * SECOND)), (1, 0));
    }

    #[test]
    fn the_timecode_gives_the_time_back() {
        let midnight = 20_000 * DAY;
        for rate in [(60, 1), (120, 1), (30_000, 1001), (24, 1), (u32::MAX, u32::MAX)] {
            for time in [0, 1, 999_999_999, 12 * 3600 * SECOND + 123_456_789, DAY - 1] {
                let (frame, part) = timecode(midnight + time, rate);
                let frames = f64::from(frame) + f64::from(part);
                let nanos = |frames: f64| frames * 1e9 * f64::from(rate.1) / f64::from(rate.0);
                // The whole frames exactly, the part in `f32`: 1.5 ns at 30 frames per second.
                let error = nanos(1.0) * 3e-8 + 0.5;
                let rest = time as f64 - nanos(f64::from(frame));
                assert!(
                    (nanos(f64::from(part)) - rest).abs() <= error || part == 1.0_f32.next_down()
                );
                assert!((0.0..1.0).contains(&part) && frames < 86_400.0 * 120.0 + 1.0);
            }
            // The next day starts from 0, also before 1970.
            assert_eq!(timecode(midnight + DAY, rate), (0, 0.0));
            assert_eq!(timecode(-DAY, rate), (0, 0.0));
        }
        // It would be rounded to a whole frame.
        assert_eq!(timecode(16_666_666, (60, 1)), (0, 1.0_f32.next_down()));
    }

    #[test]
    fn settings_are_checked() {
        let new = |subject: &str, device, rate| {
            let udp = Udp::new(([127, 0, 0, 1], 9).into()).unwrap();
            Sender::new(udp, subject, device, rate).map(|s| s.start)
        };
        for rate in [(0, 1), (60, 0), (u32::MAX, 1)] {
            assert_eq!(new("a", None, rate).unwrap_err().code(), ErrorCode::InvalidArgument);
        }
        assert!(new("", None, (60, 1)).is_err());
        let device = "b".repeat(36);
        assert!(new(&"a".repeat(980), Some(device.as_str()), (60, 1)).is_ok());
        assert!(new(&"a".repeat(981), Some(device.as_str()), (60, 1)).is_err());
        let (one, two) = (new("a", None, (60, 1)).unwrap(), new("a", None, (60, 1)).unwrap());
        assert_ne!(one, two, "every connection has its own device");
        let id = String::from_utf8(one[5..41].to_vec()).unwrap();
        let places: Vec<_> = id.match_indices('-').map(|m| m.0).collect();
        assert!(places == [8, 13, 18, 23] && id.as_bytes()[14] == b'4', "{id}");
    }
}
