"""Small hand-written additions to the generated bindings. Only conversions, no logic."""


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
