"""Small hand-written additions to the generated bindings. Only conversions, no logic, and a clean end of the program."""
import atexit
import time

from . import _native


@atexit.register
def _end_callbacks():
    """From now on no thread of the library goes into Python. Python stops such a thread while it ends, on Linux the whole program breaks
    with an error then, and a call after the end breaks the program everywhere. Callbacks that run now are finished first, they have 2 s
    for the answer."""
    end = time.monotonic() + 2
    while _native._end_callbacks() and time.monotonic() < end:
        time.sleep(0.001)


class _Callback:
    __slots__ = ("_function",)

    def __init__(self, function):
        self._function = function

    def on_connection(self, request):
        # BoltFFI expects (success, value). An exception is reported by BoltFFI itself.
        return True, self._function(request)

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
