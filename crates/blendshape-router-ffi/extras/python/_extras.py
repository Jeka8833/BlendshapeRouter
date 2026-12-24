"""Small hand-written additions to the generated bindings. Only conversions, no logic, and a clean end of the program."""
import atexit
import threading
import time

_changed = threading.Condition()
_running, _ended = 0, None  # callbacks that run now, and when the last one has ended


@atexit.register
def _wait_for_callbacks():
    """Python stops every other thread that wants to run its code after this. On Linux the whole program breaks with an error if
    that happens in a callback. A callback has 2 s for its answer."""
    with _changed:
        _changed.wait_for(lambda: _running == 0, 2)
    if _ended is not None:  # the way back from the callback into the library needs Python for a moment too
        time.sleep(max(0.0, _ended + 0.1 - time.monotonic()))


class _Callback:
    __slots__ = ("_function",)

    def __init__(self, function):
        self._function = function

    def on_connection(self, request):
        global _running, _ended
        with _changed:
            _running += 1
        try:
            # BoltFFI expects (success, value). An exception is reported by BoltFFI itself.
            return True, self._function(request)
        finally:
            with _changed:
                _running, _ended = _running - 1, time.monotonic()
                _changed.notify_all()

    on_avatar = on_connection


def callback(function):
    """Turns a function into a callback object for ``Router``.

    ``router.set_connection_filter(callback(lambda request: Decision.ALLOW))``
    """
    return _Callback(function)


def check_version(binding, native):
    """Both parts must come from one package: a file of another version could do something else."""
    if native != binding:
        raise ImportError(
            f"blendshape_router: the Python part has the version {binding}, the native library {native}. "
            "Install the package again."
        )
