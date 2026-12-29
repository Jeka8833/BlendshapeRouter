//! The monotonic clock of the operating system.
//!
//! `std::time::Instant` is the same clock, but it hides the number. The number is needed: cameras
//! and other languages give the time of this clock as a number.
use std::time::Instant;

/// A moment of the monotonic clock in nanoseconds. Changing the time of the computer does not
/// affect it. The zero point is not defined, usually it is the start of the computer.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Timestamp(i64);

impl Timestamp {
    /// From nanoseconds of the monotonic clock.
    pub const fn from_nanos(nanos: i64) -> Self {
        Self(nanos)
    }
    /// Nanoseconds of the monotonic clock.
    pub const fn as_nanos(self) -> i64 {
        self.0
    }
    /// The current moment.
    pub fn now() -> Self {
        Self(now())
    }
}

impl From<Instant> for Timestamp {
    fn from(instant: Instant) -> Self {
        let (Self(now), reference) = at_the_same_moment(Instant::now);
        let nanos = |d: std::time::Duration| i64::try_from(d.as_nanos()).unwrap_or(i64::MAX);
        Self(match instant.checked_duration_since(reference) {
            Some(after) => now.saturating_add(nanos(after)),
            None => now.saturating_sub(nanos(reference.duration_since(instant))),
        })
    }
}

/// This clock and another one at the same moment. The system can stop the thread between them for many
/// milliseconds, so the shortest of five readings counts.
fn at_the_same_moment<T>(mut other: impl FnMut() -> T) -> (Timestamp, T) {
    let mut read = || {
        let before = now();
        let other = other();
        (now() - before, Timestamp(before), other)
    };
    let mut best = read();
    for _ in 1..5 {
        let next = read();
        if next.0 < best.0 {
            best = next;
        }
    }
    (best.1, best.2)
}

/// `count / frequency` seconds as nanoseconds, without overflow in between.
#[cfg_attr(not(windows), allow(dead_code))]
fn ticks_to_nanos(count: i64, frequency: i64) -> i64 {
    const SECOND: i64 = 1_000_000_000;
    count / frequency * SECOND + count % frequency * SECOND / frequency
}

#[cfg(windows)]
fn now() -> i64 {
    use std::sync::OnceLock;
    use windows_sys::Win32::System::Performance::{
        QueryPerformanceCounter, QueryPerformanceFrequency,
    };
    static FREQUENCY: OnceLock<i64> = OnceLock::new();
    let frequency = *FREQUENCY.get_or_init(|| {
        let mut frequency = 0;
        // SAFETY: the pointer is valid. The call cannot fail since Windows XP.
        unsafe { QueryPerformanceFrequency(&mut frequency) };
        frequency.max(1)
    });
    let mut count = 0;
    // SAFETY: the pointer is valid. The call cannot fail since Windows XP.
    unsafe { QueryPerformanceCounter(&mut count) };
    ticks_to_nanos(count, frequency)
}

#[cfg(unix)]
fn now() -> i64 {
    // The same clocks as in `std`, Java, .NET and Python.
    #[cfg(target_vendor = "apple")]
    const CLOCK: libc::clockid_t = libc::CLOCK_UPTIME_RAW;
    #[cfg(not(target_vendor = "apple"))]
    const CLOCK: libc::clockid_t = libc::CLOCK_MONOTONIC;
    let mut time = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: the pointer is valid and the clock always exists on these systems.
    unsafe { libc::clock_gettime(CLOCK, &mut time) };
    #[allow(clippy::unnecessary_cast, reason = "the types are smaller on 32-bit systems")]
    let nanos = time.tv_sec as i64 * 1_000_000_000 + time.tv_nsec as i64;
    nanos
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn it_does_not_go_back_and_measures_real_time() {
        let (start, instant) = at_the_same_moment(Instant::now);
        let mut last = start;
        while instant.elapsed() < Duration::from_millis(50) {
            let now = Timestamp::now();
            assert!(now >= last);
            last = now;
        }
        let (end, real) = at_the_same_moment(|| instant.elapsed());
        let error = (end.as_nanos() - start.as_nanos()) - real.as_nanos() as i64;
        assert!(error.abs() < 1_000_000, "{error}");
    }

    #[test]
    fn a_pause_between_two_clocks_does_not_count() {
        let mut tries = 0;
        let (time, other) = at_the_same_moment(|| {
            tries += 1;
            if tries < 4 {
                std::thread::sleep(Duration::from_millis(20));
            }
            Timestamp::now()
        });
        let difference = other.as_nanos() - time.as_nanos();
        assert!(difference < 10_000_000, "{difference}");
    }

    #[test]
    fn an_instant_converts_to_the_same_moment() {
        let (now, instant) = at_the_same_moment(Instant::now);
        let difference = (now.as_nanos() - Timestamp::from(instant).as_nanos()).abs();
        assert!(difference < 1_000_000, "{difference}");
        let earlier = Timestamp::from(instant.checked_sub(Duration::from_millis(100)).unwrap());
        assert!((now.as_nanos() - earlier.as_nanos() - 100_000_000).abs() < 1_000_000);
    }

    #[test]
    fn ticks_do_not_overflow() {
        assert_eq!(ticks_to_nanos(10_000_000, 10_000_000), 1_000_000_000);
        // 50 years of a 3 GHz counter
        assert_eq!(
            ticks_to_nanos(4_733_640_000_000_000_001, 3_000_000_000),
            1_577_880_000_000_000_000
        );
    }
}
