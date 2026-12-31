"""Many threads at the same time, above all for the free-threaded Python. Also works with the GIL, but finds less there.
Arguments: name, OSC and OSCQuery address of `fake_game`, seconds for every part (2), how many threads (two for each processor).

Looks for: a crash, a thread that waits forever, a wrong number, an error that nobody expects, objects that are never freed."""
import array
import asyncio
import collections
import faulthandler
import gc
import math
import os
import random
import socket
import subprocess
import sys
import threading
import time
import weakref

from blendshape_router import (
    AvatarParameter, ConnectionConfig, Decision, DisableMode, ErrorCode, LivelinkOptions, OscReadStatus, OscType, OscValueFloat32,
    OscValueText, OscWrite, Output, OutputPart, Parameter, Router, RouterErrorException, SolverMode, Step, VrchatCalculator, VrchatOptions,
    callback, gaze_to_quaternion, now_ns, output_info, poll_log, unified_expressions,
)

name, osc, oscquery = sys.argv[1:4]
SECONDS = float(sys.argv[4]) if len(sys.argv) > 4 else 2.0
THREADS = int(sys.argv[5]) if len(sys.argv) > 5 else 2 * (os.cpu_count() or 4)
FACE = unified_expressions()
OPTIONS = VrchatOptions(avatar_poll_ms=50)
ONLY = ConnectionConfig.defaults().with_disabled([Output.VRC_V2_EYE_LEFT_X], OutputPart.WHOLE, DisableMode.REMOVE)
free_threaded = not getattr(sys, "_is_gil_enabled", lambda: True)()


def together(part, jobs, seconds=SECONDS, allowed=()):
    """Every job in its own thread, again and again. The threads start each round at the same moment for the first calls, later they run
    freely. An error of the library is fine only if its code is in `allowed`."""
    start, stop, wrong, calls = threading.Barrier(len(jobs)), threading.Event(), [], collections.Counter()

    def run(label, job):
        generator, count = random.Random(threading.get_ident()), 0
        try:
            while not stop.is_set():
                if count < 10:
                    try:
                        start.wait(10)
                    except threading.BrokenBarrierError:
                        pass
                try:
                    job()
                except RouterErrorException as error:
                    if error.error.code not in allowed:
                        raise
                count += 1
                if generator.random() < 0.01:
                    time.sleep(generator.random() / 2000)  # so the order changes
        except BaseException as error:
            wrong.append(f"{label}: {type(error).__name__}: {error}")
            stop.set()
        finally:
            start.abort()
            calls[label] += count

    faulthandler.dump_traceback_later(seconds + 120, exit=True)  # somebody waits forever
    threads = [threading.Thread(target=run, args=job) for job in jobs]
    for thread in threads:
        thread.start()
    stop.wait(seconds)
    stop.set()
    for thread in threads:
        thread.join()
    faulthandler.cancel_dump_traceback_later()
    assert not wrong, f"{part}: {wrong[:5]}"
    print(f"  {part}: {len(jobs)} threads, {dict(calls)}", flush=True)


def spread(*jobs):
    """As many threads as wanted, every job at least once."""
    return [jobs[i % len(jobs)] for i in range(max(THREADS, len(jobs)))]


def collect():
    gc.collect()
    time.sleep(0.005)


# Own calculators at the same time: nobody may see the numbers of another thread.
def own_calculator(value):
    calculator = VrchatCalculator()
    calculator.set_avatar([AvatarParameter("/avatar/parameters/FT/v2/JawOpen", OscType.FLOAT32)], ConnectionConfig.defaults())
    source, frame = calculator.add_source([Parameter.JAW_OPEN]), [value]
    expected = calculator.calculate(source, frame).values[0]
    assert abs(expected - value) < 0.05

    def job():
        found = calculator.calculate(source, frame).values
        assert len(found) == 1 and abs(found[0] - expected) < 1e-3, (found, expected)

    return job


together("own calculators", [("calculate", own_calculator(i / THREADS)) for i in range(THREADS)] + [("collect", collect)])

# One calculator for all, and it is changed all the time.
shared = VrchatCalculator()
AVATARS = [[AvatarParameter(f"/avatar/parameters/FT/v2/{n}", OscType.FLOAT32) for n in names]
           for names in (["JawOpen"], ["JawOpen", "MouthClosed", "CheekPuffSuckLeft"])]
shared.set_avatar(AVATARS[0], ONLY)
shared_source = shared.add_source(FACE)


def shared_calculate():
    values = shared.calculate(shared_source, [random.random()] * len(FACE)).values
    assert len(values) in (1, 3) and all(math.isfinite(v) for v in values), values


def shared_change():
    shared.set_avatar(random.choice(AVATARS), ConnectionConfig.defaults())
    shared.set_chain([Parameter.JAW_OPEN], random.choice([[], [Step.one_euro(1.0, 0.0, 1.0)]]))
    assert len(shared.chain(Parameter.JAW_OPEN)) < 2 and len(shared.parameters()) in (1, 3)
    shared.configure(ONLY.with_mode(SolverMode.EXACT))
    shared.clear([Parameter.JAW_OPEN]), shared.clear_all(), shared.config()


together("one calculator", spread(("calculate", shared_calculate), ("calculate", shared_calculate), ("change", shared_change), ("collect", collect)))

# Records and free functions: the types with their own code in C, and tables that every thread reads.
info, look = output_info(Output.VRC_V2_JAW_OPEN), gaze_to_quaternion(0.1, 0.2)


def records():
    assert output_info(Output.VRC_V2_JAW_OPEN) == info and unified_expressions() == FACE
    new = gaze_to_quaternion(0.1, 0.2)
    assert new == look and hash(new) == hash(look) and repr(new) == repr(look) and new != gaze_to_quaternion(0.3, 0.2)
    assert ConnectionConfig.defaults().with_smoothing(0.5, 0.5) == ConnectionConfig.defaults().with_smoothing(0.5, 0.5)
    poll_log(10)
    assert now_ns() <= now_ns()


together("records", spread(("records", records)))

# The same list, and other threads change it. A wrong length is an error of the library, never a crash.
router = Router()
common, numbers = [0.5] * len(FACE), array.array("f", [0.5] * len(FACE))
sources = [router.add_source(FACE) for _ in range(4)]
router.connect_livelink("127.0.0.1:9", LivelinkOptions.defaults())


def change():
    common[:] = [random.random() for _ in FACE]
    common.append(0.25)
    del common[len(FACE):]
    common.clear()
    common.extend([0.5] * len(FACE))
    for i in range(len(numbers)):
        numbers[i] = random.random()


together("a list that changes", spread(*[("submit", lambda s=s: router.submit(s, common)) for s in sources], ("change", change),
                                       ("submit array", lambda: router.submit(sources[0], numbers)), ("change", change)),
         allowed=[ErrorCode.INVALID_ARGUMENT])


class Endless:
    """Has no length, and never ends."""

    def __len__(self):
        return -1

    def __getitem__(self, place):
        return 0.5


for wrong, error in ((5, TypeError), (Endless(), ValueError)):  # the same as with the GIL
    try:
        router.submit(sources[0], wrong)
    except error as found:
        assert error is ValueError or "expected sequence" in str(found), found
    else:
        raise AssertionError(f"{wrong} is not a frame")
router.shutdown()

# One router with everything at once: frames, settings, callbacks that are replaced while they run, connections that come and go.
router, alive, answered = Router(), weakref.WeakSet(), collections.Counter()


class Answer:
    """The library keeps it as long as it may call it. `alive` shows if it lets it go."""

    def __init__(self, kind):
        self.kind = kind
        alive.add(self)

    def __call__(self, request):
        answered[self.kind] += 1
        if self.kind == "filter":
            return Decision.ALLOW if request.name == name else Decision.DENY
        assert request.avatar_id
        router.connections()
        if random.random() < 0.1:
            raise ValueError("from a callback")
        return ONLY


def new_callbacks():
    router.set_avatar_configurator(callback(Answer("avatar")))
    router.set_connection_filter(callback(Answer("filter")))
    if random.random() < 0.2:
        router.clear_avatar_configurator(), router.clear_connection_filter()
    time.sleep(0.001)


sources = [router.add_source(FACE) for _ in range(4)]
router.set_avatar_configurator(callback(Answer("avatar")))
game = router.connect_vrchat(osc, oscquery, OPTIONS)
end = time.monotonic() + 10
while not router.outputs(game):
    assert time.monotonic() < end, "no avatar"
    time.sleep(0.01)


def settings():
    router.configure(game, random.choice([ONLY, ConnectionConfig.defaults()]))
    assert router.config(game).disabled in (ONLY.disabled, [])
    router.set_chain([Parameter.JAW_OPEN], random.choice([[], [Step.one_euro(1.0, 0.0, 1.0)]]))
    assert len(router.chain(Parameter.JAW_OPEN)) < 2
    router.clear([Parameter.JAW_OPEN]), router.clear_all()
    router.start_test(game, Output.VRC_V2_JAW_OPEN), router.stop_test(game)


def look_at():
    assert game in [c.id for c in router.connections()]
    router.outputs(game), router.osc_nodes(game), router.poll_events(100), router.diagnostics(game), router.config(game)


def come_and_go():
    connection = router.connect_livelink(f"127.0.0.1:{random.randint(1, 999)}", LivelinkOptions.defaults())  # nobody listens there, above all not the game
    router.submit(sources[0], [0.5] * len(FACE))
    router.disconnect(connection)


def avatars():
    router.osc_write(game, [OscWrite("/avatar/change", [OscValueText(random.choice(["avtr_x", "avtr_y"]))])])
    time.sleep(0.05)


def read():
    async def several():
        answers = await asyncio.gather(*[router.osc_read(game, "/avatar/parameters/v2/JawOpen", random.choice([1, 500])) for _ in range(4)])
        assert all(isinstance(a.status, OscReadStatus) for a in answers)
        late = asyncio.ensure_future(router.osc_read(game, "/avatar/parameters/v2/JawOpen", 500))
        await asyncio.sleep(random.random() / 1000)
        late.cancel()  # while a thread of the library answers
        try:
            await late
        except asyncio.CancelledError:
            pass

    asyncio.run(several())


def write():
    router.osc_write_unchecked(game, [OscWrite("/avatar/parameters/v2/JawOpen", [OscValueFloat32(random.random())])])
    time.sleep(0.001)


together("one router", spread(
    *[("submit", lambda s=s: router.submit(s, [random.random()] * len(FACE))) for s in sources], ("settings", settings), ("look", look_at),
    ("callbacks", new_callbacks), ("come and go", come_and_go), ("avatars", avatars), ("read", read), ("write", write), ("collect", collect)),
    seconds=2 * SECONDS, allowed=[ErrorCode.QUEUE_FULL, ErrorCode.NOT_FOUND, ErrorCode.ADDRESS_IN_USE])
assert answered["avatar"] > 0, "no callback ran"
print(f"  callbacks ran: {dict(answered)}")
router.clear_avatar_configurator(), router.clear_connection_filter()
router.shutdown()

# An answer that comes after its loop was closed: nobody gets it, and nobody hears about it either.
late = Router()
server = socket.create_server(("127.0.0.1", 0))  # takes questions and never answers
silent = late.connect_vrchat("127.0.0.1:9", f"127.0.0.1:{server.getsockname()[1]}", OPTIONS)
unheard, sys.unraisablehook = [], lambda problem: unheard.append(repr(problem.exc_value))
loop = asyncio.new_event_loop()
task = loop.create_task(late.osc_read(silent, "/avatar/parameters/v2/JawOpen", 300))
loop.run_until_complete(asyncio.sleep(0.02))
assert not task.done()
loop.close()
time.sleep(0.6)
assert not unheard, unheard
late.shutdown()
sys.unraisablehook = sys.__unraisablehook__
task._log_destroy_pending = False  # that one is our own fault
server.close()
del task, loop, late

# All threads use one router while several of them shut it down, and the last one that has it frees it.
def short_life():
    victim, start = Router(), threading.Barrier(6)
    source = victim.add_source(FACE)
    victim.set_avatar_configurator(callback(Answer("avatar")))
    connection = victim.connect_vrchat(osc, oscquery, OPTIONS)

    def use(router, job):
        start.wait()
        try:
            for _ in range(20):
                job(router)
        except RouterErrorException as error:
            if error.error.code not in (ErrorCode.CLOSED, ErrorCode.NOT_FOUND):
                wrong.append(error)
        except Exception as error:
            wrong.append(error)

    wrong = []
    jobs = [lambda r: r.shutdown()] * 2 + [lambda r: r.submit(source, [0.5] * len(FACE))] * 2 + [lambda r: r.config(connection), lambda r: r.poll_events(9)]
    threads = [threading.Thread(target=use, args=(victim, job)) for job in jobs]
    del victim
    for thread in threads:
        thread.start()
    for thread in threads:
        thread.join()
    assert not wrong, wrong


together("shutdown", [("router", short_life)] * max(2, THREADS // 4))

# Nothing may keep a callback of a router that is gone.
del router
end = time.monotonic() + 10
while len(alive) and time.monotonic() < end:
    gc.collect()
    time.sleep(0.02)
assert not len(alive), f"{len(alive)} callbacks were never freed"

# A program that ends while its threads and the callbacks are in the middle of calls.
PROGRAM = """
import sys, threading, time
from blendshape_router import *
router, face = Router(), unified_expressions()
source = router.add_source(face)
router.set_avatar_configurator(callback(lambda request: ConnectionConfig.defaults()))
game = router.connect_vrchat(sys.argv[1], sys.argv[2], VrchatOptions(avatar_poll_ms=50))
started = threading.Barrier(9)
def work(job):
    started.wait()
    while True:
        job()
def life():
    r = Router()
    r.connect_vrchat(sys.argv[1], sys.argv[2], VrchatOptions(avatar_poll_ms=50))
jobs = [lambda: router.submit(source, [0.5] * 88)] * 3 + [lambda: router.poll_events(9), lambda: router.config(game), life]
jobs += [lambda: router.set_avatar_configurator(callback(lambda request: ConnectionConfig.defaults())), lambda: gaze_to_quaternion(0.1, 0.2)]
for job in jobs:
    threading.Thread(target=work, args=(job,), daemon=True).start()
started.wait()
time.sleep(float(sys.argv[3]))
"""
# With the GIL every program must end. Without it Python itself can wait for ever here, also without our library: it stops a thread that has
# just got a lock, and then needs this lock. https://github.com/python/cpython/pull/164800 has a comment with a short example. So a program
# may hang there, but not most of them, and a crash or an error is a mistake everywhere.
faulthandler.dump_traceback_later(600, exit=True)
hanging, turns = 0, max(1, round(SECONDS))
for turn in range(turns):
    programs = [subprocess.Popen([sys.executable, "-W", "error", "-c", PROGRAM, osc, oscquery, str(random.random() / 5)],
                                 stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) for _ in range(6)]
    end = time.monotonic() + 60
    for program in programs:
        try:
            text = program.communicate(timeout=max(1.0, end - time.monotonic()))[0]
        except subprocess.TimeoutExpired:
            program.kill()
            program.communicate()
            hanging += 1
            assert free_threaded, "a program does not end"
            continue
        assert (program.returncode, text) == (0, ""), (hex(program.returncode & 0xFFFFFFFF), text[-3000:])
faulthandler.cancel_dump_traceback_later()
assert hanging < 3 * turns, f"{hanging} of {6 * turns} programs do not end: too many for the mistake of Python"
print(f"python threads ok, {'without' if free_threaded else 'with'} the GIL" + (f", Python did not end {hanging} programs" if hanging else ""))
