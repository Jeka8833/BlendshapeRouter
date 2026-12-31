"""Changes the generated `_native.c`, so that a program can end while a `Router` still works. Its threads run until the process ends, but:
- BoltFFI 0.33.2 unloads the library together with the module. The threads would run in memory that is not there any more.
- A thread that calls Python after the end of Python breaks the process. So `_end_callbacks` closes the way into Python, see `_extras.py`.
Stops if the code of BoltFFI looks different after an update."""
import pathlib
import re
import sys

path = pathlib.Path(sys.argv[1])
text = path.read_text("utf-8")


def change(old, new):
    global text
    assert text.count(old) == 1, f"_native.c of BoltFFI has changed: {old}"
    text = text.replace(old, new)


change("    boltffi_python_release_host_state();\n    boltffi_python_unload_library();\n", "    boltffi_python_release_host_state();\n")
include = '#include "../boltffi.h"\n'
change(include, include + """#include <stdatomic.h>

/* Own code, see extras/python/clean_end.py. How many threads of the library are in Python or wait for it, and the thread that ends Python. */
static atomic_long blendshape_router_inside = 0;
static atomic_ulong blendshape_router_last_thread = 0;

/* The order is important: either this thread sees the end, or `_end_callbacks` sees this thread. The last thread still frees objects. */
static int blendshape_router_enter_python(void) {
    unsigned long last_thread;
    atomic_fetch_add(&blendshape_router_inside, 1);
    last_thread = atomic_load(&blendshape_router_last_thread);
    if (last_thread == 0 || last_thread == PyThread_get_thread_ident()) {
        return 1;
    }
    atomic_fetch_sub(&blendshape_router_inside, 1);
    return 0;
}

static PyObject *blendshape_router_end_callbacks(PyObject *self, PyObject *nothing) {
    (void)self;
    (void)nothing;
    atomic_store(&blendshape_router_last_thread, PyThread_get_thread_ident());
    return PyLong_FromLong(atomic_load(&blendshape_router_inside));
}
""")
methods = "static PyMethodDef boltffi_python_methods[] = {\n"
change(methods, methods + '    {"_end_callbacks", blendshape_router_end_callbacks, METH_NOARGS, NULL},\n')
# A program with Python inside can start it again.
start = "PyMODINIT_FUNC PyInit__native(void) {\n"
change(start, start + "    atomic_store(&blendshape_router_last_thread, 0);\n")

# Every function that a thread of the library calls, by its type: what it does when Python has ended.
ANSWERS = {
    "void": "return;",
    "uint64_t": "return handle;",  # a copy of a callback
    "FfiFallible": """{
        static const char message[] = "Python has ended";
        return_fallible.outcome = 1;
        return_fallible.error = boltffi_python_boltffi_callback_error((const uint8_t *)message, sizeof message - 1);
        return return_fallible;
    }""",
}
ENTER, LEAVE = "    PyGILState_STATE gil = PyGILState_Ensure();\n", "    PyGILState_Release(gil);\n"
function = re.compile(r"^static (void|uint64_t|FfiFallible)\w* boltffi_python_\w+\([^;{]*\) \{\n(?:(?!^\}).*\n)*?" + re.escape(ENTER), re.M)
text, count = function.subn(
    lambda m: m[0].replace(ENTER, f"    if (!blendshape_router_enter_python()) {ANSWERS[m[1]]}\n{ENTER}"), text)
assert count == text.count("PyGILState_Ensure()") == text.count(LEAVE) > 0, "_native.c of BoltFFI has changed: PyGILState_Ensure"
text = text.replace(LEAVE, LEAVE + "    atomic_fetch_sub(&blendshape_router_inside, 1);\n")
path.write_text(text, "utf-8", newline="\n")
