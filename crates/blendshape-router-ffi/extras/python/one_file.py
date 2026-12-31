"""Changes the generated `_native.c` and `__init__.py`, so that one file, `_native`, is enough for every version of Python:
- BoltFFI 0.33.1 opens the Rust library by its path while the program runs. PyInstaller and Nuitka look only at what a file is linked with, so they
  left the library out. Now it is linked into `_native`, and there is no second file that could be lost.
- Only the stable ABI is used (`Py_LIMITED_API` in setup.py, see tools/package.py), so one wheel works with Python 3.11 and everything newer.
Runs after `boltffi pack python`, because BoltFFI builds without our setup.py. Stops if the code of BoltFFI looks different after an update."""
import pathlib
import re
import sys

package = pathlib.Path(sys.argv[1])


def change(text, pattern, new, count=1):
    """`count` None: at least one."""
    text, found = re.subn(pattern, new, text, flags=re.M)
    assert found == count or (count is None and found), f"the code of BoltFFI has changed, {found} times: {pattern}"
    return text


native = (package / "_native.c").read_text("utf-8")

# The functions are declared in boltffi.h, the linker finds them.
names = native.count("GetProcAddress(")
native = change(
    native,
    r'^#ifdef _WIN32\n    (?P<pointer>\w+) = \((?P<type>\w+)\)GetProcAddress\(boltffi_python_library_handle, "(?P<name>\w+)"\);\n'
    r'#else\n.*dlsym\(.*\n#endif\n    if \((?P=pointer) == NULL\) \{\n(?:        .*\n)+?    \}\n',
    r"    \g<pointer> = (\g<type>)\g<name>;\n", names)
native = change(native, r"^static void boltffi_python_unload_library\(void\) \{\n(?:.*\n)*?(?=static int boltffi_python_bind_symbols\(void\) \{\n)", "")
native = change(native, r"^#ifdef _WIN32\nstatic HMODULE boltffi_python_library_handle = NULL;\n#else\n.*\n#endif\n", "static int blendshape_router_ready = 0;\n")
native = change(native, r"boltffi_python_initialize_loader\(PyObject \*self, PyObject \*library_path\) \{\n    \(void\)self;\n"
                        r"    if \(boltffi_python_library_handle != NULL\) \{\n        Py_RETURN_NONE;\n    \}\n"
                        r"    if \(!boltffi_python_load_library\(library_path\)\) \{\n        return NULL;\n    \}\n",
                "boltffi_python_initialize_loader(PyObject *self, PyObject *nothing) {\n    (void)self;\n    (void)nothing;\n"
                "    if (blendshape_router_ready) {\n        Py_RETURN_NONE;\n    }\n")
native = change(native, r"(    if \(!boltffi_python_bind_host_state\(\)\) \{\n        return NULL;\n    \}\n)", r"\1    blendshape_router_ready = 1;\n")
native = change(native, r"(boltffi_python_initialize_loader, )METH_O,", r"\1METH_NOARGS,")
native = change(native, r"^#ifdef _WIN32\n#include <windows\.h>\n#else\n#include <dlfcn\.h>\n#endif\n", "")
assert not re.search(r"library_handle|load_library|dlopen|LoadLibrary", native), "the code of BoltFFI has changed: it still opens a library"

# These read the fields of a type, the stable ABI has functions for it.
native = change(native, r"\b(\w+)->tp_(alloc|free)\(", r"((\2func)PyType_GetSlot(\1, Py_tp_\2))(", None)
native = change(native, r"^#include <Python\.h>\n", """#include <Python.h>

/* Own code, see extras/python/one_file.py. Macros and functions that the stable ABI of Python 3.11 does not have. */
#define PyBytes_AS_STRING PyBytes_AsString
#define PyBytes_GET_SIZE PyBytes_Size
#define PyDict_GET_SIZE PyDict_Size
#define PyList_SET_ITEM PyList_SetItem
#define PyTuple_GET_ITEM PyTuple_GetItem
#define PyTuple_GET_SIZE PyTuple_Size
#define PyTuple_SET_ITEM PyTuple_SetItem
/* PySequence_Fast gives a list or a tuple. */
#define PySequence_Fast_GET_SIZE(sequence) (PyList_Check(sequence) ? PyList_Size(sequence) : PyTuple_Size(sequence))
#define PySequence_Fast_GET_ITEM(sequence, index) (PyList_Check(sequence) ? PyList_GetItem(sequence, index) : PyTuple_GetItem(sequence, index))
#define PyObject_CallOneArg(function, argument) PyObject_CallFunctionObjArgs(function, argument, NULL)
#define PyObject_Vectorcall blendshape_router_call

static PyObject *blendshape_router_call(PyObject *function, PyObject *const *values, size_t count, PyObject *names) {
    PyObject *result = NULL;
    PyObject *arguments = PyTuple_New((Py_ssize_t)count);
    (void)names; /* always NULL */
    if (arguments == NULL) {
        return NULL;
    }
    for (size_t index = 0; index < count; index++) {
        Py_INCREF(values[index]);
        PyTuple_SetItem(arguments, (Py_ssize_t)index, values[index]);
    }
    result = PyObject_CallObject(function, arguments);
    Py_DECREF(arguments);
    return result;
}

""")
assert all(call.endswith(", NULL)") for call in re.findall(r"= PyObject_Vectorcall\(.*\)", native)), "the code of BoltFFI has changed: names in a call"
(package / "_native.c").write_text(native, "utf-8", newline="\n")

python = (package / "__init__.py").read_text("utf-8")
python = change(python, r"^def _shared_library_filename\(\) -> str:\n(?:    .*\n)+\s*^_native\._initialize_loader\(.*\)\n", "_native._initialize_loader()\n")
python = change(python, r"^from pathlib import Path\n", "")
assert not re.search(r"\bPath\(", python), "the code of BoltFFI has changed: Path"
# While a program ends, Python can empty `_native` before it frees the objects. The process ends then anyway.
python = change(python, r"^(        if handle is not None)(:\n            self\._handle = None\n            )_native\.(\w+_release)\(handle\)\n",
                r'\1 and (release := getattr(_native, "\3", None)) is not None\2release(handle)\n', python.count('        handle = getattr(self, "_handle", None)\n'))
(package / "__init__.py").write_text(python, "utf-8", newline="\n")

# These would only make the wheel larger.
for file in [*package.glob("*.dll"), *package.glob("*.dylib"), *package.glob("*.so"), *package.glob("*.pyd")]:
    file.unlink()
