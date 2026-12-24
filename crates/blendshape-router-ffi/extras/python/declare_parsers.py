"""Declares the functions that read enums at the top of the generated `_native.c`. BoltFFI 0.33.1 calls them in the methods of records and
defines them later. MSVC allows that, gcc and clang do not. Stops if the code of BoltFFI looks different after an update."""
import pathlib
import re
import sys

path = pathlib.Path(sys.argv[1])
text = path.read_text("utf-8")
parsers = re.findall(r"(?m)^(static int boltffi_python_parse_\w+\(PyObject \*value, ___\w+ \*out\)) \{$", text)
include = '#include "../boltffi.h"\n'  # it has the types of the enums
assert parsers and text.count(include) == 1, "_native.c of BoltFFI has changed"
path.write_text(text.replace(include, include + "\n" + "".join(f"{p};\n" for p in parsers)), "utf-8", newline="\n")
