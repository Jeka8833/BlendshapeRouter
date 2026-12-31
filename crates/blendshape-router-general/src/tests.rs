//! Packets against the ones of another implementation, and connections over the real network of this computer
//! with receivers that are not real.
use super::*;
use blendshape_router_core::{
    ConnectionState, Decision, DisableMode, Event, EventKind, OutputPart, Parameter, SolverMode,
    Timestamp,
};
use discovery::Found;
use send::both_clocks;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::net::UdpSocket;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::thread::sleep;
use std::time::Instant;

// ---- Packets.

/// Values by the name in the protocol, in the order of our outputs.
fn values(formulas: &Formulas, by_name: &Value) -> Vec<(blendshape_router_core::OutputId, f32)> {
    let mut result = Vec::new();
    for output in formulas.outputs() {
        for value in by_name[output.name].as_array().into_iter().flatten() {
            let id = blendshape_router_core::OutputId::new(output.number);
            result.push((id, value.as_f64().unwrap() as f32));
        }
    }
    let count = by_name.as_object().unwrap().values().map(|v| v.as_array().unwrap().len());
    assert_eq!(result.len(), count.sum::<usize>(), "a name is unknown");
    result
}

/// `name-12|name#1.5,2,3|` as name with sign and numbers.
fn text_parts(text: &str) -> BTreeMap<String, Vec<f64>> {
    let parts: Vec<_> = text.strip_suffix('|').unwrap().split('|').collect();
    let parts = parts.into_iter().map(|part| {
        let end = part.find(['#', '&', '-']).unwrap() + 1;
        let numbers = part[end..].split(',').map(|n| n.parse().unwrap());
        (part[..end].to_string(), numbers.collect())
    });
    parts.collect()
}

fn near(a: &Value, b: &Value, path: &str) {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            assert!(a.keys().eq(b.keys()), "{path}");
            a.iter().for_each(|(key, value)| near(value, &b[key], &format!("{path}/{key}")));
        }
        (Value::Number(a), Value::Number(b)) => {
            let difference = (a.as_f64().unwrap() - b.as_f64().unwrap()).abs();
            assert!(difference <= 0.6e-4, "{path}: {a} {b}");
        }
        _ => assert_eq!(a, b, "{path}"),
    }
}

/// `tests/data/packets.json` has packets of an independent Python implementation.
#[test]
fn packets_match_the_reference() {
    let cases: Value = serde_json::from_str(include_str!("../tests/data/packets.json")).unwrap();
    let mut counts = BTreeMap::new();
    for case in cases.as_array().unwrap() {
        let (protocol, variant) =
            (case["protocol"].as_str().unwrap(), case["variant"].as_str().unwrap());
        let hex = case["packet"].as_str().unwrap();
        let bytes = (0..hex.len()).step_by(2).map(|k| u8::from_str_radix(&hex[k..k + 2], 16));
        let expected: Vec<u8> = bytes.collect::<std::result::Result<_, _>>().unwrap();
        let given = |formulas| values(formulas, &case["values"]);
        *counts.entry(protocol).or_insert(0) += 1;
        match protocol {
            "ifacialmocap" => {
                let mut text = "old".to_string();
                let given = given(IfacialmocapOutput::formulas());
                ifacialmocap::encode(&given, variant == "v2", &mut text).unwrap();
                let (new, old) =
                    (text_parts(&text), text_parts(std::str::from_utf8(&expected).unwrap()));
                assert!(new.keys().eq(old.keys()), "{text}");
                for (name, numbers) in &new {
                    let same = numbers.iter().zip(&old[name]).all(|(a, b)| (a - b).abs() < 1e-4);
                    assert!(same && numbers.len() == old[name].len(), "{name}: {numbers:?}");
                }
            }
            "meowface" => {
                let given = given(MeowfaceOutput::formulas());
                let mut new = meowface::encode(&given, true, 5);
                let mut old: Value = serde_json::from_slice(&expected).unwrap();
                assert_eq!(new["Timestamp"].take(), 5);
                old["Timestamp"].take();
                let shapes = |packet: &mut Value| {
                    let shapes = packet["BlendShapes"].take();
                    let shapes = shapes.as_array().unwrap().iter();
                    let shapes = shapes.map(|s| (s["k"].as_str().unwrap().into(), s["v"].clone()));
                    Value::Object(shapes.collect())
                };
                near(&shapes(&mut new), &shapes(&mut old), "");
                near(&new, &old, "");
            }
            "foxyface" => {
                let given = given(FoxyfaceOutput::formulas());
                let mut new = foxyface::encode(&given, 5, variant.parse().unwrap());
                let mut old: Value = serde_json::from_slice(&expected).unwrap();
                assert_eq!(new["Timestamp"].take(), 5);
                old["Timestamp"].take();
                near(&new, &old, "");
                assert!(new.to_string().len() < 2600);
            }
            "livelink" => {
                let numbers: Vec<i64> = variant.split(' ').map(|n| n.parse().unwrap()).collect();
                let rate = (numbers[1] as u32, numbers[2] as u32);
                let device = Some("0c1ab7a4-5f02-4e4c-9f3e-0123456789ab");
                let udp = Udp::new(([127, 0, 0, 1], 9).into()).unwrap();
                let sender = livelink::Sender::new(udp, "Лицо 1", device, rate).unwrap();
                let given = given(LivelinkOutput::formulas());
                assert_eq!(sender.encode(&given, numbers[0]), expected);
            }
            "babble" => {
                let packets: Vec<_> = babble::packets(&given(BabbleOutput::formulas())).collect();
                assert_eq!(packets, [expected]);
            }
            other => panic!("{other}"),
        }
    }
    let expected = [("babble", 72), ("foxyface", 1), ("ifacialmocap", 4), ("livelink", 3)];
    assert_eq!(counts, expected.into_iter().chain([("meowface", 1)]).collect());
}

// ---- Receivers that are not real.

/// What a program has understood from a packet.
#[derive(Clone, Debug, Default, PartialEq)]
struct Face {
    /// Milliseconds, or nanoseconds of UTC for Live Link.
    time: i64,
    /// The program thinks that there is a face.
    found: bool,
    values: BTreeMap<String, f64>,
}

fn read_json(packet: &[u8]) -> Face {
    let packet: Value = serde_json::from_slice(packet).unwrap();
    let mut values = BTreeMap::new();
    for (name, value) in packet["Values"].as_object().into_iter().flatten() {
        values.insert(name.clone(), value.as_f64().unwrap());
    }
    for shape in packet["BlendShapes"].as_array().into_iter().flatten() {
        values.insert(shape["k"].as_str().unwrap().into(), shape["v"].as_f64().unwrap());
    }
    let found = packet["FaceFound"] == true || packet["Values"].is_object();
    Face { time: packet["Timestamp"].as_i64().unwrap_or(0), found, values }
}
fn read_text(packet: &[u8]) -> Face {
    let mut values = BTreeMap::new();
    for (name, numbers) in text_parts(std::str::from_utf8(packet).unwrap()) {
        let numbers = numbers.iter().enumerate();
        numbers.for_each(|(k, n)| assert!(values.insert(format!("{name}{k}"), *n).is_none()));
    }
    Face { time: 0, found: true, values }
}
fn read_livelink(packet: &[u8]) -> Face {
    let number = |at: usize| u32::from_be_bytes(packet[at..at + 4].try_into().unwrap());
    let device = number(1) as usize;
    let at = 5 + device + 4 + number(5 + device) as usize;
    assert_eq!((packet[0], packet[at + 16], packet.len()), (6, 61, at + 17 + 61 * 4));
    let part = f64::from(f32::from_bits(number(at + 4)));
    let frames = f64::from(number(at)) + part;
    let time = frames * 1e9 * f64::from(number(at + 12)) / f64::from(number(at + 8));
    let value = |k: usize| f64::from(f32::from_bits(number(at + 17 + 4 * k)));
    let values = (0..61).map(|k| (format!("{k:02}"), value(k))).collect();
    Face { time: time as i64, found: true, values }
}
fn read_message(packet: &[u8]) -> Face {
    let (_, packet) = rosc::decoder::decode_udp(packet).unwrap();
    // The real receiver reads only one message.
    let rosc::OscPacket::Message(message) = packet else { panic!("a bundle") };
    let [rosc::OscType::Float(value)] = message.args[..] else { panic!("{message:?}") };
    Face { time: 0, found: true, values: [(message.addr, value.into())].into() }
}

fn socket() -> UdpSocket {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    socket.set_read_timeout(Some(Duration::from_millis(1000))).unwrap();
    socket
}
fn next(socket: &UdpSocket) -> Option<Vec<u8>> {
    let mut packet = [0; 65536];
    socket.recv(&mut packet).ok().map(|size| packet[..size].to_vec())
}
/// Everything that comes in this time.
fn collect(socket: &UdpSocket, time: Duration) -> Vec<Vec<u8>> {
    let start = Instant::now();
    let left = || time.checked_sub(start.elapsed()).filter(|left| !left.is_zero());
    let mut packets = Vec::new();
    while let Some(left) = left() {
        socket.set_read_timeout(Some(left)).unwrap();
        packets.extend(next(socket));
    }
    packets
}
fn wait_for(what: &str, seconds: u64, condition: impl Fn() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < Duration::from_secs(seconds), "waited too long: {what}");
        sleep(Duration::from_millis(5));
    }
}
fn graph() -> ConnectionConfig {
    ConnectionConfig::new().with_mode(SolverMode::Graph)
}

/// Opens a connection to the address of a socket.
type Connect = fn(&Router, SocketAddr) -> ConnectionId;
type Read = fn(&[u8]) -> Face;
const PROTOCOLS: [(&str, Connect, Read); 5] = [
    (
        "ifacialmocap",
        |r, a| connect_ifacialmocap(r, a, IfacialmocapOptions::new().with_config(graph())).unwrap(),
        read_text,
    ),
    (
        "meowface",
        |r, a| connect_meowface(r, a, MeowfaceOptions::new().with_config(graph())).unwrap(),
        read_json,
    ),
    (
        "foxyface",
        |r, a| connect_foxyface(r, a, FoxyfaceOptions::new().with_config(graph())).unwrap(),
        read_json,
    ),
    (
        "livelink",
        |r, a| connect_livelink(r, a, LivelinkOptions::new().with_config(graph())).unwrap(),
        read_livelink,
    ),
    (
        "babble",
        |r, a| connect_babble(r, a, BabbleOptions::new().with_config(graph())).unwrap(),
        read_message,
    ),
];

/// A small generator of numbers from 0 to 1, always the same.
struct Random(u64);
impl Random {
    fn next(&mut self) -> f64 {
        self.0 =
            self.0.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 40) as f64 / (1 << 24) as f64
    }
}

/// The logic of the receivers of FoxyFace and MeowFace: they stop for 10 to 50 ms, then take only the
/// last packet of the queue and no older time. 5% of the packets are lost on the way, and always the
/// first one with the last movement.
#[test]
fn everything_arrives_although_packets_are_lost() {
    std::thread::scope(|scope| {
        for (seed, (name, connect, read)) in PROTOCOLS.into_iter().enumerate() {
            // The time counts here, and a busy computer or slow timers can need more. A real mistake fails every time.
            scope.spawn(move || {
                let mut tries = (0..5).map(|_| lose_packets(seed as u64, name, connect, read));
                let failed: Vec<_> = tries.by_ref().map_while(Result::err).collect();
                assert!(failed.len() < 5, "never in time: {failed:#?}");
            });
        }
    });
}
fn lose_packets(
    seed: u64,
    name: &str,
    connect: Connect,
    read: Read,
) -> std::result::Result<(), String> {
    let router = Router::new();
    let shapes = &Parameter::ALL[..98];
    let source = router.add_source(shapes).unwrap();
    let bad = socket();
    connect(&router, bad.local_addr().unwrap());
    let (known, end) = (Arc::new(Mutex::new(Face::default())), Arc::new(AtomicBool::new(false)));
    let (got, stop) = (known.clone(), end.clone());
    let is_babble = name == "babble";
    // From 1 on it counts the packets since the last movement.
    let last = Arc::new(AtomicUsize::new(0));
    let after = last.clone();
    let mut random = Random(seed);
    let program = std::thread::spawn(move || {
        bad.set_nonblocking(true).unwrap();
        while !stop.load(SeqCst) {
            sleep(Duration::from_millis(10 + (random.next() * 40.0) as u64));
            let mut newest: Option<Face> = None;
            while let Some(packet) = next(&bad) {
                let first = after.load(SeqCst) > 0 && after.fetch_add(1, SeqCst) == 1;
                if first || random.next() < 0.05 {
                    continue;
                }
                let face = read(&packet);
                let mut known = got.lock().unwrap();
                if is_babble {
                    known.values.extend(face.values);
                } else if face.time >= known.time {
                    known.time = face.time;
                    newest = Some(face);
                }
            }
            if let Some(newest) = newest {
                got.lock().unwrap().values.extend(newest.values);
            }
        }
    });
    let mut random = Random(seed + 100);
    for _ in 0..40 {
        let face: Vec<f32> = shapes.iter().map(|_| random.next() as f32).collect();
        router.submit(source, &face).unwrap();
        sleep(Duration::from_millis(16));
    }
    last.store(1, SeqCst);
    let face: Vec<f32> = shapes.iter().map(|_| random.next() as f32).collect();
    router.submit(source, &face).unwrap();
    // 300 ms and 1.1 s are the goal, plus the stop of the receiver.
    sleep(Duration::from_millis(if is_babble { 1150 } else { 350 }));
    let known = known.lock().unwrap().values.clone();
    end.store(true, SeqCst);
    // A new connection gets everything at once.
    let good = socket();
    connect(&router, good.local_addr().unwrap());
    let mut expected = BTreeMap::new();
    for packet in collect(&good, Duration::from_millis(100)) {
        expected.extend(read(&packet).values);
    }
    program.join().unwrap();
    if expected.len() <= 40 {
        return Err(format!("{name}: only {} values at once", expected.len()));
    }
    for (output, value) in &expected {
        let got = known.get(output).copied();
        // A change below 1/256 may wait for the refresh.
        let same =
            got.is_some_and(|got| (got - value).abs() < if is_babble { 0.004 } else { 1e-9 });
        if !same {
            return Err(format!("{name} {output}: {got:?} instead of {value}"));
        }
    }
    Ok(())
}

#[test]
fn before_the_first_data() {
    let router = Router::new();
    let sockets = PROTOCOLS.map(|p| (p.0, socket(), p.1, p.2));
    let open = |s: &UdpSocket, connect: Connect| connect(&router, s.local_addr().unwrap());
    sockets.iter().for_each(|(_, s, connect, _)| _ = open(s, *connect));
    let source = router.add_source(&[Parameter::JawOpen]).unwrap();
    sleep(Duration::from_millis(50));
    for (name, socket, _, read) in &sockets {
        let packet = next(socket).unwrap();
        if *name == "foxyface" {
            let ping = json!({ "PingPacket": true, "Config": { "UdpReadTimeoutMs": 1000 } });
            assert_eq!(serde_json::from_slice::<Value>(&packet).unwrap(), ping);
        } else {
            assert_eq!(read(&packet).found, *name != "meowface");
        }
        collect(socket, Duration::from_millis(1));
    }
    // One frame. The program must not think during the repeats that the face is lost.
    router.submit(source, &[0.5]).unwrap();
    for (name, socket, _, read) in &sockets[1..3] {
        let packets = collect(socket, Duration::from_millis(400));
        let faces = packets.iter().map(|p| read(p));
        // One from the time before can still be on the way.
        let faces: Vec<_> = faces.skip_while(|f| !f.found).collect();
        // The change, three repeats and a refresh, or a little more after the idle time.
        assert!((4..=7).contains(&faces.len()), "{name}: {}", faces.len());
        assert!(faces.iter().all(|f| f.found && f.time == faces[0].time), "{name}: {faces:?}");
        let jaw = |f: &Face| f.values.iter().any(|(k, v)| k.ends_with("awOpen") && *v == 0.5);
        assert!(faces.iter().all(jaw), "{name}");
    }
}

/// A test without a tracker: after it the program must not keep the last moment of the test.
#[test]
fn a_test_before_the_first_data_ends_neutral() {
    let router = Router::new();
    let foxy = socket();
    let id = PROTOCOLS[2].1(&router, foxy.local_addr().unwrap());
    let jaw = |time| -> Vec<f64> {
        let packets = collect(&foxy, Duration::from_millis(time));
        packets.iter().filter_map(|p| read_json(p).values.get("JawOpen").copied()).collect()
    };
    assert!(jaw(100).is_empty());
    router.start_test(id, FoxyfaceOutput::JawOpen.into()).unwrap();
    assert!(jaw(300).iter().any(|v| *v > 0.5));
    router.stop_test(id).unwrap();
    assert_eq!(jaw(400).last(), Some(&0.0));
}

/// The time of the camera is in the packet, not the time of sending.
#[test]
fn the_time_of_a_frame_is_sent() {
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen]).unwrap();
    let (now, utc) = both_clocks();
    let offset = utc - now;
    // Captured half a second ago, the next one 200 ms later. The last one stays.
    const LATER: i64 = 200_000_000;
    let start = Timestamp::now().as_nanos() - 500_000_000;
    let times = [start, start + LATER];
    router.submit_at(source, Timestamp::from_nanos(times[0]), &[0.25]).unwrap();
    let sockets = PROTOCOLS.map(|p| (p.0, socket(), p.2, p.1));
    sockets.iter().for_each(|(_, s, _, connect)| _ = connect(&router, s.local_addr().unwrap()));
    // A connection that has not sent the first frame yet would take only the second one.
    sockets.iter().for_each(|(_, s, ..)| _ = s.peek(&mut [0; 65536]).unwrap());
    router.submit_at(source, Timestamp::from_nanos(times[1]), &[0.5]).unwrap();
    for (name, socket, read, _) in &sockets[1..4] {
        let packets = collect(socket, Duration::from_millis(300));
        let faces: Vec<_> = packets.iter().map(|p| read(p)).collect();
        let is_livelink = *name == "livelink";
        let unit = if is_livelink { 1 } else { 1_000_000 };
        let expected = times.map(|t| {
            let utc = t + offset;
            if is_livelink { utc.rem_euclid(86_400_000_000_000) } else { utc / 1_000_000 }
        });
        // Two clocks are compared, and this computer does it not at the same moment as the library. MeowFace and FoxyFace have
        // compared them only once, maybe in another test, and a system corrects its clock by up to 0.5 ms per second.
        let limit = if is_livelink { 3_000_000 } else { 50_000_000 };
        let near = |a: i64, b: i64| (a - b).abs() * unit < limit;
        assert!(near(faces[0].time, expected[0]), "{name}: {} {expected:?}", faces[0].time);
        // By its value: after a long pause Live Link has already repeated the first frame with a later time.
        let jaw = |(k, v): (&String, &f64)| (k.ends_with("awOpen") || k == "17") && *v == 0.5;
        let place = faces.iter().position(|f| f.values.iter().any(jaw)).unwrap();
        let (first, faces) = faces.split_at(place);
        let second = &faces[0];
        assert!(near(second.time, expected[1]), "{name}: {} {expected:?}", second.time);
        let difference = (second.time - first[0].time) * unit;
        assert!((difference - LATER).abs() <= unit, "{name}: {difference}");
        // A repeat has the time of the last frame. Only the timecode goes on.
        let last = faces.last().unwrap().time - second.time;
        assert_eq!(last > 100_000_000, is_livelink, "{name}: {last}");
        let sorted = |faces: &[Face]| faces.is_sorted_by_key(|f| f.time);
        assert!(sorted(first) && sorted(faces), "{name}");
    }
    // The next real frame keeps its time, although the repeats of Live Link went further.
    let time = Timestamp::now().as_nanos() - 50_000_000;
    router.submit_at(source, Timestamp::from_nanos(time), &[1.0]).unwrap();
    let (socket, read) = (&sockets[3].1, sockets[3].2);
    let faces = collect(socket, Duration::from_millis(300)).into_iter().map(|p| read(&p));
    let face = faces.into_iter().find(|f| f.values["17"] == 1.0).unwrap();
    let expected = (time + offset).rem_euclid(86_400_000_000_000);
    assert!((face.time - expected).abs() < 3_000_000, "{} {expected}", face.time);
}

#[test]
fn a_disabled_output_becomes_neutral_and_leaves_the_packet() {
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen, Parameter::TongueOut]).unwrap();
    router.submit(source, &[0.5, 0.75]).unwrap();
    let (foxy, live) = (socket(), socket());
    let id = PROTOCOLS[2].1(&router, foxy.local_addr().unwrap());
    let other = PROTOCOLS[3].1(&router, live.local_addr().unwrap());
    collect(&foxy, Duration::from_millis(60));
    let off = |c: ConnectionConfig, output: blendshape_router_core::OutputId| {
        c.with_disabled([output], OutputPart::Whole, DisableMode::Remove)
    };
    router.configure(id, off(graph(), FoxyfaceOutput::JawOpen.into())).unwrap();
    router.configure(other, off(graph(), LivelinkOutput::JawOpen.into())).unwrap();
    // The change, its repeats, and after 250 ms a packet without the output. No fixed time: on macOS every wait can take much longer.
    let (start, mut faces) = (Instant::now(), Vec::new());
    let jaw = |f: &Face| f.values.get("JawOpen").copied();
    while faces.last().is_none_or(|f| jaw(f).is_some()) && start.elapsed() < Duration::from_secs(3)
    {
        faces.extend(collect(&foxy, Duration::from_millis(50)).iter().map(|p| read_json(p)));
    }
    let jaw: Vec<_> = faces.iter().map(jaw).collect();
    assert!(jaw.contains(&Some(0.0)) && jaw.last() == Some(&None), "{jaw:?}");
    assert!(faces.iter().all(|f| f.values["TongueOut"] == 0.75));
    // Live Link has a place for every number.
    let last = read_livelink(collect(&live, Duration::from_millis(300)).last().unwrap());
    assert_eq!((last.values["17"], last.values["51"]), (0.0, 0.75));
}

#[test]
fn versions_of_babble() {
    let router = Router::new();
    let names = |version| {
        let socket = socket();
        let options = BabbleOptions::new().with_config(graph()).with_version(version);
        let id = connect_babble(&router, socket.local_addr().unwrap(), options).unwrap();
        let (start, count) = (Instant::now(), router.outputs(id).unwrap().len());
        let mut names = std::collections::BTreeSet::new();
        while names.len() < count && start.elapsed() < Duration::from_secs(5) {
            names.extend(
                next(&socket).into_iter().flat_map(|p| read_message(&p).values.into_keys()),
            );
        }
        // Also nothing more than that.
        let packets = collect(&socket, Duration::from_millis(100));
        names.extend(packets.iter().flat_map(|p| read_message(p).values.into_keys()));
        assert_eq!(names.len(), count);
        let has = |name: &str| names.contains(name);
        (names.len(), has("/LeftEyeLid"), has("/leftEyeLid"), has("/jawOpen"))
    };
    assert_eq!(names(BabbleVersion::Both), (72, true, true, true));
    assert_eq!(names(BabbleVersion::V1), (12, true, false, false));
    assert_eq!(names(BabbleVersion::V2), (60, false, true, true));
}

#[test]
fn wrong_settings() {
    let router = Router::new();
    let to = "127.0.0.1:9".parse().unwrap();
    let ms = Duration::from_millis;
    let foxy = |refresh, timeout| {
        FoxyfaceOptions::new().with_refresh(ms(refresh)).with_read_timeout(ms(timeout))
    };
    for options in [foxy(250, 250), foxy(250, 65_536), foxy(0, 0)] {
        let error = connect_foxyface(&router, to, options.clone()).unwrap_err();
        assert_eq!(error.code(), ErrorCode::InvalidArgument);
        assert_eq!(discover_foxyface(&router, options).unwrap_err(), error);
    }
    connect_foxyface(&router, to, foxy(250, 65_535)).unwrap();
    let options = LivelinkOptions::new().with_frame_rate((60, 0));
    let error = connect_livelink(&router, to, options).unwrap_err();
    assert_eq!(error.code(), ErrorCode::InvalidArgument);
}

// ---- Discovery.

#[test]
fn announcements_are_read() {
    let from = [192, 168, 1, 7].into();
    let found = |name: &str, ports: &[u16], facemotion3d| {
        let one =
            |port: &u16| Found { address: (from, *port).into(), name: name.into(), facemotion3d };
        ports.iter().map(one).collect::<Vec<_>>()
    };
    let foxy = |text: &str| discovery::foxyface(text.as_bytes(), from);
    assert_eq!(
        foxy(r#"{"Port":25747,"InterfaceVersion":"1.2"}"#),
        found("FoxyFace", &[25747], false)
    );
    for nothing in ["", "{}", r#"{"Port":0}"#, r#"{"Port":65536}"#, r#"{"Port":-1}"#, "[1]", "7"] {
        assert_eq!(foxy(nothing), [], "{nothing}");
    }
    let meow = |text: &str| discovery::meowface(text.as_bytes(), from);
    assert_eq!(meow(r#"{"port":12345}"#), found("MeowFace", &[12345], false));
    assert_eq!(meow(r#"{"port":"12345"}"#), found("MeowFace", &[12345], false));
    assert_eq!(meow(r#"{"port":0,"ports":7}"#), found("MeowFace", &[7], false));
    // Every port of the list except 0.
    let list = r#"{"messageType":"iOSTrackingDataRequest","sentBy":"Мой","ports":[21412,0,5]}"#;
    assert_eq!(meow(list), found("Мой", &[21412, 5], false));
    let phone = "iFacialMocap_sahuasouryya9218sauhuiayeta91555dy3719";
    assert_eq!(meow(phone), []);
    let ifacialmocap = |text: String| discovery::ifacialmocap(text.as_bytes(), from);
    assert_eq!(ifacialmocap(phone.into()), found("iFacialMocap", &[49983], false));
    let v2 = format!("{phone}|sendDataVersion=v2");
    assert_eq!(ifacialmocap(v2), found("Facemotion3D", &[49983], true));
    assert_eq!(ifacialmocap(phone.replace("Mocap_", "Mocap_UDPTCP_")), []);
}

/// A port that nobody uses now. The system could give the same one to a test in another process.
pub(crate) fn free_port() -> u16 {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let start = std::process::id() as usize * 97;
    let mut ports = (0..).map(|_| 20_000 + ((start + NEXT.fetch_add(1, SeqCst)) % 20_000) as u16);
    ports.find(|port| UdpSocket::bind(("0.0.0.0", *port)).is_ok()).unwrap()
}
/// Tells about a receiver, as its program does it.
fn announce(text: &str, port: u16) {
    socket().send_to(text.as_bytes(), ("127.0.0.1", port)).unwrap();
}
fn kinds(events: &[Event]) -> Vec<EventKind> {
    events.iter().map(|e| e.kind).collect()
}

#[test]
fn receivers_are_found() {
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen]).unwrap();
    router.submit(source, &[0.5]).unwrap();
    let port = free_port();
    let options = FoxyfaceOptions::new().with_config(graph()).with_discovery_port(port);
    discover_foxyface(&router, options.clone()).unwrap();
    // The same port for the program of FoxyFace itself, or for another router.
    let other = Router::new();
    discover_foxyface(&other, options.clone()).unwrap();
    other.shutdown();
    // The settings can be replaced.
    discover_foxyface(&router, options).unwrap();

    let receiver = socket();
    let to = receiver.local_addr().unwrap();
    let text = format!(r#"{{"Port":{},"InterfaceVersion":"1.0"}}"#, to.port());
    announce(&text, port);
    let face = read_json(&next(&receiver).unwrap());
    assert_eq!(face.values["JawOpen"], 0.5);
    let open = router.connections().unwrap();
    assert_eq!((open.len(), open[0].address, open[0].name.as_str()), (1, to, "FoxyFace"));
    assert_eq!(open[0].state, ConnectionState::Active);
    // The program goes on to tell about itself.
    (0..5).for_each(|_| announce(&text, port));
    sleep(Duration::from_millis(300));
    assert_eq!(router.connections().unwrap().len(), 1);
    assert_eq!(kinds(&router.poll_events(10)), [EventKind::Connected]);
    // Closed by the application: it stays closed while the program is heard.
    router.disconnect(open[0].id).unwrap();
    for _ in 0..5 {
        announce(&text, port);
        sleep(Duration::from_millis(100));
    }
    assert!(router.connections().unwrap().is_empty());
    // An address that is already used by hand.
    let known = socket();
    let to = known.local_addr().unwrap();
    connect_foxyface(&router, to, FoxyfaceOptions::new()).unwrap();
    announce(&format!(r#"{{"Port":{}}}"#, to.port()), port);
    sleep(Duration::from_millis(200));
    assert_eq!(router.connections().unwrap().len(), 1);

    router.stop_discovery(ProtocolId::FOXYFACE).unwrap();
    announce(&format!(r#"{{"Port":{}}}"#, free_port()), port);
    sleep(Duration::from_millis(200));
    assert_eq!(router.connections().unwrap().len(), 1);
    let start = Instant::now();
    router.shutdown();
    assert!(start.elapsed() < Duration::from_millis(500), "{:?}", start.elapsed());
}

/// One packet can have hundreds of ports, and more packets can have other ones.
#[test]
fn a_receiver_gets_at_most_30_connections() {
    let router = Router::new();
    let port = free_port();
    let options = MeowfaceOptions::new().with_config(graph()).with_discovery_port(port);
    discover_meowface(&router, options).unwrap();
    let receivers: Vec<_> = (0..80).map(|_| socket()).collect();
    let ports: Vec<_> = receivers.iter().map(|r| r.local_addr().unwrap().port()).collect();
    let open =
        || router.connections().unwrap().iter().map(|c| c.address.port()).collect::<Vec<_>>();
    announce(&json!({ "ports": ports[..40] }).to_string(), port);
    wait_for("the connections", 3, || open().len() >= 30);
    announce(&json!({ "ports": ports[40..] }).to_string(), port);
    sleep(Duration::from_millis(300));
    assert_eq!(open(), ports[..30]);
}

/// A broadcast of a program on this computer comes from its address in the network, not from `127.0.0.1`.
#[test]
fn one_program_with_two_addresses_gets_one_connection() {
    // Nothing is sent: the system only chooses the address.
    let route = UdpSocket::bind("0.0.0.0:0").unwrap();
    let own = route.connect("192.0.2.1:9").and_then(|()| route.local_addr()).map(|a| a.ip());
    let Some(own) = own.ok().filter(|ip| !ip.is_loopback() && !ip.is_unspecified()) else {
        return eprintln!("skipped: this computer has no network");
    };
    let port = free_port();
    let router = Router::new();
    discover_foxyface(&router, FoxyfaceOptions::new().with_discovery_port(port)).unwrap();
    let announce_from = |ip: std::net::IpAddr, to: u16| {
        let socket = UdpSocket::bind((ip, 0)).unwrap();
        socket.send_to(format!(r#"{{"Port":{to}}}"#).as_bytes(), (ip, port)).unwrap();
        sleep(Duration::from_millis(200));
    };
    let local = std::net::Ipv4Addr::LOCALHOST.into();
    let addresses =
        || -> Vec<SocketAddr> { router.connections().unwrap().iter().map(|c| c.address).collect() };
    // Connected by hand with one address, heard from the other one.
    for (by_hand, heard) in [(local, own), (own, local)] {
        let to = SocketAddr::new(by_hand, free_port());
        let id = connect_foxyface(&router, to, FoxyfaceOptions::new()).unwrap();
        announce_from(heard, to.port());
        assert_eq!(addresses(), [to]);
        router.disconnect(id).unwrap();
    }
    // Found with both addresses. The local one works also after a change of the network.
    let to = free_port();
    announce_from(own, to);
    announce_from(local, to);
    assert_eq!(addresses(), [SocketAddr::new(local, to)]);
    // Closed by the application: the other address does not open it again.
    router.disconnect(router.connections().unwrap()[0].id).unwrap();
    announce_from(own, to);
    announce_from(local, to);
    assert!(addresses().is_empty());
}

/// The discovery must not open a connection again that the application has opened by its address and closed.
#[test]
fn a_connection_by_address_stays_closed() {
    // While a program gets a face, it does not tell about itself: then it is heard only after the end.
    for heard_before in [true, false] {
        let router = Router::new();
        let port = free_port();
        let options = FoxyfaceOptions::new().with_discovery_port(port);
        discover_foxyface(&router, options.clone()).unwrap();
        let to = SocketAddr::from(([127, 0, 0, 1], free_port()));
        let id = connect_foxyface(&router, to, FoxyfaceOptions::new()).unwrap();
        let text = format!(r#"{{"Port":{}}}"#, to.port());
        if heard_before {
            announce(&text, port);
        }
        sleep(Duration::from_millis(300));
        assert_eq!(router.connections().unwrap().len(), 1);
        router.disconnect(id).unwrap();
        for _ in 0..5 {
            announce(&text, port);
            sleep(Duration::from_millis(100));
        }
        assert!(router.connections().unwrap().is_empty(), "heard before: {heard_before}");
        // Only a new discovery opens it.
        discover_foxyface(&router, options).unwrap();
        announce(&text, port);
        wait_for("the connection", 2, || router.connections().unwrap().len() == 1);
    }
}

#[test]
fn the_filter_decides() {
    let router = Router::new();
    let port = free_port();
    let ports: Vec<_> = (0..4).map(|_| free_port()).collect();
    let (denied, slow, broken) = (ports[0], ports[1], ports[2]);
    let asked = Arc::new(AtomicUsize::new(0));
    let count = asked.clone();
    router
        .set_connection_filter(move |request| {
            count.fetch_add(1, SeqCst);
            assert!(request.this_computer && request.name == "MeowFace");
            assert_eq!(request.protocol, ProtocolId::MEOWFACE);
            match request.address.port() {
                p if p == denied => Ok(Decision::Deny),
                p if p == slow => {
                    sleep(Duration::from_millis(2500));
                    Ok(Decision::Allow)
                }
                p if p == broken => panic!("a mistake of the application"),
                _ => Ok(Decision::Allow),
            }
        })
        .unwrap();
    discover_meowface(&router, MeowfaceOptions::new().with_discovery_port(port)).unwrap();
    for ports in [vec![denied, broken], vec![ports[3], denied], vec![slow]] {
        announce(&json!({ "ports": ports }).to_string(), port);
        sleep(Duration::from_millis(100));
    }
    let start = Instant::now();
    while asked.load(SeqCst) != 4 {
        assert!(
            start.elapsed() < Duration::from_secs(1),
            "asked {} {ports:?} {port} {:?}",
            asked.load(SeqCst),
            router.poll_events(10)
        );
        sleep(Duration::from_millis(5));
    }
    let open =
        || router.connections().unwrap().iter().map(|c| c.address.port()).collect::<Vec<_>>();
    assert_eq!(open(), [ports[3]]);
    sleep(Duration::from_millis(2700));
    // The late answer changes nothing.
    assert_eq!((open(), asked.load(SeqCst)), (vec![ports[3]], 4));
    let events = router.poll_events(10);
    use EventKind::*;
    assert_eq!(kinds(&events), [Denied, Failed, Connected, Failed], "{events:?}");
    assert!(events[3].message.contains("no answer") && events[3].name == "MeowFace");
}

#[test]
fn ifacialmocap_needs_its_port_alone() {
    let router = Router::new();
    let receiver = UdpSocket::bind("0.0.0.0:0").unwrap();
    let port = receiver.local_addr().unwrap().port();
    let options = IfacialmocapOptions::new().with_discovery_port(port);
    let error = discover_ifacialmocap(&router, options.clone()).unwrap_err();
    assert!(error.code() == ErrorCode::Network && error.message().contains("maybe the receiver"));
    drop(receiver);
    discover_ifacialmocap(&router, options).unwrap();
    // The data goes to the fixed port, there may be nobody.
    let text = "iFacialMocap_sahuasouryya9218sauhuiayeta91555dy3719";
    announce(text, port);
    wait_for("the connection", 2, || !router.connections().unwrap().is_empty());
    let open = &router.connections().unwrap()[0];
    assert_eq!((open.address.port(), open.name.as_str()), (49983, "iFacialMocap"));
}

/// A receiver can ask again for the other variant.
#[test]
fn the_variant_of_facemotion3d() {
    let router = Router::new();
    let receiver = socket();
    let to = receiver.local_addr().unwrap();
    let (switch, common) = (Arc::new(AtomicBool::new(false)), Common::new(20));
    open_ifacialmocap(&router.internal_handle(), to, "", switch.clone(), &common).unwrap();
    // Not in a fixed time: macOS lets the timers of a program that it finds unimportant, as on GitHub, wait up to 75 ms longer.
    let wait_for_sign = |sign| {
        let has = |packet| String::from_utf8(packet).unwrap().contains(sign);
        wait_for(sign, 5, || next(&receiver).is_some_and(has));
    };
    wait_for_sign("jawOpen-0|");
    switch.store(true, SeqCst);
    wait_for_sign("jawOpen&0|");
    // The way for a discovery that finds the connection already open.
    let id = router.connections().unwrap()[0].id;
    let same = router.internal_handle().extension::<AtomicBool>(id).unwrap();
    assert!(Arc::ptr_eq(&same, &switch));
}

/// A connection keeps its switch when the discovery starts again, and the one by address has it too.
#[test]
fn a_new_discovery_can_change_the_variant() {
    for by_address in [false, true] {
        let router = Router::new();
        let port = free_port();
        let options = IfacialmocapOptions::new().with_discovery_port(port);
        let text = "iFacialMocap_sahuasouryya9218sauhuiayeta91555dy3719";
        let v2 = format!("{text}|sendDataVersion=v2");
        if by_address {
            connect_ifacialmocap(&router, ([127, 0, 0, 1], 49983).into(), options.clone()).unwrap();
        } else {
            discover_ifacialmocap(&router, options.clone()).unwrap();
            announce(&v2, port);
        }
        wait_for("the connection", 2, || !router.connections().unwrap().is_empty());
        discover_ifacialmocap(&router, options).unwrap();
        let id = router.connections().unwrap()[0].id;
        let switch = router.internal_handle().extension::<AtomicBool>(id).unwrap();
        assert!(switch.load(SeqCst));
        for (text, facemotion3d) in [(text, false), (&v2, true), (text, false)] {
            wait_for("the other variant", 2, || {
                announce(text, port);
                sleep(Duration::from_millis(20));
                switch.load(SeqCst) == facemotion3d
            });
        }
        assert_eq!(router.connections().unwrap().len(), 1);
    }
}

/// From `submit` to the received packet, all protocols at the same time.
#[test]
#[ignore = "a measurement, run with --release"]
fn latency() {
    let router = Router::new();
    let shapes = &Parameter::ALL[..98];
    let source = router.add_source(shapes).unwrap();
    let (sender, times) = std::sync::mpsc::channel();
    let start = Instant::now();
    for (name, connect, _) in PROTOCOLS {
        let (socket, sender) = (socket(), sender.clone());
        connect(&router, socket.local_addr().unwrap());
        std::thread::spawn(move || {
            while next(&socket).is_some() {
                let _ = sender.send((name, start.elapsed()));
            }
        });
    }
    drop(sender);
    sleep(Duration::from_millis(200));
    let mut random = Random(1);
    let mut results: BTreeMap<_, Vec<_>> = BTreeMap::new();
    for _ in 0..400 {
        times.try_iter().for_each(drop);
        let face: Vec<f32> = shapes.iter().map(|_| random.next() as f32).collect();
        let submitted = start.elapsed();
        router.submit(source, &face).unwrap();
        sleep(Duration::from_millis(16));
        let mut first = BTreeMap::new();
        times.try_iter().for_each(|(name, time)| _ = first.entry(name).or_insert(time));
        first.into_iter().for_each(|(n, t)| results.entry(n).or_default().push(t - submitted));
    }
    for (name, mut times) in results {
        times.sort();
        println!(
            "{name:14} p50 {:?}, p99 {:?}",
            times[times.len() / 2],
            times[times.len() * 99 / 100]
        );
    }
}
