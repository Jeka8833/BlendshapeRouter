"""Everything a program with its own tracker needs. Run: python network.py"""
import asyncio
import time

from blendshape_router import (
    AvatarRequest, BabbleOptions, ConnectionConfig, ConnectionRequest, Decision, DisableMode, EventKind,
    LivelinkOptions, OscReadStatus, OscValueBool, OscWrite, Output, OutputPart, Parameter, Router,
    RouterErrorException, SolverMode, Step, VrchatOptions, callback, gaze_to_quaternion, now_ns, unified_expressions,
)

router = Router()

# 1. Processing chain: activation, then filters. One call for a group of parameters.
router.set_chain(unified_expressions(), [Step.noise_filter(0.02)])
router.set_chain([Parameter.JAW_OPEN], [Step.calibration(0.0, 0.05, 0.8), Step.one_euro(1.0, 0.5, 1.0)])


# 2. Callbacks. They run in one background thread of the library.
def allow(request: ConnectionRequest) -> Decision:
    return Decision.ALLOW if request.this_computer else Decision.DENY


def configure_avatar(request: AvatarRequest) -> ConnectionConfig:
    config = ConnectionConfig.defaults().with_smoothing(1.25, 2.0)
    if request.avatar_id == "avtr_test":  # this avatar has no working "suck" on the right cheek
        config = config.with_disabled([Output.VRC_V2_CHEEK_PUFF_SUCK_RIGHT], OutputPart.LOWER, DisableMode.REPLACE)
    return config


router.set_connection_filter(callback(allow))
router.set_avatar_configurator(callback(configure_avatar))

# 3. Connections: found automatically or with a known address.
router.discover_vrchat(VrchatOptions.defaults())
unreal = router.connect_livelink("127.0.0.1:11111", LivelinkOptions.defaults().with_frame_rate(30000, 1001))
babble = router.connect_babble("127.0.0.1:8888", BabbleOptions(refresh_ms=500))
router.configure(babble, ConnectionConfig.defaults().with_mode(SolverMode.EXACT))

# 4. Frames from two devices with one common clock.
face = router.add_source([Parameter.JAW_OPEN, Parameter.MOUTH_CORNER_PULL_LEFT, Parameter.MOUTH_CORNER_PULL_RIGHT])
eyes = router.add_source([Parameter.EYE_ROTATION_LEFT, Parameter.EYE_ROTATION_RIGHT, Parameter.EYE_CLOSED_LEFT])
gaze = gaze_to_quaternion(0.3, -0.1)
rotation = [gaze.x, gaze.y, gaze.z, gaze.w]
for frame in range(3):
    captured = now_ns()  # the moment of the camera picture
    router.submit_at(eyes, captured, rotation + rotation + [0.0])
    router.submit_at(face, captured, [0.1 * frame, 0.5, 0.5])
router.submit(face, [0.3, 0.5, 0.5])  # or let the library take the time
router.clear([Parameter.JAW_OPEN])  # "no data", which is not the same as 0

# 5. Events are taken from a queue. Here: wait 5 s for VRChat. `cargo run -p examples --bin fake_game` can replace it.
vrchat = None
for _ in range(50):
    time.sleep(0.1)
    for event in router.poll_events(100):
        print("event:", event.kind.name, event.name, event.address, event.avatar_id, event.message)
        if event.kind == EventKind.AVATAR_CHANGED:
            vrchat = event.connection
    if vrchat is not None:
        break

# 6. Control of a connection, the same for every protocol.
# Disable a parameter at any moment, for example from a button in the settings window.
router.configure(unreal, router.config(unreal).with_disabled(
    [Output.LIVELINK_CHEEK_PUFF], OutputPart.WHOLE, DisableMode.REPLACE))
assert [d.output for d in router.config(unreal).disabled] == [Output.LIVELINK_CHEEK_PUFF]
router.configure(unreal, router.config(unreal).with_enabled([Output.LIVELINK_CHEEK_PUFF]))
assert router.config(unreal).disabled == []
router.start_test(unreal, Output.LIVELINK_JAW_OPEN)
router.stop_test(unreal)
print("connections:", [(c.id, c.protocol.name, c.state.name) for c in router.connections()])
print("babble:", router.config(babble).mode.name, "| packets:", router.diagnostics(babble).packets)


# 7. Any address of VRChat. "Written" does not mean "applied", so the value is read again.
async def use_hat() -> None:
    hat = "/avatar/parameters/Hat"
    if any(node.address == hat for node in router.osc_nodes(vrchat)):
        router.osc_write(vrchat, [OscWrite(hat, [OscValueBool(True)])])
        await asyncio.sleep(0.2)
    result = await router.osc_read(vrchat, hat, 1000)
    print("read:", result.status.name, result.values if result.status == OscReadStatus.SUCCESS else "")


if vrchat is not None:
    asyncio.run(use_hat())

# 8. Errors are exceptions with a stable code.
try:
    router.submit(face, [0.1])
except RouterErrorException as e:
    print("error:", e.error.code.name, "-", e.error.message)

router.shutdown()
print("python ok")
