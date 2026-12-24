"""Adds the call of `VersionCheck` to the generated class `Native`, after the native library is loaded. Stops if the code of BoltFFI
looks different after an update."""
import pathlib
import sys

path = pathlib.Path(sys.argv[1])
text = path.read_text("utf-8")
end = "    }\n\n    private Native() {}"
assert text.count(end) == 1 and "VersionCheck" not in text, "the class Native of BoltFFI has changed"
path.write_text(text.replace(end, "        VersionCheck.run();\n" + end), "utf-8", newline="\n")
