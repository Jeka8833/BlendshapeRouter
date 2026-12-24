//! Everything a program with its own tracker needs, and an own filter and protocol.
use blendshape_router_core::*;
use blendshape_router_general::{
    BabbleOptions, LivelinkOptions, LivelinkOutput, connect_babble, connect_livelink,
};
use blendshape_router_vrcft::*;
use std::time::Duration;

/// An own filter: average with the previous value.
#[derive(Clone, Default)]
struct Average(Option<f64>);

impl Step<f64> for Average {
    fn apply(&mut self, value: f64, _time: Timestamp) -> f64 {
        let result = self.0.map_or(value, |old| (old + value) / 2.0);
        self.0 = Some(result);
        result
    }
    fn reset(&mut self) {
        self.0 = None;
    }
}

/// An own protocol: prints instead of sending.
struct Printer;

impl Protocol for Printer {
    fn send(&mut self, packet: &Packet<'_>) -> Result<()> {
        println!("{:?} {:?}", packet.time(), packet.values());
        Ok(())
    }
}

fn main() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let router = Router::new();

    // 1. Processing chains.
    let chain = Chain::new().number(Calibration::new(0.0, 0.05, 0.8)?).number(Average::default());
    router.set_chain(&[Parameter::JawOpen], chain)?;

    // 2. Callbacks.
    router.set_connection_filter(|request| {
        Ok(if request.this_computer { Decision::Allow } else { Decision::Deny })
    })?;
    router.set_avatar_configurator(|_request| {
        Ok(ConnectionConfig::new().with_smoothing(1.25, 2.0)?.with_disabled(
            [VrchatOutput::V2CheekPuffSuckRight],
            OutputPart::Lower,
            DisableMode::Replace,
        ))
    })?;

    // 3. Connections.
    discover_vrchat(&router, VrchatOptions::new())?;
    let options = LivelinkOptions::new().with_frame_rate((30000, 1001));
    let unreal = connect_livelink(&router, "127.0.0.1:11111".parse()?, options)?;
    let _babble = connect_babble(&router, "127.0.0.1:8888".parse()?, BabbleOptions::new())?;
    let setup = Setup::new(ProtocolId::new(1000), "127.0.0.1:1".parse()?, Delivery::Snapshot);
    router.add_connection(setup.with_name("Printer"), Box::new(Printer))?;

    // 4. Frames.
    let face = router.add_source(&[Parameter::JawOpen, Parameter::EyeRotationLeft])?;
    let gaze = gaze_to_quaternion(0.3, -0.1)?;
    router.submit_at(face, Timestamp::now(), &[0.4, gaze.x, gaze.y, gaze.z, gaze.w])?;

    // 5. Control and events.
    router.start_test(unreal, LivelinkOutput::JawOpen.into())?;
    router.stop_test(unreal)?;
    std::thread::sleep(Duration::from_millis(100));
    for event in router.poll_events(100) {
        println!("event: {:?} {} {}", event.kind, event.name, event.message);
    }

    // 6. Any address of VRChat.
    let vrchat = connect_vrchat(&router, "127.0.0.1:9000".parse()?, None, VrchatOptions::new())?;
    let write =
        OscWrite { address: "/avatar/parameters/Hat".into(), values: vec![OscValue::Bool(true)] };
    osc_write_unchecked(&router, vrchat, &[write])?;

    router.shutdown();
    assert_eq!(router.submit(face, &[0.0; 5]).unwrap_err().code(), ErrorCode::Closed);
    println!("rust ok");
    Ok(())
}
