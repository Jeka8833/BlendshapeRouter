# An own filter or an own protocol (Rust)

Both work from another crate, without a change of the library. C#, Java and Python can use only what is built into it. The complete program is in the repository: `examples/rust/src/bin/own_protocol.rs`, `cargo run -p examples --bin own_protocol`.

## A filter

A step gets a value and its time, and returns a value:

```rust
use blendshape_router_core::{Chain, Parameter, Router, Step, Timestamp};

/// Moves half of the way to the new value.
#[derive(Clone, Default)]
struct Half(Option<f64>);

impl Step<f64> for Half {
    fn apply(&mut self, value: f64, _time: Timestamp) -> f64 {
        let last = self.0.unwrap_or(value);
        *self.0.insert((last + value) / 2.0)
    }
    fn reset(&mut self) {
        self.0 = None; // the next value must pass unchanged
    }
}

let router = Router::new();
router.set_chain(&[Parameter::JawOpen, Parameter::JawLeft], Chain::new().number(Half::default()))?;
```

- `Step<f64>` goes into `Chain::number`, `Step<Quaternion>` into `Chain::rotation`. The step is cloned for every parameter.
- `apply` runs inside of `submit`: it must be fast and must not wait. Use `time.as_nanos()`, not the number of frames.
- `reset` is called after `clear`. A new chain does not call it: it starts with new copies of its steps.
- A result that is not finite is ignored, the last good value stays and the chain is reset.

## A protocol

Formulas say what the receiver gets, a small piece of Rust writes the packet. The solver, smoothing, disabling, tests, repeats and the thread come from the library.

1. `formulas/my_protocol.toml`, a new file in your own crate: the outputs. Own numbers start at 10000. The one of the example is `examples/rust/formulas/my_protocol.toml`.

   ```toml
   format = 1
   enum = "MyOutput"
   prefix = "My"
   about = "Outputs of my program."

   [helpers]
   Smile = "(MouthCornerPullLeft + MouthCornerPullRight) / 2"

   [outputs]
   MouthOpen = { number = 10000, name = "mouth_open", formula = "max(0, JawOpen - MouthClosed)" }
   MouthX = { number = 10001, name = "mouth_x", formula = "MouthUpperRight - MouthUpperLeft", range = [-1, 1] }
   SmileValue = { number = 10002, name = "smile", formula = "Smile" }
   Head = { number = 10003, name = "head", formula = ["angle(HeadRotation, YXZ, Y)", "angle(HeadRotation, YXZ, X)"], range = ["-pi", "pi"] }
   ```

2. `build.rs`: `blendshape_router_build::compile("formulas/my_protocol.toml");` with `blendshape-router-build` in `[build-dependencies]`. A mistake stops the build and names the file and the line.
3. `include!(concat!(env!("OUT_DIR"), "/my_protocol.rs"));` gives the enum `MyOutput` with `MyOutput::formulas()`.
4. `impl Protocol for Mine { fn send(&mut self, packet: &Packet<'_>) -> Result<()> }`. `packet.values()` are pairs of `OutputId` and `f32`; an output with several numbers takes several places in a row with the same `OutputId`. `send` is called only by the
   thread of the connection, so it can own a socket. An error is reported to the application once, and the library tries again. `send_idle` is called before the application has given data.
5. `Setup::new(ProtocolId::new(1000), address, Delivery::Snapshot).with_name("my program").with_formulas(MyOutput::formulas())`, then `router.add_connection(setup, Box::new(Mine { socket }))`. Own protocol numbers start at 1000.

| `Delivery` | A packet has | It is sent |
|---|---|---|
| `Snapshot` | all values | when something has changed and 3 times after that, then every 250 ms (`with_refresh`) |
| `EveryFrame` | all values and the time | for every frame, and every 250 ms without frames |
| `Changes` | one or some values | the changed values and 2 repeats of them; the others are refreshed in turn |

## Formulas

| Field of an output | Meaning |
|---|---|
| `number` | Stable public number. Never change it or use it again |
| `name` | Name in the protocol. Without it: the name in the enum |
| `formula` | One formula, or a list if the output sends several numbers |
| `range` | Smallest and largest value, `[0, 1]` if it is absent. The build checks it |
| `binary` | Another formula for the binary form of VRChat |

A formula can use numbers, `pi`, `+ - * /`, brackets, `min(...)`, `max(...)`, `pow(base, exponent)`, `select(a > b, x, y)`, comparisons (1 or 0), helpers of the same file, and these names:

| Name | Range | Meaning |
|---|---|---|
| all numbers of `Parameter` | as there | `JawOpen`, `EyeClosedLeft`, `EyeLookUpLeft`, `HeadPositionX` ... |
| `GazeLeftX`, `GazeLeftY`, `GazeRightX`, `GazeRightY` | -1 to 1 | + is right and up, 30 degrees is 1 |
| `HeadYaw`, `HeadPitch`, `HeadRoll` | -1 to 1 | `zxy` angles, limited: 90 degrees are 1. + is right, down, a tilt to the own left |
| `PupilDilation` | 0 to 1 | the diameter between the smallest and the largest one seen so far, 0.5 at the start |
| `angle(rotation, order, axis)` | radians | Euler angle as in SciPy: small letters `zxy` are extrinsic, capital letters `YXZ` intrinsic. Rotations: `HeadRotation`, `EyeRotationLeft`, `EyeRotationRight` |

Only linear formulas of shapes take part in the solver. Before writing formulas for a real program, find its documentation or code and check the side (the own left?), the direction of every angle, the unit and the range: these are the usual mistakes.
