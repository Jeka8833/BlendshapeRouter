# Rust

Rust 1.100, edition 2024. The crates are not on crates.io. Get the source code of a release, next to the own project or as a submodule, and use paths:

```bash
git clone --branch v0.1.0 https://github.com/Jeka8833/BlendshapeRouter
```

```toml
[dependencies]
blendshape-router-core = { path = "../BlendshapeRouter/crates/blendshape-router-core" }
blendshape-router-vrcft = { path = "../BlendshapeRouter/crates/blendshape-router-vrcft" }       # VRChat and ChilloutVR
blendshape-router-general = { path = "../BlendshapeRouter/crates/blendshape-router-general" }   # all other programs
```

`blendshape-router-core = { git = "..." }` does not work: the repository uses SHA-256, and cargo 1.100 cannot read such repositories.

`blendshape-router-vrcft` without its default feature `network` has only `VrchatCalculator` and no dependencies for the network. Protocol functions are free functions with the router in front: `discover_vrchat(&router, ...)`.

The blocks below are one function that returns `Result<(), Box<dyn std::error::Error>>`: every next one goes on with the program before it.

## Send a face

```rust
use blendshape_router_core::*;
use blendshape_router_general::*;
use blendshape_router_vrcft::*;
use std::time::Duration;

let router = Router::new(); // one for the whole program, it can be shared in an `Arc`

// Where to. Discovery finds every running VRChat and ChilloutVR of this computer, also later ones.
discover_vrchat(&router, VrchatOptions::new())?;
let unreal = connect_livelink(&router, "127.0.0.1:11111".parse()?, LivelinkOptions::new())?;

// What the tracker gives, described once. The order is free, it is the order of every frame.
let face = router.add_source(&[Parameter::JawOpen, Parameter::EyeClosedLeft, Parameter::EyeClosedRight])?;

for step in 0..10 { // the loop of the tracker
    let captured = Timestamp::now(); // when the camera took the picture, also `Timestamp::from(instant)`
    router.submit_at(face, captured, &[step as f32 / 10.0, 0.0, 0.0])?;
    std::thread::sleep(Duration::from_millis(16));
}
```

`submit(source, values)` is the same with the time of the call. All 88 shapes in the order of VRCFaceTracking: `add_source(Parameter::unified_expressions())`.

## Eyes from another device

```rust
let eyes = router.add_source(&[Parameter::EyeRotationLeft])?;
let gaze = gaze_to_quaternion(0.3, -0.1)?; // x to the own right, y up, -1 to 1
router.submit_at(eyes, Timestamp::now(), &[gaze.x, gaze.y, gaze.z, gaze.w])?; // a rotation takes 4 places
router.clear(&[Parameter::EyeRotationLeft])?; // the device is lost: "no data", not 0
```

## Filters and callbacks

```rust
router.set_chain(Parameter::unified_expressions(), Chain::new().number(NoiseFilter::new(0.02)?))?;
router.set_chain(&[Parameter::JawOpen], Chain::new().number(Calibration::new(0.0, 0.05, 0.8)?).number(OneEuro::new(1.0, 0.5, 1.0)?))?;
router.set_chain(&[Parameter::JawOpen], Chain::new())?; // none, the default

// Without a filter: only programs on this computer.
router.set_connection_filter(|request| Ok(if request.this_computer { Decision::Allow } else { Decision::Deny }))?;
// Asked after every change of the avatar. The answer replaces all settings of the connection.
router.set_avatar_configurator(|request| {
    let config = ConnectionConfig::new();
    Ok(match request.avatar_id.as_str() {
        "avtr_1234" => config.with_disabled([VrchatOutput::V2CheekPuffSuckRight], OutputPart::Lower, DisableMode::Replace),
        _ => config,
    })
})?;
```

`number` is for steps of numbers, `rotation` for steps of rotations. The callbacks run in a thread of the library and must answer within 2 seconds.

## Events and settings

```rust
let mut game = None;
for event in router.poll_events(100) { // about once per second
    println!("{:?} {} {:?} {}", event.kind, event.name, event.address, event.message);
    if event.kind == EventKind::AvatarChanged {
        game = event.connection; // from now on its outputs are known
    }
}
let config = router.config(unreal)?.with_mode(SolverMode::Exact);
router.configure(unreal, config)?;
router.start_test(unreal, LivelinkOutput::JawOpen.into())?; // moves only this output by itself
router.stop_test(unreal)?;
println!("{} outputs, {:?}", router.outputs(unreal)?.len(), router.diagnostics(unreal)?);
if let Some(game) = game {
    osc_write(&router, game, &[OscWrite { address: "/avatar/parameters/Hat".into(), values: vec![OscValue::Bool(true)] }])?;
}
```

`osc_read` is an `async fn` that works with every executor.

## Errors, the end, and the calculation without network

```rust
let error = router.submit(face, &[0.5]).unwrap_err(); // one number instead of three
assert_eq!(error.code(), ErrorCode::InvalidArgument);
router.shutdown(); // waits at most 1 second. Dropping the `Router` does the same

let calculator = VrchatCalculator::new();
let jaw = AvatarParameter { address: "/avatar/parameters/FT/v2/JawOpen".into(), value_type: OscType::Float32 };
calculator.set_avatar(&[jaw], ConnectionConfig::new())?;
let shapes = calculator.add_source(&[Parameter::JawOpen])?;
let frame = calculator.calculate_at(shapes, Timestamp::now(), &[0.5])?;
for (parameter, value) in calculator.parameters().iter().zip(&frame.values) {
    println!("{} = {value}", parameter.address);
}
```

## Differences from the other languages

- Times of settings are `Duration`, not numbers of milliseconds: `with_refresh(Duration::from_millis(250))`.
- Outputs are one enum for each protocol, `VrchatOutput`, `LivelinkOutput` and so on. The router takes `OutputId`, so `.into()`. `VrchatOutput::formulas().info(id)` is `output_info`.
- The journal goes to the crate `log`, there is no `poll_log`.
- Enums that the library returns and its structs are `#[non_exhaustive]`.
- Own steps and own protocols are possible: `agents/extending.md`.
