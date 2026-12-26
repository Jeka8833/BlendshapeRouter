"""Both callbacks from Python. Arguments: name, OSC and OSCQuery address of `fake_game`."""
import subprocess
import sys
import threading
import time

from blendshape_router import (
    ConnectionConfig, Decision, DisableMode, ErrorCode, EventKind, OscValueText, OscWrite, Output, OutputPart, Router,
    RouterErrorException, VrchatOptions, callback,
)

name, osc, oscquery = sys.argv[1:4]
ONLY = ConnectionConfig.defaults().with_disabled(
    [Output.VRC_V2_EYE_LEFT_X], OutputPart.WHOLE, DisableMode.REMOVE
).with_enabled([Output.VRC_NATIVE_EYES_CLOSED_AMOUNT])
OPTIONS = VrchatOptions(avatar_poll_ms=50)


def wait(what, condition, seconds=5.0):
    end = time.monotonic() + seconds
    while not condition():
        assert time.monotonic() < end, "waited too long: " + what
        time.sleep(0.005)


def errors(router):
    return [(e.error, e.message) for e in router.poll_events(1000) if e.kind == EventKind.FAILED]


def avatar(router, connection, new):
    router.osc_write(connection, [OscWrite("/avatar/change", [OscValueText(new)])])


# The filter: a usual answer, then an exception.
router, seen = Router(), []


def allow(request):
    seen.append(request)
    if request.name != name:
        return Decision.DENY
    if len([r for r in seen if r.name == name]) == 1:
        raise ValueError("from the filter")
    return Decision.ALLOW


router.set_connection_filter(callback(allow))
router.discover_vrchat(OPTIONS)
wait("the exception of the filter", lambda: any("filter failed" in m for _, m in errors(router)))
assert router.connections() == [] and seen[0].this_computer
router.shutdown()
router = Router()
router.set_connection_filter(callback(allow))
router.discover_vrchat(OPTIONS)
wait("the connection", lambda: [c.name for c in router.connections()] == [name])
router.shutdown()

# The avatar: a usual answer, library calls inside, an exception.
router, calls, mode = Router(), [], "usual"
release = threading.Event()


def configure(request):
    calls.append(request.avatar_id)
    if mode == "exception":
        raise ValueError("from the avatar callback")
    if mode == "late":
        release.wait(10)
    if mode == "inside":
        router.config(request.connection), router.poll_events(1), router.connections()
        router.shutdown()
    return ONLY


router.set_avatar_configurator(callback(configure))
connection = router.connect_vrchat(osc, oscquery, OPTIONS)
wait("the settings", lambda: router.config(connection).disabled == ONLY.disabled)
assert router.config(connection).enabled == [Output.VRC_NATIVE_EYES_CLOSED_AMOUNT]
assert Output.VRC_V2_EYE_LEFT_X not in router.outputs(connection) and errors(router) == []
mode = "exception"
avatar(router, connection, "avtr_a")
wait("the default settings", lambda: router.config(connection).disabled == [])
found = []
wait("the event", lambda: found.extend(errors(router)) or found)  # it comes after the settings
code, message = found[0]
assert code == ErrorCode.CALLBACK and "from the avatar callback" in message, message

# Longer than 2 s, and a late answer. Then a new avatar while the callback thinks.
mode = "late"
avatar(router, connection, "avtr_b")
wait("the end of the time", lambda: any("no answer" in m for _, m in errors(router)))
release.set()
wait("the late answer", lambda: router.config(connection).disabled == ONLY.disabled)
release.clear()
calls.clear()
avatar(router, connection, "avtr_c")
wait("the call", lambda: calls == ["avtr_c"])
avatar(router, connection, "avtr_d")
time.sleep(0.3)
release.set()
wait("the second call", lambda: calls == ["avtr_c", "avtr_d"])

# The shutdown from the inside and from the outside during an answer.
mode = "inside"
avatar(router, connection, "avtr_e")


def closed():
    try:
        router.connections()
    except RouterErrorException as e:
        return e.error.code == ErrorCode.CLOSED


wait("the shutdown from the inside", closed)
router, mode = Router(), "late"
release.clear()
calls.clear()
router.set_avatar_configurator(callback(configure))
router.connect_vrchat(osc, oscquery, OPTIONS)
wait("the call", lambda: len(calls) == 1)
start = time.monotonic()
router.shutdown()
assert time.monotonic() - start < 0.5
release.set()

# A program that ends while a callback runs: the callback is finished first, and nothing breaks.
PROGRAM = """
import sys, threading, time
from blendshape_router import ConnectionConfig, Router, VrchatOptions, callback
started = threading.Event()
def configure(request):
    started.set()
    time.sleep(0.3)
    print("answered", flush=True)
    return ConnectionConfig.defaults()
router = Router()
router.set_avatar_configurator(callback(configure))
router.connect_vrchat(sys.argv[1], sys.argv[2], VrchatOptions(avatar_poll_ms=50))
assert started.wait(5)
if sys.argv[3] == "shutdown":
    router.shutdown()
"""
programs = [
    subprocess.Popen([sys.executable, "-W", "error", "-c", PROGRAM, osc, oscquery, end], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    for end in ["shutdown", "nothing"] * 5
]
for program in programs:
    text = program.communicate(timeout=30)[0]
    assert (program.returncode, text.strip()) == (0, "answered"), (program.returncode, text)

# A program that ends without a shutdown, and a callback or a thread keeps the router. The threads of the library still run then: they
# need their code, and they must not call Python any more. The process waits in `getchar` after the end of Python, so there is time for
# both mistakes. Python frees the native part only if the program has the module itself (`import blendshape_router`), not only its names.
PROGRAM = """
import ctypes, sys, threading, time
import blendshape_router
ctypes.pythonapi.Py_AtExit(ctypes.CDLL("ucrtbase" if sys.platform == "win32" else None).getchar)
router = blendshape_router.Router()
if sys.argv[3] == "callback":
    router.set_avatar_configurator(blendshape_router.callback(lambda request: blendshape_router.ConnectionConfig.defaults()))
else:
    threading.Thread(target=lambda: time.sleep(60), daemon=True).start()
router.connect_vrchat(sys.argv[1], sys.argv[2], blendshape_router.VrchatOptions(avatar_poll_ms=50))
while router.connections()[0].state != blendshape_router.ConnectionState.ACTIVE:
    time.sleep(0.01)
print("ends", flush=True)
"""
router = Router()
connection = router.connect_vrchat(osc, oscquery, OPTIONS)
programs = [
    subprocess.Popen([sys.executable, "-W", "error", "-c", PROGRAM, osc, oscquery, keeper], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    for keeper in ["callback", "thread"] * 2
]
for program in programs:
    text = program.stdout.readline()
    assert text == "ends\n", text
time.sleep(0.5)  # now Python has ended there
for new in ["avtr_f", "avtr_g"]:
    avatar(router, connection, new)
    time.sleep(0.3)
results = [(program.communicate(timeout=30)[0], hex(program.returncode & 0xFFFFFFFF)) for program in programs]  # closes their input
assert results == [("", "0x0")] * 4, results
router.shutdown()
print("python callbacks ok")
