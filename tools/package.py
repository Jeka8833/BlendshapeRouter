"""Everything about the packages that BoltFFI does not know: names, descriptions, licences. Works on Windows, Linux and macOS.

package.py version             the version from Cargo.toml
package.py texts               the README of every package, the files for agents and the licences, into target/package
package.py python VARIANT      the metadata of the Python package, after `boltffi pack python`
package.py maven VARIANT       a Maven project in target/package/maven-VARIANT from dist/VARIANT/java. Every folder in
                               dist/VARIANT/java/native is one platform
"""
import json
import pathlib
import re
import shutil
import subprocess
import sys
from xml.sax.saxutils import escape

ROOT = pathlib.Path(__file__).resolve().parent.parent
FFI = ROOT / "crates/blendshape-router-ffi"
OUT = ROOT / "target/package"
SUFFIX = {"full": "", "vrcft": "-vrcft", "general": "-general"}
ABOUT = {
    "full": "All programs.",
    "vrcft": "Only VRChat and ChilloutVR, with the calculation without network.",
    "general": "Only iFacialMocap, MeowFace, FoxyFace, Live Link Face and Project Babble.",
}
README = {"full": "README.md", "vrcft": "crates/blendshape-router-vrcft/README.md", "general": "crates/blendshape-router-general/README.md"}
LANGUAGES = {"csharp": "C#", "java": "Java", "python": "Python"}
PLATFORMS = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
             "x86_64-apple-darwin", "aarch64-apple-darwin"]
ALLOWED = {"MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-3-Clause", "ISC", "Unicode-3.0"}

# For setup.py of Python. The system libraries: cargo rustc -p blendshape-router-ffi --crate-type staticlib -- --print native-static-libs
LINK = r"""if sys.platform == "win32":
    # /MT as in .cargo/config.toml: the C runtime goes into the file.
    extension_compile_args = [\1, "/MT"]
    library, link_args = "blendshape_router_ffi.lib", []
    libraries = ["kernel32", "ntdll", "userenv", "ws2_32", "dbghelp", "synchronization"]
elif sys.platform == "darwin":
    extension_compile_args = []
    library, link_args = "libblendshape_router_ffi.a", ["-Wl,-dead_strip", "-Wl,-exported_symbol,_PyInit__native"]
    libraries = ["iconv"]
else:
    extension_compile_args = []
    library, link_args = "libblendshape_router_ffi.a", ["-Wl,--gc-sections", "-Wl,--exclude-libs,ALL", "-Wl,-s"]
    libraries = ["gcc_s", "util", "rt", "pthread", "m", "dl"]
# Without the GIL there is no stable ABI that we could use: every version of Python needs its own wheel.
stable_abi = not sysconfig.get_config_var("Py_GIL_DISABLED")
"""


def metadata():
    call = ["cargo", "metadata", "--format-version", "1", "--locked", "--manifest-path", str(ROOT / "Cargo.toml")]
    call += [f"--filter-platform={p}" for p in PLATFORMS]
    return json.loads(subprocess.run(call, check=True, capture_output=True).stdout)


def package(data):
    """Cargo fills in the values of the workspace."""
    return next(p for p in data["packages"] if p["name"] == "blendshape-router-ffi")


def third_party(data):
    """The licences of all crates that are linked into the library, on every platform."""
    packages = {p["id"]: p for p in data["packages"]}
    nodes = {n["id"]: n for n in data["resolve"]["nodes"]}
    todo, found = [package(data)["id"]], set()
    while todo:
        for dependency in nodes[todo.pop()]["deps"]:
            if any(k["kind"] is None for k in dependency["dep_kinds"]) and dependency["pkg"] not in found:
                found.add(dependency["pkg"])
                todo.append(dependency["pkg"])
    texts, wrong = {}, []
    for p in sorted((packages[i] for i in found if packages[i]["source"]), key=lambda p: (p["name"], p["version"])):
        # Of "MIT OR X" we take MIT. "A AND B" needs both.
        choice = (p["license"] or "").replace("/", " OR ")
        parts = [[x.strip(" ()") for x in part.split(" OR ")] for part in choice.split(" AND ")]
        taken = ["MIT" if "MIT" in part else next((x for x in part if x in ALLOWED), None) for part in parts]
        if None in taken:
            wrong.append(f"{p['name']}: {p['license']}")
            continue
        folder = pathlib.Path(p["manifest_path"]).parent
        files = [f for f in sorted(folder.iterdir()) if f.is_file() and re.match(r"(?i)licen[sc]e|copying|copyright|notice|unlicense", f.name)]
        if len(files) > 1 and taken == ["MIT"]:
            files = [f for f in files if re.search(r"(?i)mit|notice|copyright", f.name)] or files
        text = "\n\n".join(f.read_text("utf-8", errors="replace").replace("\r\n", "\n").strip() for f in files)
        text = text or f"No file in the crate. {p['license']}, {', '.join(p['authors']) or 'the authors of ' + p['name']}, {p['repository']}"
        texts.setdefault(text, []).append(f"{p['name']} {p['version']}: {' AND '.join(taken)}")
    assert not wrong, f"licences that nobody has looked at: {wrong}"
    line = "=" * 100
    return "Crates that are linked into BlendshapeRouter, with their licences.\n" + "".join(
        f"\n{line}\n" + "\n".join(names) + f"\n{line}\n{text}\n" for text, names in texts.items())


def readme(variant, language, p):
    """The README of a package has only its own language, and only Markdown: many editors do not show HTML. The links lead to the tag of
    the version, so an old package keeps its pictures."""
    source = ROOT / README[variant]
    text = re.sub(r"(?s)<!-- only GitHub -->\n.*?<!-- /only GitHub -->\n+", "", source.read_text("utf-8"))
    text = re.sub(r"(?ms)^<details(?: open)?>\n<summary><b>(.+?)</b></summary>\n+(.*?)^</details>\n\n?",
                  lambda m: m[2] if m[1] == LANGUAGES[language] else "", text)

    def link(match):
        path, sign, place = match[1].partition("#")
        file = (source.parent / path).resolve()
        assert file.exists(), f"{README[variant]}: {path} does not exist"
        place = f"v{p['version']}/{file.relative_to(ROOT).as_posix()}{sign}{place}"
        if file.suffix in (".svg", ".webp"):
            return f"]({p['repository'].replace('//github.com/', '//raw.githubusercontent.com/')}/{place})"
        return f"]({p['repository']}/{'tree' if file.is_dir() else 'blob'}/{place})"

    text = re.sub(r"\]\((?!https?:|#)([^)\s]+)\)", link, text)
    wrong = re.findall(r"</?[a-z]+[ >].*|<!--.*", re.sub(r"(?ms)^```.*?^```", "", text))
    assert not wrong and f"\n```{language}\n" in text, f"{README[variant]}: {wrong or 'no code for ' + language}"
    return text


def texts():
    data = metadata()
    OUT.mkdir(parents=True, exist_ok=True)
    for variant in README:
        for language in LANGUAGES:
            folder = OUT / "readme" / variant / language
            folder.mkdir(parents=True, exist_ok=True)
            (folder / "README.md").write_text(readme(variant, language, package(data)), "utf-8", newline="\n")
    # A coding agent looks into the installed package. `development` is only for this repository.
    shutil.rmtree(OUT / "agents", ignore_errors=True)
    shutil.copytree(ROOT / "agents", OUT / "agents", ignore=shutil.ignore_patterns("development.md"))
    text = (ROOT / "AGENTS.md").read_text("utf-8")
    text, count = re.subn(r"(?m)^\| Change this repository.*\n", "", text)
    assert count == 1, "the table of AGENTS.md has changed"
    (OUT / "AGENTS.md").write_text(text, "utf-8", newline="\n")
    licences = OUT / "licenses"
    shutil.rmtree(licences, ignore_errors=True)
    shutil.copytree(ROOT / "licenses", licences / "licenses")
    for name in ("LICENSE", "NOTICE.md"):
        shutil.copy(ROOT / name, licences / name)
    (licences / "THIRD_PARTY_LICENSES.txt").write_text(third_party(data), "utf-8", newline="\n")


def python(variant):
    p, folder = package(metadata()), FFI / "dist" / variant / "python"
    setup = (folder / "setup.py").read_text("utf-8")
    for key in ("name", "version", "python_requires"):  # these are in pyproject.toml now
        setup, count = re.subn(rf"(?m)^    {key}=.*\n", "", setup)
        assert count == 1, f"setup.py of BoltFFI has changed: {key}"
    # The library of Rust is linked into `_native`, see extras/python/one_file.py: no other file with machine code, and one wheel for every Python.
    for old, new in (
        (r'"\*\.dll", "\*\.dylib", "\*\.so"\]', '"AGENTS.md", "agents/*.md"]'),
        (r"(?m)^extension_compile_args = \[(.*?)\] if .*\n", LINK),
        (r"(?m)^( +)extra_compile_args=.*\n", r"\g<0>\1extra_objects=[library],\n\1libraries=libraries,\n\1extra_link_args=link_args,\n"
         r'\1define_macros=[("Py_LIMITED_API", "0x030B0000")] if stable_abi else [],\n\1py_limited_api=stable_abi,\n'),
        (r"(?m)^    zip_safe=False,\n", r'\g<0>    options={"bdist_wheel": {"py_limited_api": "cp311"}} if stable_abi else {},\n'),
        (r"(?m)^import sys\n", "import sys\nimport sysconfig\n"),
    ):
        setup, count = re.subn(old, new, setup)
        assert count == 1, f"setup.py of BoltFFI has changed: {old}"
    (folder / "setup.py").write_text(setup, "utf-8", newline="\n")
    shutil.copy(OUT / "readme" / variant / "python/README.md", folder)
    shutil.copy(OUT / "AGENTS.md", folder / "blendshape_router")
    shutil.copytree(OUT / "agents", folder / "blendshape_router/agents", dirs_exist_ok=True)
    licences = sorted(f.relative_to(OUT / "licenses").as_posix() for f in (OUT / "licenses").rglob("*") if f.is_file())
    shutil.copytree(OUT / "licenses", folder, dirs_exist_ok=True)
    urls = {"Documentation": p["homepage"], "Repository": p["repository"], "Issues": f"{p['repository']}/issues", "Releases": f"{p['repository']}/releases"}
    quote = json.dumps  # a string of JSON is a string of TOML
    lines = [
        "[build-system]", 'requires = ["setuptools>=77"]', 'build-backend = "setuptools.build_meta"', "", "[project]",
        f'name = "blendshape-router{SUFFIX[variant]}"', f"version = {quote(p['version'])}",
        f"description = {quote(p['description'] + '. ' + ABOUT[variant])}", 'readme = "README.md"', 'requires-python = ">=3.11"',
        f"license = {quote(p['license'])}", f"license-files = {quote(licences)}",
        f"authors = [{', '.join(f'{{ name = {quote(a)} }}' for a in p['authors'])}]",
        'keywords = ["vrchat", "face tracking", "osc", "unified expressions", "live link"]',
        'classifiers = ["Programming Language :: Python :: 3 :: Only", "Programming Language :: Rust", "Topic :: Multimedia"]',
        "", "[tool.setuptools]", "include-package-data = false",
        "", "[project.urls]", *(f"{k} = {quote(v)}" for k, v in urls.items()),
    ]
    (folder / "pyproject.toml").write_text("\n".join(lines) + "\n", "utf-8", newline="\n")


def maven(variant):
    p, java = package(metadata()), FFI / "dist" / variant / "java"
    folder = OUT / f"maven-{variant}"
    shutil.rmtree(folder, ignore_errors=True)
    shutil.copytree(java / "io", folder / "src/main/java/io")
    shutil.copytree(java / "native", folder / "src/main/resources/native")
    shutil.copytree(OUT / "licenses", folder / "src/main/resources/META-INF")
    for file in (OUT / "readme" / variant / "java/README.md", OUT / "AGENTS.md"):
        shutil.copy(file, folder / "src/main/resources/META-INF")
    shutil.copytree(OUT / "agents", folder / "src/main/resources/META-INF/agents")
    values = {
        "ARTIFACT": f"blendshape-router{SUFFIX[variant]}", "VERSION": p["version"], "DESCRIPTION": f"{p['description']}. {ABOUT[variant]}",
        "LICENSE": p["license"], "AUTHOR": p["authors"][0], "URL": p["repository"],
        # GitHub Packages wants small letters.
        "PACKAGES": p["repository"].replace("https://github.com/", "https://maven.pkg.github.com/").lower(),
    }
    pom = (FFI / "extras/java/pom.xml").read_text("utf-8")
    pom = re.sub(r"@(\w+)@", lambda m: escape(values[m[1]]), pom)
    (folder / "pom.xml").write_text(pom, "utf-8", newline="\n")


if __name__ == "__main__":
    command, *arguments = sys.argv[1:]
    if command == "version":
        print(package(metadata())["version"])
    else:
        {"texts": texts, "python": python, "maven": maven}[command](*arguments)
