# Reference of the API

Names as in Python. C# writes `SubmitAt`, Java `submitAt`. The full lists with exact types: `tests/api/csharp.txt`, `java.txt`, `python.txt` in the repository. Rust differs in some places: `agents/rust.md`.

A connection is a number (`ulong`, `long`, `int`), a source too (`uint`, `int`, `int`). An address is a text `"127.0.0.1:9000"`, names of computers are not resolved. All methods can be called from any thread and from callbacks.

## `Router`

| Method | What it does |
|---|---|
| `add_source(parameters)` -> source | Describes what one device gives. A source cannot be changed or removed, add a new one |
| `submit(source, values)`, `submit_at(source, time_ns, values)` | Gives a frame. Never waits. If something is wrong, nothing of the frame is applied |
| `clear(parameters)`, `clear_all()` | "No data". The filters forget too |
| `set_chain(parameters, steps)`, `chain(parameter)` | Filters and calibration, from the next value on. An empty list removes them |
| `set_connection_filter(filter)`, `clear_connection_filter()` | May we connect to a program that was found? Default: only this computer |
| `set_avatar_configurator(configurator)`, `clear_avatar_configurator()` | The settings after every change of an avatar. An error or no answer in 2 s: the default settings and the event `Failed`. Without a callback the current settings stay |
| `discover_vrchat(options)`, `discover_ifacialmocap(options)`, `discover_meowface(options)`, `discover_foxyface(options)` | Finds programs until `stop_discovery(protocol)`. A second call replaces the options. MeowFace and FoxyFace: at most 30 addresses of one computer. Live Link Face and Babble have no discovery |
| `connect_vrchat(osc, oscquery or none, options)` -> connection | A known game. Without `oscquery` the avatar is unknown: the face is not sent, only `osc_write_unchecked` works |
| `connect_ifacialmocap / _meowface / _foxyface / _livelink / _babble(address, options)` -> connection | A known address. Also if nobody listens there: UDP does not tell |
| `connections()` | List of `ConnectionInfo` |
| `outputs(connection)` | The outputs that are sent now. Empty for VRChat: the avatar has no face tracking, or it is not known yet |
| `config(connection)`, `configure(connection, config)` | Reads and replaces the settings, at any moment |
| `start_test(connection, output)`, `stop_test(connection)` | Moves one output by itself, the others stay neutral |
| `diagnostics(connection)` | Counters: `frames`, `skipped_frames`, `packets`, `send_errors`, `solver_failures` |
| `disconnect(connection)` | Closes it. While the program stays visible, a discovery that already runs does not open it again, also if it was opened by `connect_*`: only `connect_*` or a new `discover_*` does |
| `poll_events(maximum)` | Takes the oldest events. The queue keeps the newest 1024 |
| `osc_nodes`, `osc_write`, `osc_write_unchecked`, async `osc_read(connection, address, timeout_ms)` | Any address of VRChat. `osc_write` checks address, type and access; several messages in one call; `AddressInUse` if the face data controls the address |
| `shutdown()` | Stops everything, at most 1 s. Later calls give `Closed`, only `poll_events` still gives what is left |

## `VrchatCalculator`

No network, no threads, the calculation runs in the calling thread. `set_avatar(parameters, config)`, `configure(config)`, `config()`, `parameters()`, `add_source`, `calculate(source, values)`, `calculate_at(source, time_ns, values)` ->
`CalculatedFrame`, `clear`, `clear_all`, `set_chain`, `chain`. `frame.values[i]` belongs to `parameters()[i]`; the list changes after `set_avatar` and `configure`. A bool is 0 or 1. Any clock that does not go back is allowed.

`/tracking/face/v1` with the type `Blob` gives 102 values for one message of 102 bytes: byte `parameter.output - Output.VRC_NATIVE_FACE_EYE_LOOK_OUT_RIGHT` = `round(value * 255)`.

## Free functions

`now_ns()` monotonic nanoseconds, the clock of the system (QueryPerformanceCounter, CLOCK_MONOTONIC, CLOCK_UPTIME_RAW). `gaze_to_quaternion(x, y)`. `unified_expressions()` the 88 shapes. `output_info(output)`: name in the protocol, minimum,
maximum, neutral, and which shapes move it `upper` and `lower`. `poll_log(maximum)`, `set_log_level(level)`: at the start only errors and warnings. `version()`.

## Settings

`defaults()`, then `with_*`. `config` in the options is the first `ConnectionConfig` of every new connection.

| Record | Fields with default values |
|---|---|
| `ConnectionConfig` | `mode` Smooth, `gain` 1.5, `drift` 2.0, `disabled` none, `enabled` none. Methods `with_mode`, `with_smoothing(gain, drift)`, `with_disabled(outputs, part, mode)`, `with_enabled(outputs)` |
| `VrchatOptions` | `config`, `avatar_poll_ms` 500, `refresh_ms` 1000 |
| `IfacialmocapOptions` | `config`, `facemotion3d` **true** (Warudo needs false), `discovery_port` 49983, `refresh_ms` 250 |
| `MeowfaceOptions` | `config`, `discovery_port` 21412, `refresh_ms` 250 |
| `FoxyfaceOptions` | `config`, `discovery_port` 57130, `refresh_ms` 250, `read_timeout_ms` 1000 (longer than the refresh) |
| `LivelinkOptions` | `config`, `subject` "BlendshapeRouterInterface", `device_id` random, `frame_rate_numerator` 60, `frame_rate_denominator` 1, `refresh_ms` 250 |
| `BabbleOptions` | `config`, `version` Both, `refresh_ms` 1000 |

The methods have the names of the fields, but without `_ms`: `with_config`, `with_refresh`, `with_avatar_poll`, `with_read_timeout`, `with_discovery_port`, `with_facemotion3d`, `with_subject`, `with_device_id`, `with_version`. The two
numbers of the frame rate go together: `with_frame_rate(30000, 1001)`. The times are milliseconds.

**Modes.** `Smooth`: the closest face that the outputs can show, without jumps. `Exact`: the closest face, also if a value jumps. `Graph`: no solver, every output only from its own formula; the way to compare numbers with other software.

**Smoothing.** `gain`: how many times faster than the fastest input an output can move, useful from 1.0 to 1.5, below 1 a blink is late. `drift`: additional speed per second, above 0. It removes the jumps of the solver, not the trembling of the
tracker: that is for filters.

**Disabling.** `OutputPart` Whole, Upper or Lower: one side of an output that goes from -1 to 1. `DisableMode` Replace: the other outputs imitate the movement. Remove: it disappears. An output without two sides gives `Unsupported` for a half.
`with_enabled` brings outputs back. An output of another protocol gives `NotFound`, in both lists.

**Eyelids of VRChat.** `Output.VRC_NATIVE_EYES_CLOSED_AMOUNT`, one value for both eyes, is off by itself while the avatar has a parameter for each eyelid. `with_enabled([...])` sends it also then.

**Eyes of VRChat without data.** `VRC_NATIVE_EYES_CLOSED_AMOUNT` and `VRC_NATIVE_LEFT_RIGHT_PITCH_YAW` are sent only while there is data for them: `EyeClosed*` for the first, `EyeRotation*` or `EyeLook*` for the second. VRChat blinks and looks around by itself
after 10 s without them, so a tracker of the mouth alone does not stop the eyes. They stay in `outputs(connection)`. After `clear` the eyes become neutral, then nothing follows. `VrchatCalculator` always gives a number for them: a program that sends OSC
itself must leave these two addresses out while it has no data for the eyes. 0 is data: do not submit parameters that the tracker does not have.

## Steps of a chain

| Step | For | What it does |
|---|---|---|
| `calibration(minimum, neutral, maximum)` | numbers | `neutral` gives 0, `maximum` gives 1, `minimum` gives -1 (only for `HeadPosition*`), straight lines between them |
| `curve(inputs, outputs)` | numbers | Straight lines through two or more points: a dead zone, a gain, an S-curve. The inputs grow, the outputs go only up or only down |
| `noise_filter(threshold)` | numbers | Removes small trembling, a blink passes. `threshold` is 1.5 to 2 times the noise. Tuned for 60 frames per second |
| `one_euro(minimum_cutoff, beta, derivative_cutoff)` | numbers | Start with 1, 0, 1. Smaller `minimum_cutoff` smooths more, larger `beta` has less delay |
| `rotation_calibration(neutral, gain)` | rotations | `neutral` becomes "straight ahead", the rest of the angle is multiplied |
| `rotation_one_euro(...)` | rotations | One Euro for rotations |

`Step` is a record with `kind` and `values`: enough to save it and to make it again. A step for numbers does not fit a rotation: `Unsupported`, and the old chains stay. The result of the whole chain is limited to the range of the parameter.

## Records and enums

| Record | Fields |
|---|---|
| `Event` | `kind`, `connection?`, `protocol?`, `name`, `address`, `avatar_id?`, `error?`, `message` |
| `ConnectionInfo` | `id`, `protocol`, `name`, `address`, `state`, `avatar_id?` |
| `ConnectionRequest` | `protocol`, `name`, `address`, `this_computer` |
| `AvatarRequest` | `connection`, `avatar_id`, `outputs` (all that the avatar can take) |
| `OutputInfo` | `output`, `name`, `minimum`, `maximum`, `neutral`, `upper`, `lower` |
| `OscNode` | `address`, `types`, `readable`, `writable`, `values` |
| `OscWrite` | `address`, `values`. A value: `OscValue.Bool`, `.Int32`, `.Float32`, `.Text`; in Python `OscValueBool(...)` and so on |
| `OscReadResult` | `status`, `values` (only for `Success`) |
| `DisabledOutput` | `output`, `part`, `mode`: one entry in `disabled` of `ConnectionConfig` |
| `AvatarParameter` | `address`, `value_type` |
| `CalculatedParameter` | `address`, `value_type`, `output` |
| `CalculatedFrame` | `time_ns`, `values` |
| `LogRecord` | `unix_time_ns` (UTC), `level`, `message` |
| `Quaternion` | `x`, `y`, `z`, `w` |

| Enum | Values |
|---|---|
| `EventKind` | `Connected`, `Denied` by the filter, `Disconnected`, `AvatarChanged` (the outputs are known now), `Failed` (see `error` and `message`, reported once), `EventsLost` |
| `ConnectionState` | `Active`, `Preparing` (waits for the avatar or for the callback) |
| `OscReadStatus` | `Success`, `NoAddress`, `NoValue`, `NoConnection` (no answer in time) |
| `ErrorCode` | see below |
| `Protocol` | `Vrchat` (also ChilloutVR), `Ifacialmocap`, `Meowface`, `Foxyface`, `Livelink`, `Babble` |
| `Decision` | `Allow`, `Deny` |
| `SolverMode`, `OutputPart`, `DisableMode` | see "Settings" |
| `BabbleVersion` | `Both`, `V1`, `V2` |
| `StepKind` | One for each step: `Calibration`, `Curve`, `NoiseFilter`, `OneEuro`, `RotationCalibration`, `RotationOneEuro` |
| `OscType` | `Bool`, `Int32`, `Float32`, `Text`, `Blob` |
| `LogLevel` | `Off`, `Error`, `Warning`, `Information`, `Debug` |

| Error code | When |
|---|---|
| `InvalidArgument` | A wrong length, NaN, a rotation of four zeros, a setting out of range, an address that is not a number and a port. A number of a frame out of range is no error, it is limited |
| `InvalidTime` | Older than the last frame; the parameter was already given for this time; more than 1 s in the future or 60 s in the past, usually another clock |
| `Closed` | After `shutdown` |
| `NotFound` | No such source, connection or output |
| `Unsupported` | Does not fit this protocol, output or parameter |
| `AddressMismatch`, `AddressInUse` | `osc_write`: wrong type or access; the face data controls the address, disable the output first |
| `QueueFull`, `Network`, `Callback` | As the names say. `Network` also: the port of a discovery is taken |
| `Internal` | A bug in the library |

## Outputs

`Output` has 824 values: `VRC_*` 1000 to 2999, `IFACIALMOCAP_*` 3000, `MEOWFACE_*` 4000, `FOXYFACE_*` 5000, `LIVELINK_*` 6000, `BABBLE_V1_*` and `BABBLE_V2_*` 7000. The name follows from the protocol: `v2/JawOpen` is `VRC_V2_JAW_OPEN`, `jawOpen` of iFacialMocap is
`IFACIALMOCAP_JAW_OPEN`. `VRC_NATIVE_*` is the eye and face tracking of VRChat itself.

## Behaviour that the names do not show

- **Version check**: the binding and the native library must come from one package, otherwise the first use fails with both versions in the message.
- **Unchanged faces are not lost**: the library repeats and refreshes by itself. If frames stop, the last face stays.
- **VRChat**: a found game that ends gives `Disconnected`, a new start is a new connection. A connection of `connect_vrchat` stays and waits.
- **Other programs do not tell that they end**. The connection stays and works again when they return.
- **After `disconnect` a receiver keeps its last face.**
- **A new avatar** gets new settings from the callback; what `configure` has set for the old one is gone. Without a callback it stays.
- **UTC** is only sent by Live Link Face, as a timecode, and follows changes of the computer time without going back.
- **Python**: a call holds the GIL for some microseconds. **C#, Java**: the array of a frame is copied before `submit` returns.
