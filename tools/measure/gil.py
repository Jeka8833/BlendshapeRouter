"""How long every method stops other Python threads, because they wait for the GIL.

One thread counts all the time while the main thread calls the library. Prints the longest pause of the counter during the calls.
Then several threads call the library at once to show that they do not block each other forever.
"""
import asyncio
import socket
import sys
import threading
import time

from blendshape_router import *  # noqa: F403

sys.setswitchinterval(0.0005)
running = True
longest = [0.0]  # A new list for every measurement, so the counting thread cannot bring an old value back.


def count():
    last = time.perf_counter()
    while running:
        place = longest
        now = time.perf_counter()
        if now - last > place[0]:
            place[0] = now - last
        last = now


def measure(name, body, repeat=200):
    global longest
    times = []
    time.sleep(0.02)
    longest = [0.0]
    for _ in range(repeat):
        start = time.perf_counter()
        body()
        times.append(time.perf_counter() - start)
    time.sleep(0.002)
    times.sort()
    print(f"| `{name}` | {times[repeat // 2] * 1e6:.0f} | {times[repeat * 99 // 100] * 1e6:.0f} | {longest[0] * 1000:.2f} |")


# A server that accepts and never answers.
silent = socket.socket()
silent.bind(("127.0.0.1", 0))
silent.listen(50)
receiver = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
receiver.bind(("127.0.0.1", 0))
osc, http = (f"127.0.0.1:{s.getsockname()[1]}" for s in (receiver, silent))

router = Router()
source = router.add_source(unified_expressions())
values = [0.5] * 88
chain = [Step.noise_filter(0.02), Step.one_euro(1.0, 1.0, 1.0)]
router.set_chain(unified_expressions(), chain)
connections = [router.connect_babble(osc, BabbleOptions.defaults()) for _ in range(3)]
vrchat = router.connect_vrchat(osc, http, VrchatOptions.defaults())
one = ConnectionConfig.defaults()
other = one.with_disabled([Output.BABBLE_V2_JAW_OPEN], OutputPart.WHOLE, DisableMode.REMOVE)
calculator = VrchatCalculator()
calculator.set_avatar([AvatarParameter(f"/avatar/parameters/v2/{p.name.title().replace('_', '')}", OscType.FLOAT32)
                       for p in unified_expressions()[::2]], one)
shapes = calculator.add_source(unified_expressions())
turn = iter(range(10**9))

counter = threading.Thread(target=count)
counter.start()
print("| Call | p50, us | p99, us | Longest stop of the other thread, ms |\n|---|---|---|---|")
measure("time.sleep(0.001), to compare", lambda: time.sleep(0.001))
measure("submit, 88 shapes, 2 steps, 4 connections", lambda: router.submit(source, values), 2000)
measure("VrchatCalculator.calculate", lambda: calculator.calculate(shapes, [next(turn) * 37 % 100 / 100] * 88), 2000)
measure("configure", lambda: router.configure(connections[0], other if next(turn) % 2 else one))
measure("set_chain, 88 shapes", lambda: router.set_chain(unified_expressions(), chain))
measure("clear_all", router.clear_all)
measure("start_test, stop_test", lambda: (router.start_test(connections[0], Output.BABBLE_V2_JAW_OPEN), router.stop_test(connections[0])))
measure("poll_events, connections, diagnostics", lambda: (router.poll_events(10), router.connections(), router.diagnostics(connections[0])))
measure("osc_nodes", lambda: router.osc_nodes(vrchat))
measure("osc_write_unchecked", lambda: router.osc_write_unchecked(vrchat, [OscWrite("/x", [OscValueInt32(1)])]))
for name, options in (("ifacialmocap", IfacialmocapOptions), ("meowface", MeowfaceOptions), ("foxyface", FoxyfaceOptions),
                      ("livelink", LivelinkOptions), ("babble", BabbleOptions)):
    connect = getattr(router, f"connect_{name}")
    measure(f"connect_{name}, disconnect", lambda: router.disconnect(connect(osc, options.defaults())), 50)
measure("discover_meowface, stop_discovery", lambda: (router.discover_meowface(MeowfaceOptions.defaults()),
                                                      router.stop_discovery(Protocol.MEOWFACE)), 50)
measure("discover_foxyface, stop_discovery", lambda: (router.discover_foxyface(FoxyfaceOptions.defaults()),
                                                      router.stop_discovery(Protocol.FOXYFACE)), 50)


async def read():
    assert (await router.osc_read(vrchat, "/x", 300)).status == OscReadStatus.NO_CONNECTION


measure("asyncio.run(asyncio.sleep(0.3)), to compare", lambda: asyncio.run(asyncio.sleep(0.3)), 5)
measure("osc_read, the game does not answer for 0.3 s", lambda: asyncio.run(read()), 5)
measure("shutdown", router.shutdown, 1)
running = False
counter.join()

# Many threads at once, with callbacks into Python.
router = Router()
router.set_connection_filter(callback(lambda r: Decision.DENY))
router.discover_vrchat(VrchatOptions.defaults())
source = router.add_source(unified_expressions())
connection = router.connect_babble(osc, BabbleOptions.defaults())


def work():
    end = time.monotonic() + 3
    while time.monotonic() < end:
        router.submit(source, values)
        router.configure(connection, one)
        router.poll_events(10)


threads = [threading.Thread(target=work) for _ in range(8)]
[t.start() for t in threads]
[t.join(10) for t in threads]
assert not any(t.is_alive() for t in threads), "blocked"
router.shutdown()
print("8 threads for 3 s: ok")
