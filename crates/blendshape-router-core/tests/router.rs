//! Connections with their threads: the order of frames, callbacks, shutdown.
use blendshape_router_core::internal::{
    Axis, EulerOrder, Formula, Handle, Layout, Message, OutputFormula, Show, Variable,
};
use blendshape_router_core::*;
use rand::rngs::StdRng;
use rand::{RngExt, SeedableRng};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::SeqCst};
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::thread::sleep;
use std::time::{Duration, Instant};

const ORDER: EulerOrder = EulerOrder { axes: [Axis::X, Axis::Y, Axis::Z], intrinsic: false };
const fn shape(parameter: Parameter, factor: f64) -> (f64, Variable) {
    (factor, Variable::Parameter(parameter))
}
macro_rules! output {
    ($number:literal, $minimum:literal, $upper:expr, $lower:expr, [$($terms:expr),*]) => {
        OutputFormula {
            number: $number,
            name: stringify!($number),
            minimum: $minimum,
            maximum: 1.0,
            upper: $upper,
            lower: $lower,
            values: &[$(Formula::Linear { constant: 0.0, terms: $terms }),*],
            binary: None,
        }
    };
}
use Parameter::{HeadRotation, JawLeft, JawOpen, JawRight, TongueOut};
static FORMULAS: Formulas = Formulas::new(&[
    output!(1, 0.0, &[JawOpen], &[], [&[shape(JawOpen, 1.0)]]),
    output!(2, 0.0, &[TongueOut], &[], [&[shape(TongueOut, 1.0)]]),
    output!(3, -1.0, &[JawRight], &[JawLeft], [&[shape(JawRight, 1.0), shape(JawLeft, -1.0)]]),
    output!(
        4,
        -1.0,
        &[HeadRotation],
        &[HeadRotation],
        [
            &[(0.1, Variable::Angle(HeadRotation, ORDER, Axis::X))],
            &[(0.1, Variable::Angle(HeadRotation, ORDER, Axis::Y))]
        ]
    ),
]);
const JAW: OutputId = OutputId::new(1);
const TONGUE: OutputId = OutputId::new(2);
const SIDE: OutputId = OutputId::new(3);
const HEAD: OutputId = OutputId::new(4);

#[derive(Clone, Debug)]
struct Sent {
    time: Timestamp,
    values: Vec<(OutputId, f32)>,
    repeated: bool,
    idle: bool,
    at: Instant,
}
impl Sent {
    fn value(&self, output: OutputId) -> Option<f32> {
        self.values.iter().find(|v| v.0 == output).map(|v| v.1)
    }
}

/// A protocol that remembers what it had to send.
#[derive(Clone, Default)]
struct Recorder {
    sent: Arc<Mutex<Vec<Sent>>>,
    /// Longest random pause of a packet, in milliseconds.
    pause: Arc<AtomicU32>,
    fails: Arc<AtomicBool>,
    dropped: Arc<AtomicBool>,
}
struct Sender(Recorder, StdRng);

impl Sender {
    fn take(&mut self, packet: &Packet<'_>, idle: bool) -> Result<()> {
        let pause = self.0.pause.load(SeqCst);
        if pause > 0 {
            sleep(Duration::from_millis(self.1.random_range(0..=pause).into()));
        }
        if self.0.fails.load(SeqCst) {
            return Err(Error::new(ErrorCode::Network, "no cable"));
        }
        let (time, values, repeated) =
            (packet.time(), packet.values().to_vec(), packet.is_repeated());
        self.0.sent.lock().unwrap().push(Sent { time, values, repeated, idle, at: Instant::now() });
        Ok(())
    }
}
impl Protocol for Sender {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        self.take(packet, false)
    }
    fn send_idle(&mut self, neutral: &Packet<'_>) -> Result<()> {
        self.take(neutral, true)
    }
}
impl Drop for Sender {
    fn drop(&mut self) {
        self.0.dropped.store(true, SeqCst);
    }
}

impl Recorder {
    fn protocol(&self) -> Box<dyn Protocol> {
        Box::new(Sender(self.clone(), StdRng::seed_from_u64(1)))
    }
    fn open(&self, router: &Router, kind: Delivery, mode: SolverMode) -> ConnectionId {
        router.add_connection(setup(kind, mode), self.protocol()).unwrap()
    }
    fn all(&self) -> Vec<Sent> {
        self.sent.lock().unwrap().clone()
    }
    fn take(&self) -> Vec<Sent> {
        std::mem::take(&mut *self.sent.lock().unwrap())
    }
    /// The last value of an output that was sent.
    fn last(&self, output: OutputId) -> Option<f32> {
        self.all().iter().rev().find_map(|s| s.value(output))
    }
}
fn setup(kind: Delivery, mode: SolverMode) -> Setup {
    Setup::new(ProtocolId::new(1000), ([127, 0, 0, 1], 9).into(), kind)
        .with_formulas(&FORMULAS)
        .with_config(ConnectionConfig::new().with_mode(mode))
}
fn wait_for(what: &str, condition: impl Fn() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < Duration::from_secs(5), "waited too long: {what}");
        sleep(Duration::from_millis(1));
    }
}
fn millis(count: u64) {
    sleep(Duration::from_millis(count));
}
/// A busy computer can stop a thread for a while. What works only in time gets some tries: a real mistake
/// fails every time.
fn in_time(what: &str, test: impl Fn() -> bool) {
    assert!((0..10).any(|_| test()), "never in time: {what}");
}
/// A number that belongs to a time.
fn number(time: Timestamp) -> f32 {
    (time.as_nanos() / 1000 % 997) as f32 / 997.0
}

/// Every frame has a number made of its time. They must stay together and in order, with slow
/// connections, several threads, new settings, tests and repeats at the same time.
#[test]
fn frames_stay_in_order_and_whole() {
    let router = Arc::new(Router::new());
    let source = router.add_source(&[JawOpen, TongueOut]).unwrap();
    let recorders: Vec<_> = [0, 5, 30]
        .map(|pause| {
            let recorder = Recorder::default();
            recorder.pause.store(pause, SeqCst);
            recorder
        })
        .into();
    let kinds = [Delivery::EveryFrame, Delivery::Snapshot, Delivery::Snapshot];
    let open = |(r, k): (&Recorder, Delivery)| r.open(&router, k, SolverMode::Graph);
    let ids: Vec<_> = recorders.iter().zip(kinds).map(open).collect();

    let last = Arc::new(Mutex::new(Timestamp::from_nanos(0)));
    let threads: Vec<_> = (0..3)
        .map(|_| {
            let (router, last) = (router.clone(), last.clone());
            std::thread::spawn(move || {
                for _ in 0..150 {
                    {
                        // The application keeps the order between its threads.
                        let mut last = last.lock().unwrap();
                        let time =
                            Timestamp::now().max(Timestamp::from_nanos(last.as_nanos() + 1000));
                        router
                            .submit_at(source, time, &[number(time), number(time) / 2.0])
                            .unwrap();
                        *last = time;
                    }
                    millis(2);
                }
            })
        })
        .collect();
    for k in 0..20 {
        millis(12);
        let id = ids[k % 3];
        let config = router.config(id).unwrap();
        let tongue = if k % 2 == 0 {
            config.with_disabled([SIDE], OutputPart::Whole, DisableMode::Remove)
        } else {
            config.with_enabled([SIDE])
        };
        router.configure(id, tongue).unwrap();
    }
    threads.into_iter().for_each(|t| t.join().unwrap());
    let last = *last.lock().unwrap();
    for (recorder, kind) in recorders.iter().zip(kinds) {
        wait_for("the last frame", || recorder.last(JAW) == Some(number(last)));
        let sent: Vec<_> = recorder.all().into_iter().filter(|s| !s.idle).collect();
        assert!(sent.windows(2).all(|w| w[0].time <= w[1].time));
        let mut before = None;
        for packet in sent {
            let jaw = packet.value(JAW).unwrap();
            assert_eq!(packet.value(TONGUE).unwrap(), jaw / 2.0);
            // Between frames the time of `EveryFrame` goes on, and a frame that is older waits for it.
            let moved = packet.repeated || before == Some(packet.time);
            if kind == Delivery::Snapshot || !moved {
                assert_eq!(jaw, number(packet.time));
            }
            before = Some(packet.time);
        }
    }
    // The slow connection left more frames out. How many the fast one sees depends on the computer.
    let skipped = |k: usize| router.diagnostics(ids[k]).unwrap().skipped_frames;
    assert!(skipped(2) > skipped(0), "{} {}", skipped(0), skipped(2));
}

/// Before the first data the packets have the current time, and the first frame was captured earlier.
#[test]
fn the_first_frame_does_not_turn_the_time_back() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen]).unwrap();
    let recorder = Recorder::default();
    recorder.open(&router, Delivery::EveryFrame, SolverMode::Graph);
    wait_for("a packet without data", || recorder.all().iter().any(|s| s.idle));
    let captured = Timestamp::from_nanos(Timestamp::now().as_nanos() - 500_000_000);
    router.submit_at(source, captured, &[0.5]).unwrap();
    wait_for("the first frame", || recorder.last(JAW) == Some(0.5));
    let later = Timestamp::now();
    router.submit_at(source, later, &[0.75]).unwrap();
    wait_for("the next frame", || recorder.last(JAW) == Some(0.75));
    let sent = recorder.all();
    assert!(sent.windows(2).all(|w| w[0].time <= w[1].time), "{sent:?}");
    assert_eq!(sent.iter().find(|s| s.value(JAW) == Some(0.75)).unwrap().time, later);
}

/// Without frames the time of `EveryFrame` goes on. The next frame can be older than that: its values are sent,
/// but the time does not go back.
#[test]
fn a_late_frame_does_not_turn_the_time_back() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen]).unwrap();
    let recorder = Recorder::default();
    recorder.open(&router, Delivery::EveryFrame, SolverMode::Graph);
    let start = Timestamp::now();
    let at = |nanos: i64| Timestamp::from_nanos(start.as_nanos() + nanos);
    router.submit_at(source, start, &[0.25]).unwrap();
    wait_for("a repeat", || recorder.all().iter().any(|s| s.repeated && s.time > at(10_000_000)));
    router.submit_at(source, at(1), &[0.5]).unwrap();
    wait_for("the late frame", || recorder.last(JAW) == Some(0.5));
    // From here on the frames are in time again, and their time is exactly the given one.
    let later = Timestamp::now();
    router.submit_at(source, later, &[0.75]).unwrap();
    wait_for("the next frame", || recorder.last(JAW) == Some(0.75));
    let sent: Vec<_> = recorder.all().into_iter().filter(|s| !s.idle).collect();
    assert!(sent.windows(2).all(|w| w[0].time <= w[1].time));
    let frame = sent.iter().find(|s| s.value(JAW) == Some(0.75)).unwrap();
    assert_eq!(frame.time, later);
}

#[test]
fn a_slow_or_broken_connection_does_not_stop_the_others() {
    struct Panics;
    impl Protocol for Panics {
        fn send(&mut self, _: &Packet<'_>) -> Result<()> {
            panic!("a mistake in an own protocol")
        }
    }
    in_time("the fast connection and the shutdown", || {
        let router = Router::new();
        let source = router.add_source(&[JawOpen]).unwrap();
        let [slow, fast] = [0; 2].map(|_| Recorder::default());
        slow.pause.store(2000, SeqCst);
        slow.open(&router, Delivery::Snapshot, SolverMode::Smooth);
        let broken = router
            .add_connection(setup(Delivery::Snapshot, SolverMode::Smooth), Box::new(Panics))
            .unwrap();
        fast.open(&router, Delivery::EveryFrame, SolverMode::Smooth);
        let mut longest = Duration::ZERO;
        for k in 0..60 {
            let start = Instant::now();
            router.submit(source, &[k as f32 / 60.0]).unwrap();
            longest = longest.max(start.elapsed());
            millis(5);
        }
        let frames = fast.all().iter().filter(|s| !s.idle && !s.repeated).count();
        // Only the broken one is closed.
        wait_for("the panic", || router.connections().unwrap().len() == 2);
        assert!(router.config(broken).is_err());
        let events = router.poll_events(100);
        assert!(
            events
                .iter()
                .any(|e| e.kind == EventKind::Failed && e.error == Some(ErrorCode::Internal))
        );
        assert!(
            events
                .iter()
                .any(|e| e.kind == EventKind::Disconnected && e.connection == Some(broken))
        );
        let start = Instant::now();
        router.shutdown();
        let shutdown = start.elapsed();
        longest < Duration::from_millis(5) && frames > 50 && shutdown < Duration::from_millis(1300)
    });
}

/// Without data the neutral values go out, after it the last face stays.
#[test]
fn before_the_first_frame_and_after_the_last_one() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen]).unwrap();
    let recorder = Recorder::default();
    let id = recorder.open(&router, Delivery::Snapshot, SolverMode::Smooth);
    wait_for("neutral values", || recorder.all().len() >= 4);
    assert!(recorder.take().iter().all(|s| s.idle && s.values.iter().all(|v| v.1 == 0.0)));

    // The first frame is sent even if it is neutral: before it the receiver got something else.
    router.submit(source, &[0.0]).unwrap();
    wait_for("the first frame", || recorder.all().iter().any(|s| !s.idle && !s.repeated));
    router.submit(source, &[0.8]).unwrap();
    // 3 repeats, then every 250 ms: some short pauses and then only long ones.
    let pauses = || -> Vec<Duration> {
        let all = recorder.all();
        let repeats = all.iter().filter(|s| s.value(JAW) == Some(0.8) && s.repeated);
        let times: Vec<_> = repeats.map(|s| s.at).collect();
        times.windows(2).map(|w| w[1] - w[0]).collect()
    };
    let is_long = |pause: &Duration| *pause > Duration::from_millis(200);
    wait_for("two refreshes", || pauses().iter().filter(|p| is_long(p)).count() >= 2);
    let short = pauses().iter().filter(|p| !is_long(p)).count();
    assert!(short <= 5, "{:?}", pauses());
    assert_eq!(recorder.take().last().unwrap().value(JAW), Some(0.8));

    router.clear_all().unwrap();
    wait_for("no data", || recorder.last(JAW) == Some(0.0));
    let diagnostics = router.diagnostics(id).unwrap();
    assert!(diagnostics.frames >= 2 && diagnostics.packets > 6 && diagnostics.solver_failures == 0);
}

/// Otherwise the receiver thinks for a moment that the face is lost, and gets a time that is later than the one of the frame.
#[test]
fn a_new_connection_begins_with_the_data_that_is_there() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen]).unwrap();
    let time = Timestamp::from_nanos(Timestamp::now().as_nanos() - 500_000_000);
    router.submit_at(source, time, &[0.5]).unwrap();
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..500 {
                    let recorder = Recorder::default();
                    let id = recorder.open(&router, Delivery::Snapshot, SolverMode::Graph);
                    wait_for("the first packet", || !recorder.all().is_empty());
                    router.disconnect(id).unwrap();
                    let first = &recorder.all()[0];
                    assert!(!first.idle && first.time == time, "{first:?}");
                }
            });
        }
    });
}

/// `Smooth` must arrive although the frames have stopped.
#[test]
fn smoothing_goes_on_without_frames() {
    in_time("more than 3 steps", || {
        let router = Router::new();
        let source = router.add_source(&[JawOpen, JawRight, JawLeft]).unwrap();
        let recorder = Recorder::default();
        // Without direct outputs for all shapes the solver works. Not with `configure`: its calculation could come
        // after the second frame, and a new one starts at the end.
        let config = ConnectionConfig::new().with_smoothing(0.1, 2.0).unwrap();
        let setup = setup(Delivery::Snapshot, SolverMode::Smooth).with_config(config);
        router.add_connection(setup, recorder.protocol()).unwrap();
        let start = Instant::now();
        router.submit(source, &[0.0, 0.0, 0.0]).unwrap();
        wait_for("the first frame", || recorder.all().iter().any(|s| !s.idle));
        router.submit(source, &[1.0, 0.0, 0.0]).unwrap();
        wait_for("the exact answer", || recorder.last(JAW).is_some_and(|jaw| jaw > 0.999));
        let mut steps: Vec<_> =
            recorder.all().iter().filter_map(|s| Some((s.at, s.value(JAW)?))).collect();
        steps.dedup_by_key(|step| step.1);
        // The settings allow 0.1 at once and 2 per second. After a pause of the thread a step is longer, but never faster.
        let fits = |step: &(Instant, f32)| step.1 < 0.11 + 2.0 * (step.0 - start).as_secs_f32();
        assert!(steps.iter().all(fits), "{steps:?}");
        steps.len() > 3
    });
}

/// The same for an output with two sides that has to go from one end to the other. Then the steps end.
#[test]
fn a_signed_output_goes_to_the_other_side_without_frames() {
    in_time("many steps between the sides", || {
        let router = Router::new();
        let source = router.add_source(&[JawRight, JawLeft]).unwrap();
        let recorder = Recorder::default();
        // Not with `configure`: its calculation could come after the second frame, and a new one starts at the end.
        let config = ConnectionConfig::new().with_smoothing(0.0, 5.0).unwrap();
        let setup = setup(Delivery::EveryFrame, SolverMode::Smooth).with_config(config);
        router.add_connection(setup, recorder.protocol()).unwrap();
        router.submit(source, &[1.0, 0.0]).unwrap();
        wait_for("the right side", || recorder.last(SIDE).is_some_and(|v| v > 0.999));
        router.submit(source, &[0.0, 1.0]).unwrap();
        wait_for("the left side", || recorder.last(SIDE).unwrap() < -0.999);
        let sent = recorder.all().into_iter().filter(|s| !s.idle);
        let steps: Vec<_> =
            sent.filter_map(|s| Some((s.time.as_nanos(), s.value(SIDE)?))).collect();
        // The gain is 0, so 5 per second is the only speed: 0.4 s. After a pause of the thread a step is longer, but
        // never faster.
        let fits =
            |step: &(i64, f32)| 1.0 - step.1 < 5.0 * (step.0 - steps[0].0) as f32 * 1e-9 + 0.01;
        let goes_down = steps.windows(2).all(|w| w[1].1 <= w[0].1 || w[0].1 < 0.0);
        assert!(steps.iter().all(fits) && goes_down, "{steps:?}");
        // Steps every 10 ms would be 30 packets.
        millis(50);
        recorder.take();
        let start = Instant::now();
        millis(300);
        let packets = recorder.take().len() as u128;
        assert!(packets < 10 + start.elapsed().as_millis() / 100, "{packets}");
        steps.iter().filter(|step| step.1.abs() < 0.9).count() > 5
    });
}

/// Messages of the application wake the thread more often than the smoothing makes a step.
#[test]
fn own_messages_do_not_stop_the_smoothing() {
    let router = Router::new();
    let source = router.add_source(&[JawRight, JawLeft]).unwrap();
    let recorder = Recorder::default();
    let id = recorder.open(&router, Delivery::Changes, SolverMode::Smooth);
    router.configure(id, ConnectionConfig::new().with_smoothing(0.0, 5.0).unwrap()).unwrap();
    router.submit(source, &[1.0, 0.0]).unwrap();
    wait_for("the right side", || recorder.last(SIDE).is_some_and(|v| v > 0.999));
    // The last frame. The way to the other side takes 0.4 s.
    router.submit(source, &[0.0, 1.0]).unwrap();
    let handle = router.internal_handle();
    wait_for("the left side", || {
        handle.work(id, &[]).unwrap();
        recorder.last(SIDE).unwrap() < -0.999
    });
}

/// "No data" is not a frame: the time goes on and does not start again from the last frame.
#[test]
fn the_time_goes_on_after_clear() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen]).unwrap();
    let recorder = Recorder::default();
    recorder.open(&router, Delivery::EveryFrame, SolverMode::Graph);
    router.submit(source, &[0.5]).unwrap();
    wait_for("the face", || recorder.last(JAW) == Some(0.5));
    millis(800);
    router.clear_all().unwrap();
    wait_for("the neutral face", || recorder.last(JAW) == Some(0.0));
    millis(400);
    let sent = recorder.all();
    let first = sent.iter().find(|s| s.value(JAW) == Some(0.5)).unwrap();
    for packet in sent.iter().filter(|s| s.at > first.at) {
        let time = (packet.time.as_nanos() - first.time.as_nanos()) as f64 / 1e9;
        let real = (packet.at - first.at).as_secs_f64();
        assert!((time - real).abs() < 0.2, "{time} s instead of {real} s");
    }
}

#[test]
fn errors_of_sending_are_reported_once_and_repaired() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen]).unwrap();
    let recorder = Recorder::default();
    let id = recorder.open(&router, Delivery::Changes, SolverMode::Graph);
    router.submit(source, &[0.1]).unwrap();
    wait_for("the first value", || recorder.last(JAW) == Some(0.1));
    recorder.fails.store(true, SeqCst);
    router.submit(source, &[0.9]).unwrap();
    wait_for("errors", || router.diagnostics(id).unwrap().send_errors >= 3);
    recorder.fails.store(false, SeqCst);
    wait_for("the lost value", || recorder.last(JAW) == Some(0.9));
    let failed = router.poll_events(100).into_iter().filter(|e| e.kind == EventKind::Failed);
    let failed: Vec<_> = failed.collect();
    assert_eq!((failed.len(), failed[0].error), (1, Some(ErrorCode::Network)));
}

#[test]
fn a_disabled_output_becomes_neutral_and_stops() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen, JawLeft, TongueOut]).unwrap();
    for kind in [Delivery::Changes, Delivery::Snapshot] {
        let recorder = Recorder::default();
        let id = recorder.open(&router, kind, SolverMode::Graph);
        router.submit(source, &[0.7, 0.6, 0.5]).unwrap();
        wait_for("the face", || recorder.last(JAW) == Some(0.7));
        let config = router.config(id).unwrap();
        let all = router.outputs(id).unwrap();
        router
            .configure(id, config.with_disabled([JAW], OutputPart::Whole, DisableMode::Replace))
            .unwrap();
        assert_eq!(router.outputs(id).unwrap().len(), all.len() - 1);
        wait_for("the neutral value", || recorder.last(JAW) == Some(0.0));
        // On a busy computer the repeats come later, but there are not more of them.
        let neutral =
            |sent: &[Sent]| sent.iter().filter(|s| !s.idle && s.value(JAW) == Some(0.0)).count();
        wait_for("the repeats and a packet without it", || {
            let sent = recorder.all();
            neutral(&sent) >= 3 && sent.last().is_some_and(|s| s.value(JAW).is_none())
        });
        millis(300);
        let sent = recorder.take();
        assert!((3..=5).contains(&neutral(&sent)), "{kind:?} {}", neutral(&sent));
        assert!(sent.iter().all(|s| !s.values.is_empty()));

        // Half of an output: the value is calculated again.
        assert_eq!(router.config(id).unwrap().disabled().len(), 1);
        let half = ConnectionConfig::new().with_mode(SolverMode::Graph);
        router
            .configure(id, half.with_disabled([SIDE], OutputPart::Lower, DisableMode::Replace))
            .unwrap();
        wait_for("both", || recorder.last(SIDE) == Some(0.0) && recorder.last(JAW) == Some(0.7));
        router.disconnect(id).unwrap();
        wait_for("the end of the protocol", || recorder.dropped.load(SeqCst));
    }
}

/// The test moves one output through its whole range, also a disabled one, and the face is neutral.
#[test]
fn a_test_moves_only_one_output() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen, JawRight]).unwrap();
    let recorder = Recorder::default();
    let id = recorder.open(&router, Delivery::EveryFrame, SolverMode::Smooth);
    let config =
        ConnectionConfig::new().with_disabled([SIDE], OutputPart::Whole, DisableMode::Remove);
    router.configure(id, config).unwrap();
    router.submit(source, &[0.8, 0.5]).unwrap();
    wait_for("the face", || recorder.last(JAW) == Some(0.8));
    millis(50);
    recorder.take();

    router.start_test(id, SIDE).unwrap();
    wait_for("the test", || recorder.last(SIDE).is_some());
    recorder.take();
    let values = |sent: &[Sent]| -> Vec<(i64, f32)> {
        sent.iter().filter_map(|s| Some((s.time.as_nanos(), s.value(SIDE)?))).collect()
    };
    wait_for("the whole range", || {
        // Frames of the application do not disturb it.
        router.submit(source, &[0.8, 0.5]).unwrap();
        millis(16);
        let values = values(&recorder.all());
        let reached = |end: f32| values.iter().any(|v| v.1 * end > 0.95);
        values.len() > 40 && reached(-1.0) && reached(1.0)
    });
    let sent = recorder.take();
    // A sine with a period of one second. A slow computer makes longer steps, but not a faster movement.
    let fits = |w: &[(i64, f32)]| {
        let seconds = (w[1].0 - w[0].0) as f32 / 1e9;
        (w[1].1 - w[0].1).abs() < std::f32::consts::TAU * seconds + 0.001
    };
    let values = values(&sent);
    assert!(values.windows(2).all(fits), "smooth: {values:?}");
    assert!(sent.iter().all(|s| s.value(JAW) == Some(0.0)));

    router.stop_test(id).unwrap();
    wait_for("the face again", || recorder.last(JAW) == Some(0.8));
    wait_for("the tested output is neutral", || recorder.last(SIDE) == Some(0.0));
    // Everything that stays is sent again every 250 ms.
    wait_for("the tested output is not sent any more", || {
        let all = recorder.all();
        let last = all.iter().rev().find(|s| s.value(SIDE).is_some());
        last.is_some_and(|s| s.at.elapsed() > Duration::from_millis(300))
    });

    // The tongue is visible only with an open mouth.
    router.start_test(id, TONGUE).unwrap();
    wait_for("the open mouth", || recorder.last(JAW) == Some(1.0));
    // A rotation makes a small circle.
    router.start_test(id, HEAD).unwrap();
    let head = || {
        let values = recorder.all().into_iter().flat_map(|s| s.values);
        values.filter(|v| v.0 == HEAD).map(|v| v.1.abs()).fold(0.0, f32::max)
    };
    wait_for("the edge of the circle", || head() > 14.0);
    millis(1000);
    assert!(head() <= 15.0, "{}", head());
    assert_eq!(router.start_test(id, OutputId::new(77)).unwrap_err().code(), ErrorCode::NotFound);
}

/// Another test starts without a stop of the first one.
#[test]
fn a_test_after_a_test_of_a_disabled_output() {
    let router = Router::new();
    let source = router.add_source(&[JawOpen]).unwrap();
    for kind in [Delivery::Changes, Delivery::Snapshot, Delivery::EveryFrame] {
        let recorder = Recorder::default();
        let id = recorder.open(&router, kind, SolverMode::Graph);
        let config = ConnectionConfig::new().with_disabled(
            [JAW, SIDE],
            OutputPart::Whole,
            DisableMode::Remove,
        );
        router.configure(id, config).unwrap();
        router.submit(source, &[0.0]).unwrap();
        millis(50);
        let moves = |output| recorder.last(output).is_some_and(|v| v.abs() > 0.3);
        router.start_test(id, SIDE).unwrap();
        wait_for("the first test", || moves(SIDE));
        router.start_test(id, TONGUE).unwrap();
        wait_for("the first output is neutral", || recorder.last(SIDE) == Some(0.0));
        wait_for("the second test", || moves(TONGUE));
        // Back at once: the output that moves again must not get the neutral value of the end.
        router.start_test(id, SIDE).unwrap();
        router.start_test(id, JAW).unwrap();
        router.start_test(id, SIDE).unwrap();
        wait_for("the first test again", || moves(SIDE));
        for sent in recorder.all() {
            assert!(sent.values.iter().filter(|v| v.0 == SIDE).count() <= 1, "{sent:?}");
        }
        // The end comes before the neutral value of the first output has been repeated.
        router.start_test(id, JAW).unwrap();
        router.stop_test(id).unwrap();
        for output in [SIDE, JAW, TONGUE] {
            wait_for("all are neutral", || recorder.last(output).is_none_or(|v| v == 0.0));
        }
        router.disconnect(id).unwrap();
    }
}

// ---- Avatars and callbacks.

/// A connection as the one of VRChat: its messages come with the avatar.
struct Game {
    router: Arc<Router>,
    recorder: Recorder,
    id: ConnectionId,
}

impl Game {
    fn new() -> Self {
        let (router, recorder) = (Arc::new(Router::new()), Recorder::default());
        let setup =
            setup(Delivery::Changes, SolverMode::Smooth).internal_by_avatar(Arc::new(7_u32));
        let id = router.add_connection(setup, recorder.protocol()).unwrap();
        let source = router.add_source(&[JawOpen, JawRight]).unwrap();
        router.submit(source, &[0.5, 0.25]).unwrap();
        Self { router, recorder, id }
    }
    fn handle(&self) -> Handle {
        self.router.internal_handle()
    }
    fn avatar(&self, name: &str) {
        let message = |tag, output| Message { tag, output, show: Show::Numbers };
        let messages = vec![message(0, JAW), message(1, SIDE)];
        let layout = Layout { messages, ..Layout::default() };
        self.handle().set_avatar(self.id, name, layout);
    }
    fn state(&self) -> ConnectionState {
        self.router.connections().unwrap()[0].state
    }
    fn errors(&self) -> Vec<(ErrorCode, String)> {
        let failed =
            self.router.poll_events(1000).into_iter().filter(|e| e.kind == EventKind::Failed);
        failed.map(|e| (e.error.unwrap(), e.message)).collect()
    }
}
fn only_jaw() -> ConnectionConfig {
    ConnectionConfig::new().with_disabled([SIDE], OutputPart::Whole, DisableMode::Remove)
}

#[test]
fn the_avatar_callback_gives_the_settings() {
    let game = Game::new();
    millis(50);
    assert!(game.recorder.all().is_empty() && game.state() == ConnectionState::Preparing);
    // Without a callback the settings of the connection stay.
    game.avatar("first");
    wait_for("the face", || game.recorder.last(SIDE) == Some(0.25));
    assert_eq!(game.state(), ConnectionState::Active);

    let seen = Arc::new(Mutex::new(Vec::new()));
    let copy = seen.clone();
    game.router
        .set_avatar_configurator(move |request| {
            copy.lock().unwrap().push((request.avatar_id.clone(), request.outputs.clone()));
            Ok(only_jaw())
        })
        .unwrap();
    game.recorder.take();
    game.avatar("second");
    wait_for("the new face", || game.recorder.last(JAW) == Some(0.5));
    millis(50);
    // The new avatar does not know the old addresses, so nothing becomes neutral.
    assert_eq!(game.recorder.last(SIDE), None);
    assert_eq!(*seen.lock().unwrap(), [("second".to_string(), vec![JAW, SIDE])]);
    assert_eq!(game.router.config(game.id).unwrap(), only_jaw());
    // Later the application can change them as usual.
    game.router.configure(game.id, ConnectionConfig::new()).unwrap();
    wait_for("the other output", || game.recorder.last(SIDE) == Some(0.25));
    let info = &game.router.connections().unwrap()[0];
    assert_eq!(info.avatar_id.as_deref(), Some("second"));
    let events = game.router.poll_events(100);
    let avatars: Vec<_> = events.iter().filter_map(|e| e.avatar_id.clone()).collect();
    assert_eq!(avatars, ["first", "second"]);
}

#[test]
fn a_failed_avatar_callback_gives_the_default_settings() {
    let game = Game::new();
    game.router.configure(game.id, only_jaw()).unwrap();
    type Answer = fn() -> Result<ConnectionConfig>;
    let answers: [(Answer, &str); 3] = [
        (|| Err(Error::new(ErrorCode::Callback, "from python")), "from python"),
        (|| panic!("oh"), "panicked"),
        (
            || {
                Ok(ConnectionConfig::new().with_disabled(
                    [JAW],
                    OutputPart::Lower,
                    DisableMode::Remove,
                ))
            },
            "one side",
        ),
    ];
    for (answer, text) in answers {
        game.router.set_avatar_configurator(move |_| answer()).unwrap();
        game.recorder.take();
        game.avatar(text);
        wait_for("the face", || game.recorder.last(SIDE) == Some(0.25));
        assert_eq!(game.router.config(game.id).unwrap(), ConnectionConfig::new());
        let errors = game.errors();
        assert!(
            errors.len() == 1 && errors[0].0 == ErrorCode::Callback && errors[0].1.contains(text),
            "{errors:?}"
        );
    }
}

/// 2 s without an answer: default settings and an event. A late answer still works.
#[test]
fn a_late_avatar_callback() {
    let game = Game::new();
    let (go, wait) = channel::<()>();
    let wait = Mutex::new(wait);
    game.router
        .set_avatar_configurator(move |_| {
            wait.lock().unwrap().recv().unwrap();
            Ok(only_jaw())
        })
        .unwrap();
    let other = Recorder::default();
    other.open(&game.router, Delivery::EveryFrame, SolverMode::Smooth);
    let start = Instant::now();
    game.avatar("slow");
    let source = game.router.add_source(&[JawOpen]).unwrap();
    // Frames for other connections do not wait.
    let mut frames = Vec::new();
    while start.elapsed() < Duration::from_millis(1700) {
        frames.push(Instant::now());
        game.router.submit(source, &[0.5]).unwrap();
        millis(20);
    }
    assert!(game.recorder.all().is_empty() && game.state() == ConnectionState::Preparing);
    // From a frame to its packet: the pauses of the loop above are not exact, on macOS much longer.
    let sent = |frame: &Instant| {
        let all = other.all();
        all.iter().find(|s| !s.repeated && s.at >= *frame).map(|s| s.at - *frame)
    };
    wait_for("the last frame", || sent(frames.last().unwrap()).is_some());
    let delays: Vec<_> = frames.iter().filter_map(sent).collect();
    assert!(delays.iter().all(|d| *d < Duration::from_millis(500)), "{delays:?}");
    wait_for("the default settings", || game.recorder.last(SIDE) == Some(0.25));
    assert!(start.elapsed() > Duration::from_millis(1950));
    assert_eq!(
        game.errors(),
        [(ErrorCode::Callback, "the avatar callback failed: no answer in 2 s".into())]
    );
    go.send(()).unwrap();
    wait_for("the late answer", || game.router.config(game.id).unwrap() == only_jaw());
    wait_for("the neutral value", || game.recorder.last(SIDE) == Some(0.0));
}

/// The avatar changes while the callback thinks: its answer is dropped and it is asked again.
#[test]
fn a_new_avatar_during_the_answer() {
    let game = Game::new();
    let calls = Arc::new(Mutex::new(Vec::new()));
    let (go, wait) = channel::<()>();
    let (wait, copy) = (Mutex::new(wait), calls.clone());
    game.router
        .set_avatar_configurator(move |request| {
            copy.lock().unwrap().push(request.avatar_id.clone());
            wait.lock().unwrap().recv().unwrap();
            Ok(if request.avatar_id == "a" { only_jaw() } else { ConnectionConfig::new() })
        })
        .unwrap();
    game.avatar("a");
    wait_for("the first call", || calls.lock().unwrap().len() == 1);
    game.avatar("b");
    game.avatar("c");
    go.send(()).unwrap();
    wait_for("the second call", || calls.lock().unwrap().len() == 2);
    assert!(game.recorder.all().is_empty());
    go.send(()).unwrap();
    wait_for("the face", || game.recorder.last(SIDE) == Some(0.25));
    // "b" was already gone when its turn came.
    assert_eq!(*calls.lock().unwrap(), ["a", "c"]);
    assert_eq!(game.errors(), []);
}

/// A test that is started while the avatar changes belongs to the old avatar. It must end with it, otherwise
/// the new one would not get the face.
#[test]
fn a_test_does_not_outlive_its_avatar() {
    let game = Game::new();
    let message = |tag, output| Message { tag, output, show: Show::Numbers };
    let mut started = 0;
    for round in 0.. {
        if round >= 60 && started > 0 {
            break;
        }
        assert!(round < 160, "the avatar was always faster");
        // Only the old avatar has a tongue.
        let messages = vec![message(0, JAW), message(1, TONGUE)];
        let layout = Layout { messages, ..Layout::default() };
        game.handle().set_avatar(game.id, "old", layout);
        let (router, id) = (game.router.clone(), game.id);
        let test = std::thread::spawn(move || router.start_test(id, TONGUE));
        // Another moment of the start in every round. A busy computer starts the thread later.
        millis(5 * u64::saturating_sub(round, 59));
        let moment = Instant::now() + Duration::from_micros(round * 10);
        while Instant::now() < moment {
            std::hint::spin_loop();
        }
        game.avatar("new");
        match test.join().unwrap() {
            Ok(()) => started += 1,
            Err(error) => assert_eq!(error.code(), ErrorCode::NotFound),
        }
        millis(10);
        game.recorder.take();
        // Longer than two steps of a test.
        millis(40);
        assert_eq!(game.recorder.last(TONGUE), None, "round {round}");
    }
}

/// Methods of the library inside of a callback, even the shutdown.
#[test]
fn a_callback_can_call_the_library() {
    let game = Game::new();
    let router = Arc::downgrade(&game.router);
    let (done, wait) = channel();
    let id = game.id;
    game.router
        .set_avatar_configurator(move |_| {
            let router = router.upgrade().unwrap();
            router.configure(id, ConnectionConfig::new()).unwrap();
            router.poll_events(10);
            router.set_connection_filter(|_| Ok(Decision::Deny)).unwrap();
            let start = Instant::now();
            router.shutdown();
            done.send((start.elapsed(), router.connections().unwrap_err().code())).unwrap();
            Ok(only_jaw())
        })
        .unwrap();
    game.avatar("any");
    let (time, code) = wait.recv_timeout(Duration::from_secs(3)).unwrap();
    assert!(time < Duration::from_millis(500), "it waits for itself: {time:?}");
    assert_eq!(code, ErrorCode::Closed);
    assert!(game.recorder.dropped.load(SeqCst));
}

/// The code of the application can run when its callback is freed, in Python for example.
#[test]
fn a_callback_that_is_freed_can_call_the_library() {
    struct Freed(std::sync::Weak<Router>, Arc<AtomicU32>);
    impl Drop for Freed {
        fn drop(&mut self) {
            if let Some(router) = self.0.upgrade() {
                router.connections().unwrap();
                self.1.fetch_add(1, SeqCst);
            }
        }
    }
    let (router, count) = (Arc::new(Router::new()), Arc::new(AtomicU32::new(0)));
    let change = {
        let (router, count) = (router.clone(), count.clone());
        move || {
            for _ in 0..2 {
                let freed = Freed(Arc::downgrade(&router), count.clone());
                let filter = move |_: &ConnectionRequest| {
                    Ok(freed.0.upgrade().map_or(Decision::Deny, |_| Decision::Allow))
                };
                router.set_connection_filter(filter).unwrap();
                let freed = Freed(Arc::downgrade(&router), count.clone());
                let settings = move |_: &AvatarRequest| {
                    Ok(freed.0.upgrade().map_or_else(only_jaw, |_| only_jaw()))
                };
                router.set_avatar_configurator(settings).unwrap();
            }
            router.clear_connection_filter().unwrap();
            router.clear_avatar_configurator().unwrap();
        }
    };
    std::thread::spawn(change); // not joined: it waited for itself forever
    wait_for("the callbacks are freed", || count.load(SeqCst) == 4);
}

#[test]
fn a_shutdown_does_not_wait_for_a_callback() {
    let game = Game::new();
    let started = Arc::new(AtomicBool::new(false));
    let copy = started.clone();
    game.router
        .set_avatar_configurator(move |_| {
            copy.store(true, SeqCst);
            millis(1500);
            Ok(only_jaw())
        })
        .unwrap();
    game.avatar("any");
    wait_for("the callback", || started.load(SeqCst));
    let start = Instant::now();
    game.router.shutdown();
    game.router.shutdown();
    assert!(start.elapsed() < Duration::from_millis(500));
    assert_eq!(game.router.config(game.id).unwrap_err().code(), ErrorCode::Closed);
}

#[test]
fn the_filter_decides_about_found_programs() {
    let router = Router::new();
    let handle = router.internal_handle();
    let ask = |this_computer: bool, name: &str| {
        let (sender, answer) = channel();
        let (protocol, name) = (ProtocolId::VRCHAT, name.to_string());
        let request = handle.request(protocol, name, ([1, 2, 3, 4], 5).into(), this_computer);
        handle.ask(request, move |a| sender.send(a).unwrap());
        answer.recv_timeout(Duration::from_secs(3)).unwrap()
    };
    // Without a filter only this computer.
    assert_eq!(
        (ask(true, "a").unwrap(), ask(false, "a").unwrap()),
        (Decision::Allow, Decision::Deny)
    );
    router
        .set_connection_filter(|r| match r.name.as_str() {
            "good" => Ok(Decision::Allow),
            "panic" => panic!(),
            "error" => Err(Error::new(ErrorCode::Callback, "x")),
            _ => Ok(Decision::Deny),
        })
        .unwrap();
    assert_eq!(
        (ask(false, "good").unwrap(), ask(true, "a").unwrap()),
        (Decision::Allow, Decision::Deny)
    );
    assert!(ask(true, "panic").is_err() && ask(true, "error").is_err());
    router.clear_connection_filter().unwrap();
    assert_eq!(ask(true, "x").unwrap(), Decision::Allow);
}

#[test]
fn the_event_queue_keeps_the_newest() {
    let router = Router::new();
    let handle = router.internal_handle();
    for k in 0..1100 {
        let request =
            handle.request(ProtocolId::VRCHAT, k.to_string(), ([1, 1, 1, 1], 1).into(), true);
        handle.report(&request, EventKind::Denied, None);
    }
    let events = router.poll_events(3);
    let names: Vec<_> = events.iter().map(|e| e.name.as_str()).collect();
    assert_eq!((events[0].kind, names), (EventKind::EventsLost, vec!["", "76", "77"]));
    assert_eq!((router.poll_events(5000).len(), router.poll_events(5).len()), (1022, 0));
    // The last events can be read after the shutdown.
    Recorder::default().open(&router, Delivery::Snapshot, SolverMode::Graph);
    router.shutdown();
    assert_eq!(router.poll_events(5)[0].kind, EventKind::Connected);
}

/// The application takes over the address of a disabled output.
#[test]
fn an_own_value_is_not_overwritten() {
    let game = Game::new();
    game.avatar("a");
    wait_for("the face", || game.recorder.last(SIDE) == Some(0.25));
    let handle = game.handle();
    assert_eq!(
        (handle.is_sent(game.id, 1), handle.is_sent(game.id, 9)),
        (Ok(Some(true)), Ok(None))
    );
    game.router.configure(game.id, only_jaw()).unwrap();
    // At once, before the new calculation is ready.
    assert_eq!(handle.is_sent(game.id, 1), Ok(Some(false)));
    handle.work(game.id, &[1]).unwrap();
    millis(5);
    game.recorder.take();
    millis(300);
    assert_eq!(game.recorder.last(SIDE), None);
    game.router.configure(game.id, ConnectionConfig::new()).unwrap();
    wait_for("the face again", || game.recorder.last(SIDE) == Some(0.25));
    assert_eq!(*handle.extension::<u32>(game.id).unwrap(), 7);
    assert_eq!(handle.extension::<i8>(game.id).unwrap_err().code(), ErrorCode::Unsupported);
}

/// A test moves a disabled output also if the application has written its address before.
#[test]
fn a_test_takes_an_own_address() {
    let game = Game::new();
    game.avatar("a");
    wait_for("the face", || game.recorder.last(SIDE) == Some(0.25));
    game.router.configure(game.id, only_jaw()).unwrap();
    game.handle().work(game.id, &[1]).unwrap();
    millis(100);
    game.recorder.take();
    game.router.start_test(game.id, SIDE).unwrap();
    wait_for("the test", || game.recorder.last(SIDE).is_some_and(|v| v > 0.5));
    // The application writes during the test: its value stays.
    game.handle().work(game.id, &[1]).unwrap();
    millis(50);
    game.recorder.take();
    millis(100);
    assert_eq!(game.recorder.last(SIDE), None);
    // Without that the output is neutral after the test.
    game.router.start_test(game.id, SIDE).unwrap();
    wait_for("the test again", || game.recorder.last(SIDE).is_some_and(|v| v > 0.5));
    game.router.stop_test(game.id).unwrap();
    wait_for("the neutral value", || game.recorder.last(SIDE) == Some(0.0));
}

/// A receiver that moves something by itself while it gets nothing, as VRChat with the eyes.
#[test]
fn an_output_that_needs_data_is_silent_without_it() {
    let game = Game::new();
    let message = |tag, output| Message { tag, output, show: Show::Numbers };
    let messages = vec![message(0, JAW), message(2, TONGUE)];
    let layout = Layout { messages, only_with_data: vec![TONGUE], ..Layout::default() };
    let graph = || ConnectionConfig::new().with_mode(SolverMode::Graph);
    game.router.configure(game.id, graph()).unwrap();
    game.handle().set_avatar(game.id, "a", layout);
    let last = || game.recorder.last(TONGUE);
    let silent = |what: &str| {
        game.recorder.take();
        millis(400);
        assert_eq!(last(), None, "{what}");
        assert!(game.recorder.last(JAW).is_some(), "{what}: the others go on");
    };
    wait_for("the face", || game.recorder.last(JAW) == Some(0.5));
    assert_eq!(last(), None);
    silent("no data");

    let source = game.router.add_source(&[TongueOut]).unwrap();
    game.router.submit(source, &[0.75]).unwrap();
    wait_for("the data", || last() == Some(0.75));
    game.recorder.take();
    wait_for("the refresh", || last() == Some(0.75));
    // New settings do not disturb it.
    let config = graph().with_disabled([JAW], OutputPart::Whole, DisableMode::Remove);
    game.recorder.take();
    game.router.configure(game.id, config).unwrap();
    millis(200);
    game.router.configure(game.id, graph()).unwrap();
    millis(200);
    let all = game.recorder.all();
    assert!(all.iter().flat_map(|s| &s.values).all(|v| v.0 != TONGUE || v.1 == 0.75), "{all:?}");

    // No data again: neutral with repeats, then nothing.
    game.recorder.take();
    game.router.clear(&[TongueOut]).unwrap();
    millis(200);
    let all = game.recorder.take();
    let sent = all.iter().flat_map(|s| &s.values).filter(|v| v.0 == TONGUE);
    // One from the time before can still be on the way.
    let sent: Vec<_> = sent.skip_while(|v| v.1 == 0.75).collect();
    assert!(sent.len() >= 3 && sent.iter().all(|v| v.1 == 0.0), "{sent:?}");
    silent("after clear");
    // 0 is data.
    game.router.submit(source, &[0.0]).unwrap();
    wait_for("the zero", || last() == Some(0.0));
    game.router.clear(&[TongueOut]).unwrap();
    millis(200);

    // A test of another output leaves it alone, its own test moves it.
    game.recorder.take();
    game.router.start_test(game.id, JAW).unwrap();
    millis(300);
    assert_eq!(last(), None);
    game.router.start_test(game.id, TONGUE).unwrap();
    wait_for("the test", || last().is_some_and(|v| v > 0.5));
    game.router.stop_test(game.id).unwrap();
    wait_for("neutral after the test", || last() == Some(0.0));
    millis(200);
    silent("after the test");

    // The data goes away together with the start of a test: it must not keep the last value.
    game.router.submit(source, &[0.75]).unwrap();
    wait_for("the data", || last() == Some(0.75));
    game.router.clear(&[TongueOut]).unwrap();
    game.router.start_test(game.id, JAW).unwrap();
    wait_for("neutral during the test", || last() == Some(0.0));
    game.router.stop_test(game.id).unwrap();
    millis(200);
    silent("at the end");
}
