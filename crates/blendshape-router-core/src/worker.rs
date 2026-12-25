//! The thread of one connection. Only it calculates, encodes and sends, and it alone owns the solver,
//! the cache and the protocol with its socket. So an old frame can never go after a new one.
use crate::delivery::timing::{STEP, STOPPED, TEST_PERIOD, TEST_STEP};
use crate::delivery::{Cache, after, between};
use crate::formula::Inputs;
use crate::shared::Shared;
use crate::threads::lock;
use crate::view::View;
use crate::{
    ConnectionId, Delivery, Diagnostics, Error, ErrorCode, OutputId, Packet, Protocol, Timestamp,
};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::Duration;

/// A message inside of a packet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PacketMessage {
    /// The number that the protocol has given to it.
    pub tag: u32,
    /// Its first place in `Packet::values`.
    pub start: usize,
    /// Count of its values.
    pub count: usize,
}

/// What the rest of the library tells the worker. It holds only the newest state and no queue.
#[derive(Debug, Default)]
pub(crate) struct Slot {
    inputs: Inputs,
    /// Time of a frame that the worker has not taken yet.
    time: Option<Timestamp>,
    /// The worker has not taken the inputs yet.
    fresh: bool,
    /// A new calculation for the next frame.
    view: Option<NewView>,
    smoothing: Option<(f64, f64)>,
    test: Option<NewTest>,
    /// The protocol has something to do by itself.
    work: bool,
    /// Tags of disabled messages that the application writes by itself.
    foreign: Vec<u32>,
    /// When the avatar callback is late.
    avatar_deadline: Option<Timestamp>,
    closed: bool,
}

#[derive(Debug)]
enum NewView {
    /// The avatar has changed, its settings are not known yet.
    Wait,
    /// `same`: the receiver keeps its addresses, so what is disabled now must become neutral.
    Use { view: Box<View>, same: bool },
}

#[derive(Debug)]
enum NewTest {
    Start(Box<View>),
    Stop,
}

/// The part of a connection that is shared with its worker.
#[derive(Debug, Default)]
pub(crate) struct Link {
    slot: Mutex<Slot>,
    signal: Condvar,
    frames: AtomicU64,
    skipped_frames: AtomicU64,
    packets: AtomicU64,
    send_errors: AtomicU64,
    solver_failures: AtomicU64,
}

impl Link {
    fn tell(&self, change: impl FnOnce(&mut Slot)) {
        change(&mut lock(&self.slot));
        self.signal.notify_one();
    }

    /// Replaces the last inputs. A frame that was not taken is skipped.
    pub(crate) fn submit(&self, inputs: &Inputs, time: Timestamp) {
        self.replace(inputs, Some(time));
    }
    /// The last inputs without what the application has cleared. It is not a frame, so the time goes on.
    pub(crate) fn clear(&self, inputs: &Inputs) {
        self.replace(inputs, None);
    }
    fn replace(&self, inputs: &Inputs, time: Option<Timestamp>) {
        self.tell(|slot| {
            if slot.fresh {
                self.skipped_frames.fetch_add(1, Relaxed);
            }
            slot.inputs.clone_from(inputs);
            slot.time = time.or(slot.time);
            slot.fresh = true;
        });
    }
    /// The avatar has changed: nothing is sent until `use_view`. The callback must answer until
    /// `deadline`.
    pub(crate) fn wait_for_view(&self, deadline: Option<Timestamp>) {
        self.tell(|slot| {
            slot.view = Some(NewView::Wait);
            slot.test = Some(NewTest::Stop);
            slot.avatar_deadline = deadline;
            slot.foreign.clear();
        });
    }
    pub(crate) fn use_view(&self, view: View, foreign: impl Fn(u32) -> bool) {
        self.tell(|slot| {
            // The worker may not have seen yet that the avatar has changed.
            let same = !matches!(slot.view, Some(NewView::Wait | NewView::Use { same: false, .. }));
            slot.view = Some(NewView::Use { view: Box::new(view), same });
            slot.avatar_deadline = None;
            slot.foreign.retain(|tag| foreign(*tag));
        });
    }
    pub(crate) fn set_smoothing(&self, gain: f64, drift: f64) {
        self.tell(|slot| slot.smoothing = Some((gain, drift)));
    }
    pub(crate) fn start_test(&self, view: View) {
        self.tell(|slot| {
            // What the application has written before must not stop the movement.
            slot.foreign.retain(|tag| !view.is_tested(*tag));
            slot.test = Some(NewTest::Start(Box::new(view)));
        });
    }
    pub(crate) fn stop_test(&self) {
        self.tell(|slot| slot.test = Some(NewTest::Stop));
    }
    /// The application writes these messages from now on, `Protocol::internal_work` follows.
    pub(crate) fn work(&self, foreign: &[u32]) {
        self.tell(|slot| {
            slot.work = true;
            // An application can write the same address many times per second, for hours.
            for tag in foreign {
                if !slot.foreign.contains(tag) {
                    slot.foreign.push(*tag);
                }
            }
        });
    }
    pub(crate) fn close(&self) {
        self.tell(|slot| slot.closed = true);
    }
    pub(crate) fn diagnostics(&self) -> Diagnostics {
        Diagnostics {
            frames: self.frames.load(Relaxed),
            skipped_frames: self.skipped_frames.load(Relaxed),
            packets: self.packets.load(Relaxed),
            send_errors: self.send_errors.load(Relaxed),
            solver_failures: self.solver_failures.load(Relaxed),
        }
    }
}

/// A calculation with the memory of what the receiver has got from it.
struct Active {
    view: View,
    cache: Cache,
}

pub(crate) struct Worker {
    pub(crate) id: ConnectionId,
    pub(crate) shared: Arc<Shared>,
    pub(crate) link: Arc<Link>,
    pub(crate) protocol: Box<dyn Protocol>,
    pub(crate) kind: Delivery,
    pub(crate) refresh: Duration,
}

/// Everything that changes while the worker runs.
struct Run {
    worker: Worker,
    active: Option<Active>,
    test: Option<Active>,
    test_start: Timestamp,
    last_test: Option<Timestamp>,
    inputs: Inputs,
    /// Time of the inputs and the moment when they came.
    frame: Option<(Timestamp, Timestamp)>,
    /// The last step of the smoothing without frames.
    last_step: Timestamp,
    /// `EveryFrame`: the time of the last packet.
    last_packet: Option<Timestamp>,
    foreign: Vec<u32>,
    values: Vec<(OutputId, f32)>,
    messages: Vec<PacketMessage>,
    /// Failures of calculators that are not used any more.
    old_failures: u64,
    broken: bool,
}

/// Whether the view sends this message now.
fn is_sent(view: &View, tag: u32) -> bool {
    view.messages().iter().enumerate().any(|(k, m)| m.tag == tag && !view.is_absent(k))
}

/// `view` comes after `old`: what it does not send becomes neutral.
fn leave(old: &Active, view: &View, cache: &mut Cache) {
    let neutral: Vec<f32> = old.view.neutral().collect();
    let messages = old.view.messages().iter().enumerate();
    let gone = messages.filter(|(k, m)| old.cache.is_in_use(*k) && !is_sent(view, m.tag));
    cache.leave(gone.map(|(_, m)| (*m, neutral[m.start..m.start + m.count].to_vec())));
}

/// The same, also with what `old` had not finished.
fn hand_over(old: Active, view: &View, cache: &mut Cache) {
    leave(&old, view, cache);
    cache.take_leaving(old.cache);
    cache.forget_leaving(|tag| is_sent(view, tag));
}

/// Why a packet is sent.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Reason {
    Frame,
    /// Time has passed: a repeat or a step of the smoothing.
    Repeat,
    /// The application has not given any data yet.
    Idle,
}

impl Worker {
    pub(crate) fn run(self) {
        let mut run = Run::new(self);
        while run.step() {}
    }
}

impl Run {
    fn new(worker: Worker) -> Self {
        let now = Timestamp::now();
        Self {
            worker,
            active: None,
            test: None,
            test_start: now,
            last_test: None,
            inputs: Inputs::default(),
            frame: None,
            last_step: now,
            last_packet: None,
            foreign: Vec::new(),
            values: Vec::new(),
            messages: Vec::new(),
            old_failures: 0,
            broken: false,
        }
    }

    /// Waits for something to do and does it. `false`: the connection is closed.
    fn step(&mut self) -> bool {
        let deadline = self.deadline();
        let link = self.worker.link.clone();
        let mut slot = lock(&link.slot);
        loop {
            let late = slot.avatar_deadline;
            let news = slot.fresh || slot.view.is_some() || slot.test.is_some() || slot.work;
            if slot.closed {
                return false;
            }
            if news || slot.smoothing.is_some() {
                break;
            }
            let next = deadline.into_iter().chain(late).min();
            let left = next.map(|next| between(Timestamp::now(), next));
            slot = match left {
                None => link.signal.wait(slot).unwrap_or_else(PoisonError::into_inner),
                Some(..=0) => break,
                Some(nanos) => {
                    let limit = Duration::from_nanos(nanos as u64);
                    let wait = link.signal.wait_timeout(slot, limit);
                    wait.unwrap_or_else(PoisonError::into_inner).0
                }
            };
        }
        let fresh = std::mem::take(&mut slot.fresh);
        if fresh {
            self.inputs.clone_from(&slot.inputs);
        }
        let time = slot.time.take();
        let (view, test) = (slot.view.take(), slot.test.take());
        let smoothing = slot.smoothing.take();
        let work = std::mem::take(&mut slot.work);
        self.foreign.clone_from(&slot.foreign);
        let now = Timestamp::now();
        let late = slot.avatar_deadline.take_if(|deadline| *deadline <= now).is_some();
        drop(slot);

        if late {
            self.worker.shared.avatar_is_late(self.worker.id);
        }
        if work {
            // What the application writes now must stay.
            let foreign = &self.foreign;
            if let Some(active) = &mut self.active {
                active.cache.forget_leaving(|tag| foreign.contains(&tag));
            }
            if let Err(error) = self.worker.protocol.internal_work() {
                self.failed(&error);
            }
        }
        // Without a new frame, but everything has to be calculated and sent again.
        let mut again = view.is_some();
        if let Some(view) = view {
            self.replace_view(view);
        }
        if let (Some((gain, drift)), Some(active)) = (smoothing, &mut self.active) {
            active.view.calculator().set_smoothing(gain, drift);
        }
        match test {
            Some(NewTest::Start(mut view)) => {
                view.find_absent(&self.inputs);
                let mut cache = self.new_cache(&view);
                if let Some(old) = self.test.take() {
                    hand_over(old, &view, &mut cache);
                } else if let Some(active) = &self.active {
                    leave(active, &view, &mut cache);
                }
                self.test = Some(Active { view: *view, cache });
                (self.test_start, self.last_test) = (now, None);
            }
            Some(NewTest::Stop) => {
                again |= self.test.is_some();
                self.stop_test();
            }
            None => {}
        }
        if let Some(time) = time {
            if self.frame.is_none() {
                // Until now the receiver got something else.
                self.start_again();
            }
            self.frame = Some((time, now));
        }
        self.send_what_is_due(fresh, again, now);
        true
    }

    fn new_cache(&self, view: &View) -> Cache {
        let refresh = i64::try_from(self.worker.refresh.as_nanos()).unwrap_or(i64::MAX);
        Cache::new(self.worker.kind, refresh, view)
    }

    /// Everything is sent again.
    fn start_again(&mut self) {
        if let Some(Active { view, cache }) = self.active.take() {
            let mut new = self.new_cache(&view);
            new.take_leaving(cache);
            self.active = Some(Active { view, cache: new });
        }
    }

    fn replace_view(&mut self, new: NewView) {
        let old = self.active.take();
        if let Some(old) = &old {
            self.old_failures += old.view.failures();
        }
        let NewView::Use { mut view, same } = new else { return };
        view.find_absent(&self.inputs);
        let mut cache = self.new_cache(&view);
        if let Some(old) = old.filter(|_| same) {
            hand_over(old, &view, &mut cache);
            cache.forget_leaving(|tag| self.foreign.contains(&tag));
        }
        self.active = Some(Active { view: *view, cache });
    }

    fn stop_test(&mut self) {
        let Some(test) = self.test.take() else { return };
        if let Some(active) = &mut self.active {
            active.view.find_absent(&self.inputs);
        }
        self.start_again();
        // The tested output can be a disabled one.
        if let Some(Active { view, cache }) = &mut self.active {
            hand_over(test, view, cache);
        }
    }

    /// When something has to be done without news.
    fn deadline(&self) -> Option<Timestamp> {
        if self.test.is_some() {
            return Some(self.last_test.map_or(self.test_start, |last| after(last, TEST_STEP)));
        }
        // Without outputs only news can change something.
        let active = self.active.as_ref().filter(|active| !active.cache.is_empty())?;
        let now = Timestamp::now();
        let Some((_, received)) = self.frame else {
            return Some(active.cache.deadline().unwrap_or(now));
        };
        let smoothing = (!active.view.is_settled()).then(|| after(self.last_step, STEP));
        let next = smoothing.into_iter().chain(active.cache.deadline()).min()?;
        // While frames come, everything goes together with them.
        Some(next.max(after(received, STOPPED)))
    }

    fn send_what_is_due(&mut self, fresh: bool, again: bool, now: Timestamp) {
        if let Some(mut test) = self.test.take() {
            if self.last_test.is_none_or(|last| between(last, now) >= TEST_STEP) {
                self.last_test = Some(now);
                let passed = between(self.test_start, now) % TEST_PERIOD;
                let phase = passed as f64 / TEST_PERIOD as f64;
                test.view.calculate_test(phase, &self.inputs, now);
                test.cache.frame(&test.view, now);
                self.send(&mut test, now, now, Reason::Frame);
            }
            self.test = Some(test);
            return;
        }
        let Some(mut active) = self.active.take() else { return };
        match self.frame {
            None => {
                let first = active.cache.deadline().is_none();
                let due = if first {
                    active.cache.frame(&active.view, now)
                } else {
                    active.cache.tick(now)
                };
                if due {
                    self.send(&mut active, now, now, Reason::Idle);
                }
            }
            Some((time, received)) => {
                // Without frames the time goes on from the last one.
                let silent = between(received, now);
                let moved = after(time, silent);
                let smoothing = !active.view.is_settled() && silent >= STOPPED;
                let mut due = false;
                if fresh {
                    self.worker.link.frames.fetch_add(1, Relaxed);
                }
                if fresh || again || smoothing && between(self.last_step, now) >= STEP {
                    active.view.calculate(&self.inputs, moved);
                    due = active.cache.frame(&active.view, now);
                    // Not without a calculation: messages of the application wake the thread too.
                    self.last_step = now;
                } else if silent >= STOPPED {
                    due = active.cache.tick(now);
                }
                let failures = self.old_failures + active.view.failures();
                self.worker.link.solver_failures.store(failures, Relaxed);
                if due {
                    // A new frame has not waited, so here its time is exactly the given one. After `clear` the time goes on.
                    // `send` can move it.
                    let time = if self.worker.kind == Delivery::EveryFrame { moved } else { time };
                    let reason = if fresh { Reason::Frame } else { Reason::Repeat };
                    self.send(&mut active, time, now, reason);
                }
            }
        }
        self.active = Some(active);
    }

    fn send(&mut self, active: &mut Active, time: Timestamp, now: Timestamp, reason: Reason) {
        let Active { view, cache } = active;
        self.values.clear();
        self.messages.clear();
        let mut add = |message: &crate::view::ViewMessage, numbers: &[f32]| {
            if !self.foreign.contains(&message.tag) {
                let (start, count) = (self.values.len(), message.count);
                self.messages.push(PacketMessage { tag: message.tag, start, count });
                self.values.extend(numbers.iter().map(|v| (message.output, *v)));
            }
        };
        for message in cache.due(view) {
            add(message, &view.values()[message.start..message.start + message.count]);
        }
        for leaving in cache.leaving() {
            add(&leaving.message, &leaving.neutral);
        }
        if self.messages.is_empty() {
            cache.finish(view, now, true);
            return;
        }
        let mut time = time;
        if self.worker.kind == Delivery::EveryFrame {
            // Without frames the time goes on, also before the first one. A frame can be older than that, but
            // the receiver must never see the time go back.
            time = self.last_packet.map_or(time, |last| time.max(last));
            self.last_packet = Some(time);
        }
        let repeated = reason != Reason::Frame;
        let packet = Packet { time, values: &self.values, messages: &self.messages, repeated };
        let result = if reason == Reason::Idle {
            self.worker.protocol.send_idle(&packet)
        } else {
            self.worker.protocol.send(&packet)
        };
        cache.finish(view, now, result.is_ok());
        match result {
            Ok(()) => {
                self.worker.link.packets.fetch_add(1, Relaxed);
                self.broken = false;
            }
            Err(error) => self.failed(&error),
        }
    }

    /// One event for the first of several errors.
    fn failed(&mut self, error: &Error) {
        self.worker.link.send_errors.fetch_add(1, Relaxed);
        if !std::mem::replace(&mut self.broken, true) {
            self.worker.shared.connection_failed(self.worker.id, error);
        }
    }
}

/// Runs the worker. A panic of an own protocol closes only this connection.
pub(crate) fn run(worker: Worker) {
    let (shared, id) = (worker.shared.clone(), worker.id);
    let run = std::panic::AssertUnwindSafe(|| worker.run());
    if std::panic::catch_unwind(run).is_err() {
        shared.connection_failed(id, &Error::new(ErrorCode::Internal, "the protocol has panicked"));
        shared.close(id, "the protocol has panicked");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::formula::{Formula, Formulas, OutputFormula, Variable};
    use crate::view::Layout;
    use crate::{ConnectionConfig, DisableMode, OutputPart, Parameter, Result};

    static FORMULAS: Formulas = Formulas::new(&[OutputFormula {
        number: 1,
        name: "jaw",
        minimum: 0.0,
        maximum: 1.0,
        upper: &[Parameter::JawOpen],
        lower: &[],
        values: &[Formula::Linear {
            constant: 0.0,
            terms: &[(1.0, Variable::Parameter(Parameter::JawOpen))],
        }],
        binary: None,
    }]);

    struct Nothing;
    impl Protocol for Nothing {
        fn send(&mut self, _: &Packet<'_>) -> Result<()> {
            Ok(())
        }
    }

    fn view(layout: &Layout, is_on: bool) -> View {
        let config = ConnectionConfig::new();
        let off = [OutputId::new(1)].into_iter().filter(|_| !is_on);
        let config = config.with_disabled(off, OutputPart::Whole, DisableMode::Remove);
        View::new(&FORMULAS, layout, &config).unwrap()
    }

    /// The application can move a disabled output by itself for hours, many times per second.
    #[test]
    fn own_values_do_not_fill_the_memory() {
        let link = Link::default();
        for _ in 0..1000 {
            link.work(&[3, 5]);
            link.work(&[5, 5, 7]);
        }
        assert_eq!(lock(&link.slot).foreign, [3, 5, 7]);
    }

    /// Without outputs the thread must sleep until there is news, not turn around as fast as it can.
    #[test]
    fn without_outputs_the_thread_sleeps() {
        let (all, none) = (Layout::all(&FORMULAS), Layout::default());
        let absent = Layout { only_with_data: vec![OutputId::new(1)], ..all.clone() };
        for kind in [Delivery::Changes, Delivery::Snapshot, Delivery::EveryFrame] {
            for has_frame in [false, true] {
                // An avatar without a face, everything disabled, and everything disabled later.
                // Then an output without the data that it needs.
                for (layout, was_on, is_on) in [
                    (&none, false, false),
                    (&all, false, false),
                    (&all, true, false),
                    (&absent, false, true),
                ] {
                    if is_on && kind != Delivery::Changes {
                        continue;
                    }
                    let link = Arc::<Link>::default();
                    let mut run = Run::new(Worker {
                        id: ConnectionId::new(1),
                        shared: Arc::default(),
                        link: link.clone(),
                        protocol: Box::new(Nothing),
                        kind,
                        refresh: Duration::from_millis(20),
                    });
                    if was_on {
                        link.use_view(view(layout, true), |_| false);
                        assert!(run.step());
                    }
                    if has_frame {
                        link.submit(&Inputs::default(), Timestamp::now());
                        assert!(run.step());
                    }
                    link.use_view(view(layout, is_on), |_| false);
                    assert!(run.step());
                    // What was on becomes neutral, with some repeats.
                    let mut steps = 0;
                    while run.deadline().is_some() {
                        steps += 1;
                        assert!(steps < 20, "{kind:?}, frame: {has_frame}, was on: {was_on}");
                        assert!(run.step());
                    }
                }
            }
        }
    }
}
