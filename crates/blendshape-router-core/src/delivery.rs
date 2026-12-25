//! Decides what is sent and when, because UDP can lose packets. Nothing here sends or waits, the time comes
//! from the outside.
use crate::view::{View, ViewMessage};
use crate::{Delivery, Timestamp};

/// These numbers were chosen without a measurement in real programs, so they can be changed.
pub(crate) mod timing {
    const MILLISECOND: i64 = 1_000_000;
    /// A snapshot is repeated so many times after the last change.
    pub(crate) const SNAPSHOT_REPEATS: u8 = 3;
    /// A single value is repeated so many times after its last change.
    pub(crate) const VALUE_REPEATS: u8 = 2;
    /// Time between repeats and between steps of the smoothing when no frames come.
    pub(crate) const STEP: i64 = 10 * MILLISECOND;
    /// Without a frame for this time the frames have stopped. Longer than a frame at 30 per second:
    /// while they come, the repeats go together with them.
    pub(crate) const STOPPED: i64 = 40 * MILLISECOND;
    /// How often a part of the unchanged values is refreshed.
    pub(crate) const REFRESH_STEP: i64 = 50 * MILLISECOND;
    /// Time between two moments of a test, and the time of the whole movement.
    pub(crate) const TEST_STEP: i64 = 16 * MILLISECOND;
    pub(crate) const TEST_PERIOD: i64 = 1000 * MILLISECOND;
}
use timing::{REFRESH_STEP, SNAPSHOT_REPEATS, STEP, VALUE_REPEATS};

/// State of one message.
#[derive(Clone, Copy, Debug, Default)]
struct State {
    /// The receiver got a value since the connection was opened or the settings have changed.
    known: bool,
    /// How many times the value still has to be sent.
    left: u8,
    /// It goes with the next packet. Stays after a failed one.
    due: bool,
    /// See `View::is_absent`. Then only what the receiver has already got becomes neutral, with the usual
    /// repeats, and nothing follows.
    absent: bool,
}

impl State {
    /// Nothing is sent, now and later, until there is data.
    fn is_silent(&self) -> bool {
        self.absent && self.left == 0 && !self.due
    }
}

/// A message that is not sent any more. The receiver would keep its last value forever, so it gets the
/// neutral one, with repeats.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Leaving {
    pub(crate) message: ViewMessage,
    pub(crate) neutral: Vec<f32>,
    left: u8,
}

/// Memory of one connection about what the receiver has.
#[derive(Debug)]
pub(crate) struct Cache {
    kind: Delivery,
    refresh: i64,
    /// The last numbers that were sent.
    sent: Vec<f32>,
    states: Vec<State>,
    /// How many times the whole snapshot still has to be sent.
    left: u8,
    leaving: Vec<Leaving>,
    /// `Changes`: the next message to refresh and the part of the round that is due.
    next: usize,
    credit: f64,
    last_refresh: Option<Timestamp>,
    last_packet: Option<Timestamp>,
}

pub(crate) fn after(time: Timestamp, nanos: i64) -> Timestamp {
    Timestamp::from_nanos(time.as_nanos().saturating_add(nanos))
}
pub(crate) fn between(from: Timestamp, to: Timestamp) -> i64 {
    to.as_nanos().saturating_sub(from.as_nanos())
}

impl Cache {
    pub(crate) fn new(kind: Delivery, refresh: i64, view: &View) -> Self {
        let state = |k| State { absent: view.is_absent(k), ..State::default() };
        Self {
            kind,
            refresh: refresh.max(STEP),
            sent: view.values().to_vec(),
            states: (0..view.messages().len()).map(state).collect(),
            left: 0,
            leaving: Vec::new(),
            next: 0,
            credit: 0.0,
            last_refresh: None,
            last_packet: None,
        }
    }

    fn times(&self) -> u8 {
        1 + if self.kind == Delivery::Changes { VALUE_REPEATS } else { SNAPSHOT_REPEATS }
    }

    /// Adds messages that have to become neutral.
    pub(crate) fn leave(&mut self, leaving: impl IntoIterator<Item = (ViewMessage, Vec<f32>)>) {
        let left = self.times();
        let leaving = leaving.into_iter();
        self.leaving.extend(leaving.map(|(message, neutral)| Leaving { message, neutral, left }));
    }
    /// The ones that go with the next packet.
    pub(crate) fn leaving(&self) -> &[Leaving] {
        &self.leaving
    }
    /// Takes over what the old cache had not finished.
    pub(crate) fn take_leaving(&mut self, old: Cache) {
        self.leaving.extend(old.leaving);
    }
    /// The application writes these addresses by itself now, or they are sent again.
    pub(crate) fn forget_leaving(&mut self, forget: impl Fn(u32) -> bool) {
        self.leaving.retain(|l| !forget(l.message.tag));
    }

    /// The receiver has something from the message with this place, or gets it soon.
    pub(crate) fn is_in_use(&self, message: usize) -> bool {
        !self.states[message].is_silent()
    }

    /// There are new values. Returns whether a packet has to be sent.
    pub(crate) fn frame(&mut self, view: &View, now: Timestamp) -> bool {
        let times = self.times();
        let mut changed = false;
        for (k, (message, state)) in view.messages().iter().zip(&mut self.states).enumerate() {
            let was_absent = std::mem::replace(&mut state.absent, view.is_absent(k));
            if state.absent && !state.known {
                (state.left, state.due) = (0, false);
                continue;
            }
            if was_absent && !state.absent {
                state.known = false;
                self.leaving.retain(|l| l.message.tag != message.tag);
            }
            let mut numbers = message.start..message.start + message.count;
            if !state.known || numbers.any(|k| view.is_change(k, self.sent[k])) {
                state.left = times;
                changed = true;
            }
        }
        if changed {
            self.left = times;
        }
        self.repeat();
        self.refresh(now);
        let due = self.states.iter().any(|s| s.due) || !self.leaving.is_empty();
        self.kind == Delivery::EveryFrame || due
    }

    /// Time has passed without new values. Returns whether a packet has to be sent.
    pub(crate) fn tick(&mut self, now: Timestamp) -> bool {
        let step = self.last_packet.is_none_or(|last| between(last, now) >= STEP);
        if step {
            self.repeat();
        }
        self.refresh(now);
        self.states.iter().any(|s| s.due) || step && !self.leaving.is_empty()
    }

    /// There is nothing to send, now and later.
    pub(crate) fn is_empty(&self) -> bool {
        self.states.iter().all(State::is_silent) && self.leaving.is_empty()
    }

    /// When `tick` has something to do. `None`: nothing was sent yet, or there is nothing to send.
    pub(crate) fn deadline(&self) -> Option<Timestamp> {
        let last_packet = self.last_packet.filter(|_| !self.is_empty())?;
        let repeats = self.left > 0 || self.states.iter().any(|s| s.left > 0 || s.due);
        let repeat = (repeats || !self.leaving.is_empty()).then(|| after(last_packet, STEP));
        let refresh = match self.kind {
            _ if self.states.iter().all(|s| s.absent) => None,
            Delivery::Changes => self.last_refresh.map(|last| after(last, REFRESH_STEP)),
            _ => Some(after(last_packet, self.refresh)),
        };
        repeat.into_iter().chain(refresh).min()
    }

    fn repeat(&mut self) {
        let snapshot = self.kind != Delivery::Changes;
        for state in &mut self.states {
            state.due |= if snapshot { self.left > 0 } else { state.left > 0 };
        }
    }

    fn refresh(&mut self, now: Timestamp) {
        if self.kind != Delivery::Changes {
            if self.last_packet.is_none_or(|last| between(last, now) >= self.refresh) {
                self.states.iter_mut().for_each(|s| s.due = true);
            }
            return;
        }
        let last = *self.last_refresh.get_or_insert(now);
        let passed = between(last, now);
        if passed >= REFRESH_STEP {
            // A little faster than asked, so that no value is late.
            const RESERVE: f64 = 0.9;
            let count = self.states.len();
            self.last_refresh = Some(now);
            self.credit += count as f64 * passed as f64 / (self.refresh as f64 * RESERVE);
            while self.credit >= 1.0 && count > 0 {
                self.states[self.next].due |= !self.states[self.next].absent;
                self.next = (self.next + 1) % count;
                // A long pause must not become several rounds at once.
                self.credit = (self.credit - 1.0).min(count as f64);
            }
        }
    }

    /// The messages of the next packet.
    pub(crate) fn due<'a>(&self, view: &'a View) -> impl Iterator<Item = &'a ViewMessage> {
        let every = self.kind != Delivery::Changes;
        view.messages().iter().zip(&self.states).filter(move |(_, s)| every || s.due).map(|m| m.0)
    }

    /// The packet with all `due` and `leaving` messages is sent. After an error they stay due.
    pub(crate) fn finish(&mut self, view: &View, now: Timestamp, sent: bool) {
        self.last_packet = Some(now);
        if !sent {
            return;
        }
        let every = self.kind != Delivery::Changes;
        for (message, state) in view.messages().iter().zip(&mut self.states) {
            if every || state.due {
                let numbers = message.start..message.start + message.count;
                self.sent[numbers.clone()].copy_from_slice(&view.values()[numbers]);
                (state.known, state.due) = (true, false);
                state.left = state.left.saturating_sub(1);
            }
        }
        self.left = self.left.saturating_sub(1);
        self.leaving.iter_mut().for_each(|l| l.left -= 1);
        self.leaving.retain(|l| l.left > 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formula::{Formula, Formulas, Inputs, OutputFormula, Variable};
    use crate::view::Layout;
    use crate::{ConnectionConfig, Parameter, SolverMode};

    macro_rules! output {
        ($number:literal, $($term:expr)?) => {
            OutputFormula {
                number: $number,
                name: "test",
                minimum: 0.0,
                maximum: 1.0,
                upper: &[],
                lower: &[],
                values: &[Formula::Linear {
                    constant: 0.0,
                    terms: &[$((1.0, Variable::Parameter($term)))?],
                }],
                binary: None,
            }
        };
    }
    static FORMULAS: Formulas = Formulas::new(&[
        output!(1, Parameter::JawOpen),
        output!(2, Parameter::TongueOut),
        output!(3,),
    ]);
    const MS: i64 = 1_000_000;

    /// A connection with a simulated clock. Collects `(time in ms, tags)` of all packets.
    struct Receiver {
        view: View,
        cache: Cache,
        now: i64,
        face: [f64; 2],
        packets: Vec<(i64, Vec<u32>)>,
        /// What has arrived, by tag.
        values: [f32; 3],
        fails: bool,
    }

    impl Receiver {
        fn new(kind: Delivery, refresh_ms: i64) -> Self {
            let config = ConnectionConfig::new().with_mode(SolverMode::Graph);
            let view = View::new(&FORMULAS, &Layout::all(&FORMULAS), &config).unwrap();
            let cache = Cache::new(kind, refresh_ms * MS, &view);
            let (packets, values) = (Vec::new(), [-1.0; 3]);
            Self { view, cache, now: 0, face: [0.0; 2], packets, values, fails: false }
        }
        fn now(&self) -> Timestamp {
            Timestamp::from_nanos(self.now * MS)
        }
        fn send(&mut self, due: bool) {
            if !due {
                return;
            }
            let messages: Vec<_> = self.cache.due(&self.view).copied().collect();
            if !self.fails {
                messages
                    .iter()
                    .for_each(|m| self.values[m.tag as usize] = self.view.values()[m.start]);
                self.cache
                    .leaving()
                    .iter()
                    .for_each(|l| self.values[l.message.tag as usize] = l.neutral[0]);
                let tags = messages.iter().chain(self.cache.leaving().iter().map(|l| &l.message));
                self.packets.push((self.now, tags.map(|m| m.tag).collect()));
            }
            self.cache.finish(&self.view, self.now(), !self.fails);
        }
        /// A frame at the current time.
        fn frame(&mut self, jaw: f64, tongue: f64) {
            self.face = [jaw, tongue];
            let mut inputs = Inputs::default();
            inputs.set(Variable::Parameter(Parameter::JawOpen), jaw);
            inputs.set(Variable::Parameter(Parameter::TongueOut), tongue);
            self.view.calculate(&inputs, self.now());
            let due = self.cache.frame(&self.view, self.now());
            self.send(due);
        }
        /// Time without frames. `tick` is called only at the deadlines, like in the worker.
        fn wait(&mut self, ms: i64) {
            let end = self.now + ms;
            while let Some(next) = self.cache.deadline().map(|d| d.as_nanos().div_euclid(MS)) {
                if next > end {
                    break;
                }
                self.now = self.now.max(next);
                let due = self.cache.tick(self.now());
                self.send(due);
            }
            self.now = end;
        }
        fn times(&mut self) -> Vec<i64> {
            std::mem::take(&mut self.packets).iter().map(|p| p.0).collect()
        }
    }

    #[test]
    fn a_snapshot_is_repeated_and_then_refreshed() {
        let mut r = Receiver::new(Delivery::Snapshot, 250);
        r.frame(0.5, 0.0);
        r.wait(600);
        // The change, 3 repeats every 10 ms, then every 250 ms. Always everything.
        assert!(r.packets.iter().all(|p| p.1 == [0, 1, 2]));
        assert_eq!(r.times(), [0, 10, 20, 30, 280, 530]);
        // Frames without a change are skipped after three repeats.
        for _ in 0..8 {
            r.now += 16;
            r.frame(0.5, 0.0);
        }
        assert_eq!(r.times(), []);
        r.frame(0.7, 0.0);
        for _ in 0..8 {
            r.now += 16;
            r.frame(0.7, 0.0);
        }
        assert_eq!(r.times().len(), 4);
    }

    #[test]
    fn a_frame_with_time_is_always_sent() {
        let mut r = Receiver::new(Delivery::EveryFrame, 250);
        for _ in 0..20 {
            r.frame(0.5, 0.0);
            r.now += 16;
        }
        assert_eq!(r.times().len(), 20);
        r.now -= 16;
        r.wait(520);
        assert_eq!(r.times().len(), 2);
    }

    #[test]
    fn only_changes_are_sent_and_repeated() {
        let mut r = Receiver::new(Delivery::Changes, 1000);
        r.frame(0.5, 0.0);
        assert_eq!(r.packets, [(0, vec![0, 1, 2])]);
        r.packets.clear();
        for _ in 0..2 {
            r.frame(0.5, 0.0);
        }
        assert!(r.packets.iter().all(|p| p.1 == [0, 1, 2]) && r.packets.len() == 2);
        r.packets.clear();
        r.frame(0.5, 0.0);
        r.frame(0.7, 0.0);
        r.frame(0.7, 1.0);
        r.frame(0.7, 1.0);
        r.frame(0.7, 1.0);
        r.frame(0.7, 1.0);
        let tags: Vec<_> = r.packets.iter().map(|p| p.1.clone()).collect();
        assert_eq!(tags, [vec![0], vec![0, 1], vec![0, 1], vec![1]]);
    }

    /// Every value goes again within the period, spread over the time.
    #[test]
    fn all_values_are_refreshed_in_turn() {
        let mut r = Receiver::new(Delivery::Changes, 1000);
        r.frame(0.5, 0.25);
        r.wait(100);
        r.packets.clear();
        let start = r.now;
        r.wait(5000);
        for tag in 0..3 {
            let sent = r.packets.iter().filter(|p| p.1.contains(&tag)).map(|p| p.0);
            let times: Vec<_> = [start].into_iter().chain(sent).chain([r.now]).collect();
            assert!(times.windows(2).all(|w| w[1] - w[0] <= 1000), "{tag}: {times:?}");
        }
        assert!(r.packets.iter().all(|p| p.1.len() == 1) && r.packets.len() < 20);
        // It works the same when frames without a change come.
        r.packets.clear();
        for _ in 0..125 {
            r.now += 16;
            r.frame(0.5, 0.25);
        }
        assert!((0..3).all(|tag| r.packets.iter().filter(|p| p.1.contains(&tag)).count() >= 2));
    }

    #[test]
    fn small_changes_wait_but_the_ends_are_exact() {
        for kind in [Delivery::Changes, Delivery::Snapshot] {
            let mut r = Receiver::new(kind, 1000);
            r.frame(0.5, 0.0);
            r.wait(40);
            r.packets.clear();
            r.frame(0.503, 0.0);
            assert_eq!(r.packets, []);
            r.frame(0.504, 0.0);
            assert_eq!(r.packets.len(), 1);
            r.frame(0.002, 0.0);
            // Smaller than 1/256, but the mouth must close.
            r.frame(0.0, 0.0);
            assert_eq!(r.values[0], 0.0);
            r.frame(0.998, 0.0);
            r.frame(1.0, 0.0);
            assert_eq!(r.values[0], 1.0);
            // The refresh sends the exact value and not the old one.
            r.frame(0.5, 0.0);
            r.wait(100);
            r.frame(0.503, 0.0);
            assert_eq!(r.values[0], 0.5);
            r.wait(1000);
            assert_eq!(r.values[0], 0.503);
        }
    }

    #[test]
    fn a_failed_packet_does_not_count() {
        for kind in [Delivery::Changes, Delivery::Snapshot, Delivery::EveryFrame] {
            let mut r = Receiver::new(kind, 250);
            r.fails = true;
            r.frame(0.5, 0.0);
            r.wait(50);
            r.fails = false;
            r.wait(100);
            assert_eq!(r.values, [0.5, 0.0, 0.0]);
            assert!(r.packets.len() >= if kind == Delivery::Changes { 3 } else { 4 });
        }
    }

    /// Lost packets: all values are right after 300 ms, single values after 1.1 s.
    #[test]
    fn lost_packets_are_repaired() {
        for (kind, refresh, limit) in
            [(Delivery::Snapshot, 250, 300), (Delivery::Changes, 1000, 1100)]
        {
            for lost in 1..4_usize {
                let mut r = Receiver::new(kind, refresh);
                r.frame(0.1, 0.9);
                r.wait(100);
                let before = r.values;
                r.packets.clear();
                r.frame(0.6, 0.3);
                // The first packets of the movement are lost.
                for _ in 0..lost {
                    r.wait(10);
                }
                r.values = before;
                r.wait(limit - 10 * lost as i64);
                assert_eq!(r.values, [0.6, 0.3, 0.0], "{kind:?} {lost}");
            }
        }
    }

    #[test]
    fn a_disabled_message_becomes_neutral() {
        let mut r = Receiver::new(Delivery::Changes, 1000);
        r.frame(0.5, 0.5);
        r.wait(100);
        let message = r.view.messages()[1];
        r.cache.leave([(message, vec![0.0])]);
        assert_eq!(r.cache.leaving().len(), 1);
        r.packets.clear();
        r.wait(100);
        let sent = r.packets.iter().filter(|p| p.1.contains(&1)).count();
        assert!((3..=4).contains(&sent), "{:?}", r.packets);
        assert_eq!(r.cache.leaving(), []);
        // The application takes the address: no more repeats.
        r.cache.leave([(message, vec![0.0])]);
        r.cache.forget_leaving(|tag| tag == 1);
        assert_eq!(r.cache.leaving(), []);
    }
}
