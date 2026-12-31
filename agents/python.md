# Python

Python 3.11 or newer. `pip install blendshape-router`, or `-vrcft`, `-general` for one half. The import is always `blendshape_router`. The package has type hints. One wheel works with every version of Python from 3.11. The free-threaded 3.14t and 3.15t have their own, and the GIL stays off: all our tests with many threads pass there, but stability is not guaranteed. Tell the user.

The blocks below are one program: every next one goes on with the program before it.

## Send a face

```python
import time

from blendshape_router import *

router = Router()  # one for the whole program

# Where to. Discovery finds every running VRChat and ChilloutVR of this computer, also later ones.
router.discover_vrchat(VrchatOptions.defaults())
unreal = router.connect_livelink("127.0.0.1:11111", LivelinkOptions.defaults())

# What the tracker gives, described once. The order is free, it is the order of every frame.
face = router.add_source([Parameter.JAW_OPEN, Parameter.EYE_CLOSED_LEFT, Parameter.EYE_CLOSED_RIGHT])

for step in range(10):  # the loop of the tracker
    captured = now_ns()  # when the camera took the picture; monotonic, not UTC
    router.submit_at(face, captured, [step / 10, 0.0, 0.0])
    time.sleep(1 / 60)
```

`submit(source, values)` is the same with the time of the call. All 88 shapes in the order of VRCFaceTracking: `add_source(unified_expressions())`.

## Eyes from another device

```python
eyes = router.add_source([Parameter.EYE_ROTATION_LEFT, Parameter.EYE_ROTATION_RIGHT])
gaze = gaze_to_quaternion(0.3, -0.1)  # x to the own right, y up, -1 to 1
rotation = [gaze.x, gaze.y, gaze.z, gaze.w]  # a rotation takes 4 places
router.submit_at(eyes, now_ns(), rotation + rotation)
router.clear([Parameter.EYE_ROTATION_LEFT, Parameter.EYE_ROTATION_RIGHT])  # the device is lost: "no data", not 0
```

Every parameter belongs to one source for one moment: two sources that give the same parameter with the same time are an error.

## A tracker with ARKit shapes (MediaPipe, iPhone)

```python
SHAPES = {
    "browInnerUp": ["BROW_INNER_UP_LEFT", "BROW_INNER_UP_RIGHT"], "cheekPuff": ["CHEEK_PUFF_LEFT", "CHEEK_PUFF_RIGHT"],
    "jawForward": ["JAW_FORWARD"], "jawLeft": ["JAW_LEFT"], "jawOpen": ["JAW_OPEN"], "jawRight": ["JAW_RIGHT"],
    "mouthClose": ["MOUTH_CLOSED"], "mouthLeft": ["MOUTH_UPPER_LEFT", "MOUTH_LOWER_LEFT"], "mouthRight": ["MOUTH_UPPER_RIGHT", "MOUTH_LOWER_RIGHT"],
    "mouthFunnel": [f"LIP_FUNNEL_{lip}_{side}" for lip in ("UPPER", "LOWER") for side in ("LEFT", "RIGHT")],
    "mouthPucker": [f"LIP_PUCKER_{lip}_{side}" for lip in ("UPPER", "LOWER") for side in ("LEFT", "RIGHT")],
    "mouthRollLower": ["LIP_SUCK_LOWER_LEFT", "LIP_SUCK_LOWER_RIGHT"], "mouthRollUpper": ["LIP_SUCK_UPPER_LEFT", "LIP_SUCK_UPPER_RIGHT"],
    "mouthShrugLower": ["MOUTH_RAISER_LOWER"], "mouthShrugUpper": ["MOUTH_RAISER_UPPER"], "tongueOut": ["TONGUE_OUT"],
}
for side in ("Left", "Right"):
    for name, targets in {
        "eyeBlink": ["EYE_CLOSED"], "eyeSquint": ["EYE_SQUINT"], "eyeWide": ["EYE_WIDE"], "eyeLookUp": ["EYE_LOOK_UP"], "eyeLookDown": ["EYE_LOOK_DOWN"],
        "eyeLookIn": ["EYE_LOOK_IN"], "eyeLookOut": ["EYE_LOOK_OUT"], "browDown": ["BROW_LOWERER", "BROW_PINCH"], "browOuterUp": ["BROW_OUTER_UP"],
        "cheekSquint": ["CHEEK_SQUINT"], "noseSneer": ["NOSE_SNEER"], "mouthSmile": ["MOUTH_CORNER_PULL"], "mouthFrown": ["MOUTH_FROWN"],
        "mouthDimple": ["MOUTH_DIMPLE"], "mouthStretch": ["MOUTH_STRETCH"], "mouthPress": ["MOUTH_PRESS"],
        "mouthLowerDown": ["MOUTH_LOWER_DOWN"], "mouthUpperUp": ["MOUTH_UPPER_UP"],
    }.items():
        SHAPES[name + side] = [f"{target}_{side.upper()}" for target in targets]

pairs = [(shape, Parameter[target]) for shape, targets in SHAPES.items() for target in targets]
phone = router.add_source([parameter for _, parameter in pairs])


def send(shapes: dict[str, float]) -> None:
    router.submit_at(phone, now_ns(), [shapes.get(shape, 0.0) for shape, _ in pairs])


send({"jawOpen": 0.4, "mouthSmileLeft": 1.0})
```

## Filters

```python
router.set_chain(unified_expressions(), [Step.noise_filter(0.02)])
router.set_chain([Parameter.JAW_OPEN], [Step.calibration(0.0, 0.05, 0.8), Step.one_euro(1.0, 0.5, 1.0)])
router.set_chain([Parameter.JAW_OPEN], [])  # none, the default
```

The steps run in the given order, for every parameter with its own memory. The list of steps: `agents/api.md`.

## Callbacks

```python
def allow(request: ConnectionRequest) -> Decision:
    """Without this function: only programs on this computer."""
    return Decision.ALLOW if request.this_computer else Decision.DENY


saved: dict[str, ConnectionConfig] = {}  # the settings of the user, saved by the program


def settings(request: AvatarRequest) -> ConnectionConfig:
    """Asked after every change of the avatar. The answer replaces all settings of the connection."""
    return saved.get(request.avatar_id, ConnectionConfig.defaults())


router.set_connection_filter(callback(allow))  # `callback` is needed around every function
router.set_avatar_configurator(callback(settings))
```

They run in a thread of the library and must answer within 2 seconds. At the end of the program Python waits for a callback that still runs, also at most 2 seconds. After that no callback is called any more, also if the router still works.

## Events

```python
game = None
for event in router.poll_events(100):  # about once per second
    print(event.kind.name, event.name, event.address, event.message)
    if event.kind == EventKind.AVATAR_CHANGED:
        game = event.connection  # from now on its outputs are known
for record in poll_log(100):
    print(record.level.name, record.message)
```

## Settings of a connection

```python
config = router.config(unreal)
config = config.with_mode(SolverMode.EXACT).with_disabled([Output.LIVELINK_CHEEK_PUFF], OutputPart.WHOLE, DisableMode.REPLACE)
router.configure(unreal, config)
router.start_test(unreal, Output.LIVELINK_JAW_OPEN)  # moves only this output by itself
router.stop_test(unreal)
print(len(router.outputs(unreal)), router.diagnostics(unreal))
print(output_info(Output.VRC_V2_CHEEK_PUFF_SUCK_RIGHT))  # range, and which shapes move it up and down
router.disconnect(unreal)
```

## Any address of VRChat

```python
import asyncio


async def put_on_a_hat(connection: int) -> bool:
    address = "/avatar/parameters/Hat"
    router.osc_write(connection, [OscWrite(address, [OscValueBool(True)])])
    await asyncio.sleep(0.2)
    answer = await router.osc_read(connection, address, 1000)  # "written" does not mean "applied"
    return answer.status == OscReadStatus.SUCCESS and answer.values[0].value


if game is not None and any(node.address == "/avatar/parameters/Hat" for node in router.osc_nodes(game)):
    print("hat:", asyncio.run(put_on_a_hat(game)))
```

## Errors and the end

```python
try:
    router.submit(face, [0.5])  # one number instead of three
except RouterErrorException as error:
    assert error.error.code == ErrorCode.INVALID_ARGUMENT
    print(error.error.message)

router.shutdown()  # waits at most 1 second; after it calls give the error CLOSED, only poll_events still works
```

## Only the calculation, without network

```python
calculator = VrchatCalculator()
calculator.set_avatar([AvatarParameter("/avatar/parameters/FT/v2/JawOpen", OscType.FLOAT32)], ConnectionConfig.defaults())
shapes = calculator.add_source([Parameter.JAW_OPEN])
frame = calculator.calculate_at(shapes, now_ns(), [0.5])
for parameter, value in zip(calculator.parameters(), frame.values):  # read `parameters` again after set_avatar and configure
    print(parameter.address, value)
```

## Traps in Python

- Every call holds the GIL for some microseconds, `shutdown` up to 1 second. `osc_read` is asynchronous and does not block.
- Numbers in a frame must be `float` or `int`; a list, a tuple and an `array.array` work.
- `event.kind` and the other enums are `IntEnum`. A number that this version does not know raises an error, so update the package.
- All methods can be called from many threads at once, also without the GIL. Do not change the list or array of a frame in one thread while another one submits it: that breaks nothing, but the frame can be half old and half new, or have a wrong length.
- Without the GIL, end your own threads before the program ends: `join` them, no `daemon=True`. If daemon threads still run then, Python 3.14t and 3.15t can wait for ever instead of ending. This is a mistake of Python and also happens without this library: <https://github.com/python/cpython/pull/164800>.
- PyInstaller, Nuitka and cx_Freeze need no options for this package.
