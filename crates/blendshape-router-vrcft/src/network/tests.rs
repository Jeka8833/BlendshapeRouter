//! The network part against a game that is not real. It proves nothing about VRChat itself.
use super::watch::Network;
use super::*;
use blendshape_router_core::{
    ConnectionState, Decision, DisableMode, Event, EventKind, OutputPart, Parameter, SolverMode,
};
use serde_json::json;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::thread::sleep;
use std::time::Instant;
use vrchat_osc::rosc;

#[path = "../../testing/game.rs"]
mod game;
use game::FakeGame;

fn wait_for(what: &str, seconds: u64, condition: impl Fn() -> bool) {
    let start = Instant::now();
    while !condition() {
        assert!(start.elapsed() < Duration::from_secs(seconds), "waited too long: {what}");
        sleep(Duration::from_millis(5));
    }
}
fn graph() -> VrchatOptions {
    let config = ConnectionConfig::new().with_mode(SolverMode::Graph);
    VrchatOptions::new().with_config(config).with_avatar_poll(Duration::from_millis(50))
}
/// A router with a face and a connection to the game.
fn connected(game: &FakeGame) -> (Router, ConnectionId) {
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen, Parameter::JawRight]).unwrap();
    router.submit(source, &[0.5, 0.25]).unwrap();
    let id = connect_vrchat(&router, game.osc, Some(game.http), graph()).unwrap();
    (router, id)
}
fn read(router: &Router, id: ConnectionId, name: &str, limit: u64) -> Result<OscReadResult> {
    let address =
        if name.starts_with('/') { name.into() } else { format!("/avatar/parameters/{name}") };
    let future = osc_read(router, id, &address, Duration::from_millis(limit));
    tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(future)
}

/// The list of avatars that the application has asked for must not grow for ever.
#[test]
fn wanted_avatars_are_forgotten() {
    let game = Game::default();
    let change = |id: &str| game.write(vec![Vec::new()], Some(id));
    // An application can write the same avatar many times per second, for hours.
    for _ in 0..500 {
        change("avtr_1").unwrap();
    }
    assert_eq!(lock(&game.wanted).len(), 1);
    // All of these are replaced, but only the first ones long ago.
    let ago = |seconds| Instant::now().checked_sub(Duration::from_secs(seconds)).unwrap();
    *lock(&game.wanted) = [30, 20, 10, 3, 2].map(|s| (s.to_string(), ago(s))).into();
    change("avtr_2").unwrap();
    let left: Vec<_> = lock(&game.wanted).iter().map(|w| w.0.clone()).collect();
    assert_eq!(left, ["10", "3", "2", "avtr_2"]);
    assert!(game.wanted("10").is_some() && game.wanted("20").is_none());
    // What does not fit into the queue is not sent, so nobody waits for it.
    let many = vec![Vec::new(); MAXIMUM_WRITES];
    assert_eq!(game.write(many, Some("avtr_3")).unwrap_err().code(), ErrorCode::QueueFull);
    assert_eq!(game.wanted("avtr_3"), None);
}

#[test]
fn a_face_gets_to_the_avatar() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen", "Лицо тут/v2/JawX"]);
    game.add("v2/JawOpen1", "T", 3, json!([false]));
    game.add("v2/JawOpen2", "T", 3, json!([false]));
    game.add("v2/MouthClosed", "f", 1, json!([0.0]));
    let (router, id) = connected(&game);
    wait_for("the values", 3, || game.is("v2/JawOpen", 0.5) && game.is("Лицо тут/v2/JawX", 0.25));
    // Bits of 0.5 with two bits: 2 = "10".
    assert_eq!(game.last("v2/JawOpen1"), Some(rosc::OscType::Bool(false)));
    assert_eq!(game.last("v2/JawOpen2"), Some(rosc::OscType::Bool(true)));
    // It cannot be written.
    assert_eq!(game.last("v2/MouthClosed"), None);
    let info = &router.connections().unwrap()[0];
    assert_eq!((info.avatar_id.as_deref(), info.state), (Some("avtr_1"), ConnectionState::Active));
    // Everything is repeated within a second.
    game.clear();
    sleep(Duration::from_millis(1100));
    assert!(game.is("v2/JawOpen", 0.5) && game.is("Лицо тут/v2/JawX", 0.25));
    assert_eq!(router.outputs(id).unwrap().len(), 2);
    router.shutdown();
}

#[test]
fn the_avatar_changes() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let (router, id) = connected(&game);
    let requests = Arc::new(Mutex::new(Vec::new()));
    let copy = requests.clone();
    let config = |request: &blendshape_router_core::AvatarRequest| {
        let config = ConnectionConfig::new().with_mode(SolverMode::Graph);
        if request.avatar_id == "avtr_2" {
            config.with_disabled([VrchatOutput::V2JawX], OutputPart::Whole, DisableMode::Remove)
        } else {
            config
        }
    };
    router
        .set_avatar_configurator(move |request| {
            lock(&copy).push((request.avatar_id.clone(), request.outputs.len()));
            Ok(config(request))
        })
        .unwrap();
    wait_for("the first avatar", 3, || game.is("v2/JawOpen", 0.5));
    // Not an ID of VRChat, and the parameters come a little later.
    game.wear("avtr_2", &["JawOpen"]);
    sleep(Duration::from_millis(80));
    game.wear("avtr_2", &["JawOpen", "v2/JawX"]);
    wait_for("the second avatar", 3, || {
        game.is("JawOpen", 0.5) && router.outputs(id).unwrap().len() == 1
    });
    wait_for("all parameters", 3, || lock(&requests).last().is_some_and(|r| r.1 == 2));
    sleep(Duration::from_millis(100));
    game.clear();
    sleep(Duration::from_millis(1100));
    assert!(
        game.last("v2/JawOpen").is_none()
            && game.last("v2/JawX").is_none()
            && game.is("JawOpen", 0.5)
    );
    game.wear("cvr-7", &["v2/JawX"]);
    wait_for("the third avatar", 3, || game.is("v2/JawX", 0.25));
    // No avatar at all.
    lock(&game.nodes).clear();
    wait_for("no avatar", 3, || router.connections().unwrap()[0].avatar_id.is_none());
    let names: Vec<_> = router.poll_events(100).into_iter().filter_map(|e| e.avatar_id).collect();
    assert_eq!(
        (names.first().map(String::as_str), names.last().map(String::as_str)),
        (Some("avtr_1"), Some("cvr-7"))
    );
}

/// VRChat shows the ID that was written at once, but the avatar comes later or, after a refusal, never.
#[test]
fn an_avatar_that_is_asked_for_is_not_yet_worn() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let (router, id) = connected(&game);
    wait_for("the first avatar", 3, || game.is("v2/JawOpen", 0.5));
    let ask = |avatar: &str| {
        let values = vec![OscValue::Text(avatar.into())];
        osc_write(&router, id, &[OscWrite { address: "/avatar/change".into(), values }]).unwrap();
        let shown = json!([avatar]);
        wait_for("the ID", 3, || lock(&game.nodes)[0].3 == shown);
    };
    let changes = || {
        let events = router.poll_events(100);
        let changes = events.into_iter().filter(|e| e.kind == EventKind::AvatarChanged);
        changes.filter_map(|e| e.avatar_id).collect::<Vec<_>>()
    };
    let worn = || router.connections().unwrap()[0].avatar_id.clone();
    assert_eq!(changes(), ["avtr_1"]);

    // Refused: no event, and the old avatar goes on.
    ask("avtr_no");
    sleep(Duration::from_millis(1500));
    assert_eq!((changes(), worn().as_deref()), (vec![], Some("avtr_1")));
    game.clear();
    wait_for("the old avatar", 3, || game.is("v2/JawOpen", 0.5));

    // The next one is asked for, but the game still shows the refused one for a moment.
    game.busy.store(true, SeqCst);
    let values = vec![OscValue::Text("avtr_2".into())];
    osc_write(&router, id, &[OscWrite { address: "/avatar/change".into(), values }]).unwrap();
    sleep(Duration::from_millis(500));
    assert_eq!((changes(), worn().as_deref()), (vec![], Some("avtr_1")));
    game.busy.store(false, SeqCst);

    // Loading takes longer than all the usual checks after a change.
    ask("avtr_2");
    sleep(Duration::from_millis(3000));
    assert_eq!((changes(), worn().as_deref()), (vec![], Some("avtr_1")));
    game.wear("avtr_2", &["v2/JawX"]);
    wait_for("the second avatar", 3, || game.is("v2/JawX", 0.25));
    assert_eq!((changes(), worn().as_deref()), (vec!["avtr_2".into()], Some("avtr_2")));

    // The same parameters and the same name: only the moment without an avatar shows the change.
    ask("avtr_3");
    sleep(Duration::from_millis(300));
    assert_eq!(changes(), [""; 0]);
    let nodes = std::mem::take(&mut *lock(&game.nodes));
    sleep(Duration::from_millis(380));
    *lock(&game.nodes) = nodes;
    wait_for("the third avatar", 3, || worn().as_deref() == Some("avtr_3"));
    assert_eq!(changes(), ["avtr_3"]);

    // By the menu of the game, without a question from us, also to an equal avatar.
    game.wear("avtr_4", &["v2/JawX"]);
    wait_for("the fourth avatar", 3, || worn().as_deref() == Some("avtr_4"));
}

/// Another program has written the ID, and the addresses change much later.
#[test]
fn late_addresses_are_found() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let (_router, _) = connected(&game);
    wait_for("the first avatar", 3, || game.is("v2/JawOpen", 0.5));
    lock(&game.nodes)[0].3 = json!(["avtr_2"]);
    sleep(Duration::from_millis(11_000));
    game.add("v2/JawX", "f", 3, json!([0.0]));
    wait_for("the new address", 6, || game.is("v2/JawX", 0.25));
}

/// Measured in the real game: pitch (+ is down) and yaw (+ is right) of the left eye, then of the right one.
#[test]
fn the_native_look_is_pitch_and_yaw() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let address = "/tracking/eye/LeftRightPitchYaw";
    lock(&game.nodes).push((address.into(), "ffff", 2, json!(null)));
    let (router, _) = connected(&game);
    use Parameter::*;
    let eyes = [EyeLookUpLeft, EyeLookDownLeft, EyeLookOutRight, EyeLookInRight];
    let source = router.add_source(&eyes).unwrap();
    let sent = |expected: [f32; 4]| {
        let all = lock(&game.received);
        let Some(last) = all.iter().rev().find(|r| r.0 == address) else { return false };
        let near = |(got, want): (&rosc::OscType, f32)| matches!(got, rosc::OscType::Float(v) if (v - want).abs() < 0.01);
        last.1.len() == 4 && last.1.iter().zip(expected).all(near)
    };
    // 1 is 30 degrees.
    router.submit(source, &[1.0, 0.0, 1.0, 0.0]).unwrap();
    wait_for("the left eye up, the right one to the right", 3, || sent([-30.0, 0.0, 0.0, 30.0]));
    router.submit(source, &[0.0, 1.0, 0.0, 1.0]).unwrap();
    wait_for("the left eye down, the right one to the left", 3, || sent([30.0, 0.0, 0.0, -30.0]));
}

/// VRChat takes the middle of both eyes, so they must go round together. Opposite ones only squint.
#[test]
fn the_test_of_the_native_look_moves_both_eyes_together() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let address = "/tracking/eye/LeftRightPitchYaw";
    lock(&game.nodes).push((address.into(), "ffff", 2, json!(null)));
    // Without any data of a tracker.
    let router = Router::new();
    let id = connect_vrchat(&router, game.osc, Some(game.http), graph()).unwrap();
    wait_for("the avatar", 3, || router.outputs(id).is_ok_and(|outputs| outputs.len() == 2));
    let looks = || -> Vec<[f32; 4]> {
        let number = |value: &rosc::OscType| match value {
            rosc::OscType::Float(v) => *v,
            other => panic!("not a float: {other:?}"),
        };
        let all = lock(&game.received);
        let found = all.iter().filter(|r| r.0 == address);
        found.map(|r| r.1.iter().map(number).collect::<Vec<_>>().try_into().unwrap()).collect()
    };
    assert_eq!(looks(), [[0.0; 4]; 0]);

    router.start_test(id, VrchatOutput::NativeLeftRightPitchYaw.into()).unwrap();
    let reached = |k: usize, end: f32| looks().iter().any(|look| look[k] * end >= 14.0);
    // One turn takes a second.
    wait_for("the whole circle", 5, || (0..4).all(|k| reached(k, 1.0) && reached(k, -1.0)));
    let tested = looks();
    router.stop_test(id).unwrap();
    for look in &tested {
        let [left_pitch, left_yaw, right_pitch, right_yaw] = *look;
        assert_eq!([left_pitch, left_yaw], [right_pitch, right_yaw], "both eyes: {look:?}");
        assert!((left_pitch.hypot(left_yaw) - 15.0).abs() < 0.01, "the circle: {look:?}");
    }
    wait_for("the eyes look straight", 3, || looks().last() == Some(&[0.0; 4]));
}

/// VRChat blinks and looks around by itself after 10 s without data, for the eyelids and the look apart. Zeros of
/// a tracker without eyes would stop that for ever.
#[test]
fn without_eyes_the_native_eyes_get_nothing() {
    const LIDS: &str = "/tracking/eye/EyesClosedAmount";
    const LOOK: &str = "/tracking/eye/LeftRightPitchYaw";
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    lock(&game.nodes).push((LIDS.into(), "f", 2, json!(null)));
    lock(&game.nodes).push((LOOK.into(), "ffff", 2, json!(null)));
    let (router, id) = connected(&game);
    let count = |address: &str| lock(&game.received).iter().filter(|r| r.0 == address).count();
    // Longer than the refresh of all values.
    let after_a_second = || {
        game.clear();
        sleep(Duration::from_millis(1300));
        assert!(game.is("v2/JawOpen", 0.5));
        [count(LIDS) > 0, count(LOOK) > 0]
    };
    wait_for("the face", 3, || game.is("v2/JawOpen", 0.5));
    assert_eq!([count(LIDS), count(LOOK)], [0, 0]);
    assert_eq!(after_a_second(), [false, false]);
    assert_eq!(router.outputs(id).unwrap().len(), 3);
    // The eyelids alone, then also the look of one eye.
    let lids = router.add_source(&[Parameter::EyeClosedLeft]).unwrap();
    router.submit(lids, &[1.0]).unwrap();
    assert_eq!(after_a_second(), [true, false]);
    let look = router.add_source(&[Parameter::EyeLookUpLeft]).unwrap();
    router.submit(look, &[1.0]).unwrap();
    assert_eq!(after_a_second(), [true, true]);
    // The device is lost: the eyes open, then VRChat takes over.
    router.clear(&[Parameter::EyeClosedLeft, Parameter::EyeLookUpLeft]).unwrap();
    let is_open = || {
        let all = lock(&game.received);
        let last = all.iter().rev().find(|r| r.0 == LIDS).map(|r| r.1[0].clone());
        last == Some(rosc::OscType::Float(0.0))
    };
    wait_for("open eyes", 3, is_open);
    sleep(Duration::from_millis(200));
    assert_eq!(after_a_second(), [false, false]);
}

/// The face tracking of VRChat itself, if the avatar has it.
#[test]
fn an_avatar_with_the_native_face() {
    let game = FakeGame::new();
    let wear = |full: bool| {
        game.wear("avtr_1", &["v2/JawOpen"]);
        let mut nodes = lock(&game.nodes);
        nodes.push(("/avatar/avatarfullfacetracking".into(), "T", 1, json!([full])));
        nodes.push(("/tracking/face/v1".into(), "b", 2, json!(null)));
        nodes.push(("/tracking/eye/EyesClosedAmount".into(), "f", 2, json!(null)));
    };
    wear(false);
    let (router, id) = connected(&game);
    let lids = router.add_source(&[Parameter::EyeClosedLeft, Parameter::EyeClosedRight]).unwrap();
    router.submit(lids, &[0.0, 0.0]).unwrap();
    let sent = |address: &str| {
        let all = lock(&game.received);
        all.iter().rev().find(|r| r.0 == address).map(|r| r.1[0].clone())
    };
    let (face, eyes) = ("/tracking/face/v1", "/tracking/eye/EyesClosedAmount");
    wait_for("the eyes", 3, || sent(eyes).is_some() && game.is("v2/JawOpen", 0.5));
    assert!(sent(face).is_none() && router.outputs(id).unwrap().len() == 2);

    game.clear();
    wear(true);
    // JawOpen 0.5 and JawRight 0.25.
    let mut bytes = vec![0_u8; 102];
    (bytes[36], bytes[37]) = (128, 64);
    wait_for("the face", 3, || sent(face) == Some(rosc::OscType::Blob(bytes.clone())));
    assert_eq!(router.outputs(id).unwrap().len(), 103);
    let list = osc_nodes(&router, id).unwrap();
    assert_eq!(list.iter().find(|n| n.address == face).unwrap().types, [OscType::Blob]);
    game.clear();
    sleep(Duration::from_millis(1100));
    assert!(sent(eyes).is_none(), "VRChat would prefer it to the look of the face");
    assert!(sent(face).is_some(), "without repeats VRChat stops the tracking");

    // One key can be disabled and tested like every other output.
    let jaw = VrchatOutput::NativeFaceJawRight;
    let config = router.config(id).unwrap();
    router
        .configure(id, config.with_disabled([jaw], OutputPart::Whole, DisableMode::Remove))
        .unwrap();
    bytes[37] = 0;
    wait_for("the disabled key", 3, || sent(face) == Some(rosc::OscType::Blob(bytes.clone())));
    router.start_test(id, VrchatOutput::NativeFaceTongueUp.into()).unwrap();
    let tested = || match sent(face) {
        // The mouth opens, so that the tongue can be seen.
        Some(rosc::OscType::Blob(b)) => b[36] == 255 && b[86] == 255 && b[87] > 200 && b[37] == 0,
        _ => false,
    };
    wait_for("the test", 3, tested);
}

/// One value for both eyes: off by itself, on by hand.
#[test]
fn the_value_for_both_eyes_can_be_switched_on() {
    const CLOSED: &str = "/tracking/eye/EyesClosedAmount";
    let game = FakeGame::new();
    let wear = |avatar: &str, floats: &[&str]| {
        game.wear(avatar, floats);
        lock(&game.nodes).push((CLOSED.into(), "f", 3, json!([0.0])));
    };
    let sent = || {
        let all = lock(&game.received);
        all.iter().rev().find(|r| r.0 == CLOSED).map(|r| r.1[0].clone())
    };
    let is = |value: f32| sent() == Some(rosc::OscType::Float(value));
    wear("avtr_1", &["v2/EyeLidLeft", "v2/EyeLidRight"]);
    let router = Router::new();
    let source = router.add_source(&[Parameter::EyeClosedLeft, Parameter::EyeClosedRight]).unwrap();
    router.submit(source, &[1.0, 1.0]).unwrap();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let copy = asked.clone();
    router
        .set_avatar_configurator(move |request| {
            lock(&copy).push(request.outputs.len());
            Ok(ConnectionConfig::new().with_mode(SolverMode::Graph))
        })
        .unwrap();
    let id = connect_vrchat(&router, game.osc, Some(game.http), graph()).unwrap();
    wait_for("the eyelids", 3, || game.is("v2/EyeLidLeft", 0.0) && game.is("v2/EyeLidRight", 0.0));
    sleep(Duration::from_millis(1100));
    assert_eq!(sent(), None);
    // The application sees all three, but only two are sent.
    assert_eq!((lock(&asked)[0], router.outputs(id).unwrap().len()), (3, 2));
    // The address is free for the application.
    let write = OscWrite { address: CLOSED.into(), values: vec![OscValue::Float32(0.25)] };
    osc_write(&router, id, std::slice::from_ref(&write)).unwrap();
    wait_for("the own value", 3, || is(0.25));

    let amount = VrchatOutput::NativeEyesClosedAmount;
    let config = router.config(id).unwrap();
    router.configure(id, config.clone().with_enabled([amount])).unwrap();
    wait_for("the value of the face", 3, || is(1.0));
    assert_eq!(router.outputs(id).unwrap().len(), 3);
    assert_eq!(osc_write(&router, id, &[write]).unwrap_err().code(), ErrorCode::AddressInUse);
    // Back to the automatic way: the eyes must not stay closed.
    router.configure(id, config).unwrap();
    wait_for("the neutral value", 3, || is(0.0));
    // A test shows it at any time.
    router.start_test(id, amount.into()).unwrap();
    wait_for("the test", 5, || matches!(sent(), Some(rosc::OscType::Float(v)) if v > 0.5));
    router.stop_test(id).unwrap();
    wait_for("the neutral value", 3, || is(0.0));

    game.clear();
    wear("avtr_2", &["v2/EyeLidLeft"]);
    wait_for("an avatar without the right eyelid", 3, || is(1.0));
}

/// A known address stays. The game can be started later or again.
#[test]
fn a_known_game_can_stop_and_come_back() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    game.stopped.store(true, SeqCst);
    let (router, id) = connected(&game);
    let failed = |events: Vec<Event>| events.iter().filter(|e| e.kind == EventKind::Failed).count();
    wait_for("the error", 9, || {
        router.connections().unwrap().len() == 1 && failed(router.poll_events(99)) == 1
    });
    game.stopped.store(false, SeqCst);
    wait_for("the game", 3, || game.is("v2/JawOpen", 0.5));
    game.stopped.store(true, SeqCst);
    game.clear();
    wait_for("the loss", 9, || {
        router.connections().unwrap()[0].state == ConnectionState::Preparing
    });
    assert_eq!(failed(router.poll_events(99)), 1);
    game.stopped.store(false, SeqCst);
    wait_for("the game again", 3, || game.is("v2/JawOpen", 0.5));
    router.disconnect(id).unwrap();
    assert_eq!(read(&router, id, "v2/JawOpen", 100).unwrap_err().code(), ErrorCode::NotFound);
}

#[test]
fn any_address_can_be_written() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen", "v2/JawX"]);
    game.add("Hat", "T", 3, json!([false]));
    game.add("Mode", "i", 3, json!([1]));
    game.add("Имя с пробелом", "f", 3, json!([0.0]));
    game.add("Speed", "f", 1, json!([0.0]));
    let (router, id) = connected(&game);
    wait_for("the list", 3, || osc_nodes(&router, id).unwrap().len() == 8);
    wait_for("the face", 3, || game.is("v2/JawOpen", 0.5));
    let write = |name: &str, value: OscValue| {
        let address =
            if name.starts_with('/') { name.into() } else { format!("/avatar/parameters/{name}") };
        OscWrite { address, values: vec![value] }
    };
    use OscValue::*;

    // In order, while the face is sent.
    game.clear();
    let source = router.add_source(&[Parameter::MouthClosed]).unwrap();
    for k in 0..50 {
        router.submit(source, &[k as f32 / 50.0]).unwrap();
        osc_write(&router, id, &[write("Mode", Int32(k)), write("Hat", Bool(k % 2 == 0))]).unwrap();
        sleep(Duration::from_millis(1));
    }
    let modes = || {
        let all = lock(&game.received);
        let modes = all.iter().filter(|r| r.0.ends_with("/Mode")).map(|r| r.1[0].clone());
        modes.collect::<Vec<_>>()
    };
    wait_for("all messages", 3, || modes().len() == 50);
    assert_eq!(modes(), (0..50).map(rosc::OscType::Int).collect::<Vec<_>>());
    osc_write(
        &router,
        id,
        &[write("/avatar/change", Text("avtr_2".into())), write("Имя с пробелом", Float32(0.75))],
    )
    .unwrap();
    wait_for("the name", 3, || game.is("Имя с пробелом", 0.75));

    let code = |w: OscWrite| osc_write(&router, id, &[w]).unwrap_err().code();
    assert_eq!(code(write("Hat", Int32(1))), ErrorCode::AddressMismatch);
    assert_eq!(code(write("Nothing", Int32(1))), ErrorCode::AddressMismatch);
    assert_eq!(code(write("Speed", Float32(1.0))), ErrorCode::AddressMismatch);
    assert_eq!(
        code(OscWrite { address: "/avatar/parameters/Hat".into(), values: vec![] }),
        ErrorCode::AddressMismatch
    );
    assert_eq!(code(write("v2/JawX", Float32(1.0))), ErrorCode::AddressInUse);
    // One wrong message: nothing is sent.
    game.clear();
    assert!(osc_write(&router, id, &[write("Hat", Bool(true)), write("Hat", Int32(1))]).is_err());
    // Without the check, but the face still has its address.
    osc_write_unchecked(&router, id, &[write("Nothing", Int32(5))]).unwrap();
    wait_for("the unknown address", 3, || game.last("Nothing").is_some());
    assert_eq!(game.last("Hat"), None);
    let used = osc_write_unchecked(&router, id, &[write("v2/JawX", Float32(1.0))]);
    assert_eq!(used.unwrap_err().code(), ErrorCode::AddressInUse);

    // After the output is disabled, the address belongs to the application at once.
    let config = router.config(id).unwrap().with_disabled(
        [VrchatOutput::V2JawX],
        OutputPart::Whole,
        DisableMode::Remove,
    );
    router.configure(id, config.clone()).unwrap();
    osc_write(&router, id, &[write("v2/JawX", Float32(0.9))]).unwrap();
    wait_for("the own value", 3, || game.is("v2/JawX", 0.9));
    sleep(Duration::from_millis(1200));
    assert!(game.is("v2/JawX", 0.9), "it was overwritten: {:?}", game.last("v2/JawX"));
    router.configure(id, config.with_enabled([VrchatOutput::V2JawX])).unwrap();
    wait_for("the face again", 3, || game.is("v2/JawX", 0.25));
    let many = vec![write("Mode", Int32(1)); 1025];
    assert_eq!(osc_write(&router, id, &many).unwrap_err().code(), ErrorCode::QueueFull);
}

#[test]
fn any_address_can_be_read() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    game.add("Имя с пробелом", "f", 3, json!([0.5]));
    game.add("Empty", "f", 3, json!([{}]));
    let (router, id) = connected(&game);
    wait_for("the list", 3, || osc_nodes(&router, id).unwrap().len() == 5);
    let values = |values| Ok(OscReadResult::Values(values));
    assert_eq!(read(&router, id, "Имя с пробелом", 1000), values(vec![OscValue::Float32(0.5)]));
    assert_eq!(
        read(&router, id, "/avatar/change", 1000),
        values(vec![OscValue::Text("avtr_1".into())])
    );
    assert_eq!(read(&router, id, "Nothing", 1000), Ok(OscReadResult::NoAddress));
    assert_eq!(read(&router, id, "Empty", 1000), Ok(OscReadResult::NoValue));
    // ChilloutVR takes the path as it is.
    game.raw_paths.store(true, SeqCst);
    assert_eq!(read(&router, id, "Имя с пробелом", 1000), values(vec![OscValue::Float32(0.5)]));
    assert_eq!(read(&router, id, "Нет такого", 1000), Ok(OscReadResult::NoAddress));
    game.raw_paths.store(false, SeqCst);
    // The list gets the fresh value.
    lock(&game.nodes).iter_mut().find(|n| n.0.ends_with("пробелом")).unwrap().3 = json!([0.625]);
    assert_eq!(read(&router, id, "Имя с пробелом", 1000), values(vec![OscValue::Float32(0.625)]));
    let nodes = osc_nodes(&router, id).unwrap();
    assert!(nodes.iter().any(|n| n.values == [OscValue::Float32(0.625)]));

    game.silent.store(true, SeqCst);
    let start = Instant::now();
    assert_eq!(read(&router, id, "v2/JawOpen", 200), Ok(OscReadResult::NoConnection));
    assert!((200..400).contains(&start.elapsed().as_millis()));
    // A shutdown does not wait for the answer.
    let future = osc_read(&router, id, "/x", Duration::from_secs(60));
    let start = Instant::now();
    router.shutdown();
    assert!(start.elapsed() < Duration::from_millis(500));
    let ended = tokio::runtime::Builder::new_current_thread().build().unwrap().block_on(future);
    assert_eq!(ended.unwrap_err().code(), ErrorCode::Closed);
}

#[test]
fn a_connection_without_oscquery_only_writes() {
    let game = FakeGame::new();
    let router = Router::new();
    let id = connect_vrchat(&router, game.osc, None, graph()).unwrap();
    let write = OscWrite { address: "/input/Jump".into(), values: vec![OscValue::Int32(1)] };
    assert_eq!(
        osc_write(&router, id, std::slice::from_ref(&write)).unwrap_err().code(),
        ErrorCode::AddressMismatch
    );
    osc_write_unchecked(&router, id, &[write]).unwrap();
    // Nothing else is sent to a new receiver.
    wait_for("the message", 3, || !lock(&game.received).is_empty());
    let first = ("/input/Jump".to_string(), vec![rosc::OscType::Int(1)]);
    assert_eq!(*lock(&game.received), [first]);
    assert_eq!(read(&router, id, "/avatar/change", 100), Ok(OscReadResult::NoConnection));
    assert_eq!(osc_nodes(&router, id).unwrap(), []);
    assert!(router.start_test(id, VrchatOutput::V2JawOpen.into()).is_err());
}

/// Without a first message to try the address, the first frame reports the error, and only once.
#[test]
fn an_address_that_cannot_work_is_reported() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen]).unwrap();
    // Windows refuses this IP, the other systems refuse port 0.
    let nowhere = "0.0.0.0:0".parse().unwrap();
    connect_vrchat(&router, nowhere, Some(game.http), graph()).unwrap();
    let mut failed = Vec::new();
    for frame in 0..40 {
        router.submit(source, &[frame as f32 / 40.0]).unwrap();
        sleep(Duration::from_millis(10));
        failed.extend(router.poll_events(100).into_iter().filter(|e| e.kind == EventKind::Failed));
    }
    assert_eq!(failed.len(), 1, "{failed:?}");
    assert_eq!(failed[0].error, Some(ErrorCode::Network));
}

/// The part of the discovery after mDNS, with several programs.
#[test]
fn found_programs_are_checked_and_the_filter_decides() {
    let games: Vec<_> = (0..4).map(|_| FakeGame::new()).collect();
    for (game, avatar) in games.iter().zip(["avtr_1", "cvr", "avtr_3"]) {
        game.wear(avatar, &["v2/JawOpen"]);
    }
    // The last one is another program with OSCQuery: there is no `/avatar/change`.
    let names = ["VRChat-Client-1", "ChilloutVR-abc", "any name", "VRCFT-9"];
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen]).unwrap();
    router.submit(source, &[0.5]).unwrap();
    let asked = Arc::new(Mutex::new(HashMap::new()));
    let copy = asked.clone();
    router
        .set_connection_filter(move |request| {
            *lock(&copy).entry(request.name.clone()).or_insert(0) += 1;
            assert!(request.this_computer);
            Ok(if request.name == "any name" { Decision::Deny } else { Decision::Allow })
        })
        .unwrap();
    let network = Network::of(&router.internal_handle()).unwrap();
    let stop = network
        .follow_for_test(names.iter().zip(&games).map(|(n, g)| (n.to_string(), g.http)), graph());
    // After a question without an answer the library waits 5 s until the next one.
    wait_for("two games", 15, || games[..2].iter().all(|g| g.is("v2/JawOpen", 0.5)));
    let mut found: Vec<_> = router.connections().unwrap().into_iter().map(|c| c.name).collect();
    found.sort();
    assert_eq!(found, ["ChilloutVR-abc", "VRChat-Client-1"]);
    wait_for("the answers", 15, || lock(&asked).len() == 3);
    let events = router.poll_events(100);
    let denied: Vec<_> =
        events.iter().filter(|e| e.kind == EventKind::Denied).map(|e| e.name.as_str()).collect();
    assert_eq!(denied, ["any name"]);
    assert!(lock(&games[2].received).is_empty());

    // Closed by the application: not opened again while the game runs.
    let id = router.connections().unwrap().iter().find(|c| c.name == names[0]).unwrap().id;
    router.disconnect(id).unwrap();
    // The other game ends.
    games[1].stopped.store(true, SeqCst);
    wait_for("the loss", 12, || router.connections().unwrap().is_empty());
    let events = router.poll_events(100);
    let gone: Vec<_> = events
        .iter()
        .filter(|e| e.kind == EventKind::Disconnected)
        .map(|e| e.name.as_str())
        .collect();
    assert_eq!(gone, [names[0], names[1]]);
    assert_eq!(lock(&asked)[names[0]], 1);
    drop(stop);
}

/// An answer that is too long comes before the filter, so its program is not a game. The avatar of a real game
/// can have a very large tree.
#[test]
fn only_the_avatar_of_a_game_may_be_large() {
    let (evil, game) = (FakeGame::new(), FakeGame::new());
    evil.wear(&"x".repeat(64 << 10), &["v2/JawOpen"]);
    let others: Vec<_> = (0..10_000).map(|k| format!("A parameter without a face {k}")).collect();
    let names: Vec<_> = others.iter().map(String::as_str).chain(["v2/JawOpen"]).collect();
    game.wear("avtr_1", &names);
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen]).unwrap();
    router.submit(source, &[0.5]).unwrap();
    let asked = Arc::new(Mutex::new(Vec::new()));
    let copy = asked.clone();
    router
        .set_connection_filter(move |request| {
            lock(&copy).push(request.name.clone());
            Ok(Decision::Allow)
        })
        .unwrap();
    let network = Network::of(&router.internal_handle()).unwrap();
    let services = [("evil".to_string(), evil.http), ("game".to_string(), game.http)];
    let _stop = network.follow_for_test(services.into_iter(), graph());
    wait_for("the face", 10, || game.is("v2/JawOpen", 0.5));
    assert_eq!(*lock(&asked), ["game"]);
}

/// A new search asks about a refused game again. A connection that the application has closed stays closed
/// until then, also if the search was started again while it was open.
#[test]
fn a_new_search_asks_again() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let router = Router::new();
    let filter = |decision| router.set_connection_filter(move |_| Ok(decision)).unwrap();
    let network = Network::of(&router.internal_handle()).unwrap();
    let search = || network.follow_for_test([("a game".into(), game.http)].into_iter(), graph());
    let is_open = || !router.connections().unwrap().is_empty();

    filter(Decision::Deny);
    let first = search();
    let is_denied = || router.poll_events(100).iter().any(|e| e.kind == EventKind::Denied);
    wait_for("the refusal", 5, is_denied);
    filter(Decision::Allow);
    first.send(true).unwrap();
    let second = search();
    wait_for("the game after a refusal", 8, is_open);

    second.send(true).unwrap();
    let third = search();
    sleep(Duration::from_millis(500));
    router.disconnect(router.connections().unwrap()[0].id).unwrap();
    // Longer than the pause between two questions.
    sleep(Duration::from_millis(6500));
    assert!(!is_open());
    third.send(true).unwrap();
    let _fourth = search();
    wait_for("the game after a new search", 8, is_open);
}

/// The search is stopped while the filter thinks: its answer comes too late.
#[test]
fn a_stopped_search_opens_nothing() {
    let game = FakeGame::new();
    game.wear("avtr_1", &["v2/JawOpen"]);
    let router = Router::new();
    let (asked, answered) = (Arc::new(AtomicBool::new(false)), Arc::new(AtomicBool::new(false)));
    let (ask, answer) = (asked.clone(), answered.clone());
    router
        .set_connection_filter(move |_| {
            ask.store(true, SeqCst);
            sleep(Duration::from_millis(500));
            answer.store(true, SeqCst);
            Ok(Decision::Allow)
        })
        .unwrap();
    let network = Network::of(&router.internal_handle()).unwrap();
    let stop = network.follow_for_test([("a game".into(), game.http)].into_iter(), graph());
    wait_for("the question", 5, || asked.load(SeqCst));
    stop.send(true).unwrap();
    wait_for("the answer", 5, || answered.load(SeqCst));
    sleep(Duration::from_millis(300));
    assert!(router.connections().unwrap().is_empty());
    assert!(router.poll_events(100).is_empty());
}

/// The search must not open a connection again that the application has opened by its address and closed.
#[test]
fn a_connection_by_address_stays_closed() {
    std::thread::scope(|scope| {
        for with_oscquery in [true, false] {
            scope.spawn(move || {
                let game = FakeGame::new();
                game.wear("avtr_1", &["v2/JawOpen"]);
                let router = Router::new();
                let oscquery = with_oscquery.then_some(game.http);
                let id = connect_vrchat(&router, game.osc, oscquery, graph()).unwrap();
                let network = Network::of(&router.internal_handle()).unwrap();
                let search =
                    || network.follow_for_test([("a game".into(), game.http)].into_iter(), graph());
                let first = search();
                sleep(Duration::from_millis(500));
                assert_eq!(router.connections().unwrap().len(), 1);
                router.disconnect(id).unwrap();
                // Longer than the pause between two questions.
                sleep(Duration::from_millis(6500));
                assert!(router.connections().unwrap().is_empty(), "OSCQuery: {with_oscquery}");
                first.send(true).unwrap();
                let _second = search();
                wait_for("the game after a new search", 8, || {
                    !router.connections().unwrap().is_empty()
                });
            });
        }
    });
}

/// The whole discovery with real mDNS.
#[test]
#[ignore = "needs multicast in the network of this computer"]
fn a_game_is_found_in_the_network() {
    let router = Router::new();
    let source = router.add_source(&[Parameter::JawOpen]).unwrap();
    router.submit(source, &[0.5]).unwrap();
    let wanted = format!("ChilloutVR-{}", std::process::id());
    let name = wanted.clone();
    router
        .set_connection_filter(move |request| {
            println!("found {request:?}");
            Ok(if request.name.starts_with(&wanted) { Decision::Allow } else { Decision::Deny })
        })
        .unwrap();
    // One game is already there, one starts later.
    for (k, later) in [false, true].into_iter().enumerate() {
        let game = FakeGame::new();
        game.wear("avtr_9", &["v2/JawOpen"]);
        let start = Instant::now();
        if later {
            discover_vrchat(&router, graph()).unwrap();
            sleep(Duration::from_secs(1));
        }
        game.announce(&format!("{name}-{k}"));
        if !later {
            discover_vrchat(&router, graph()).unwrap();
        }
        wait_for("the game", 5, || game.is("v2/JawOpen", 0.5));
        println!("later {later}: connected after {:?}", start.elapsed());
        router.stop_discovery(ProtocolId::VRCHAT).unwrap();
        // An open connection stays.
        sleep(Duration::from_millis(300));
        assert_eq!(router.connections().unwrap().len(), k + 1);
    }
    assert_eq!(
        router.poll_events(100).iter().filter(|e| e.kind == EventKind::Connected).count(),
        2
    );
}

/// From the call to the packet in the socket of the receiver: the goal is 1 ms for 99 of 100 frames.
#[test]
#[ignore = "a measurement, run with --release"]
fn latency() {
    let names: Vec<_> =
        VrchatOutput::formulas().outputs()[88..182].iter().map(|o| o.name).collect();
    for mode in [SolverMode::Smooth, SolverMode::Exact] {
        for connections in [1, 4] {
            let receiver = std::net::UdpSocket::bind("127.0.0.1:0").unwrap();
            receiver.set_read_timeout(Some(Duration::from_millis(100))).unwrap();
            let game = FakeGame::new();
            game.wear("avtr_1", &names);
            let router = Router::new();
            let config = ConnectionConfig::new().with_mode(mode);
            let options = VrchatOptions::new().with_config(config);
            let target = receiver.local_addr().unwrap();
            connect_vrchat(&router, target, Some(game.http), options.clone()).unwrap();
            for _ in 1..connections {
                connect_vrchat(&router, game.osc, Some(game.http), options.clone()).unwrap();
            }
            let source = router.add_source(&Parameter::ALL[..90]).unwrap();
            wait_for("the avatar", 5, || {
                router.connections().unwrap().iter().all(|c| c.state == ConnectionState::Active)
            });
            let mut buffer = [0; 65536];
            let (mut times, mut calls) = (Vec::new(), Vec::new());
            for frame in 0..1200_u32 {
                let wave = |k: u32| ((frame as f32 * 0.05 + k as f32).sin() + 1.0) / 2.0;
                let values: Vec<f32> = (0..90).map(wave).collect();
                receiver.set_nonblocking(true).unwrap();
                while receiver.recv(&mut buffer).is_ok() {}
                receiver.set_nonblocking(false).unwrap();
                let start = Instant::now();
                router.submit(source, &values).unwrap();
                calls.push(start.elapsed().as_secs_f64() * 1e6);
                receiver.recv(&mut buffer).unwrap();
                times.push(start.elapsed().as_secs_f64() * 1e6);
                sleep(Duration::from_millis(7));
            }
            let show = |mut list: Vec<f64>| {
                list.sort_by(f64::total_cmp);
                format!(
                    "p50 {:.0}, p99 {:.0} us",
                    list[list.len() / 2],
                    list[list.len() * 99 / 100]
                )
            };
            println!(
                "{mode:?}, {connections} connections: call {}; until received {}",
                show(calls),
                show(times)
            );
        }
    }
}
