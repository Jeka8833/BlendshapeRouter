"""Everything about the packages that BoltFFI does not know: names, descriptions, licences. Works on Windows, Linux and macOS.

package.py version             the version from Cargo.toml
package.py texts               the files for agents and the licences for the packages, into target/package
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
PLATFORMS = ["x86_64-pc-windows-msvc", "aarch64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-unknown-linux-gnu",
             "x86_64-apple-darwin", "aarch64-apple-darwin"]
ALLOWED = {"MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-3-Clause", "ISC", "Unicode-3.0"}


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


def texts():
    data = metadata()
    OUT.mkdir(parents=True, exist_ok=True)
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
    setup, count = re.subn(r'"\*\.so"\]', '"*.so", "AGENTS.md", "agents/*.md"]', setup)
    assert count == 1, "setup.py of BoltFFI has changed: package_data"
    (folder / "setup.py").write_text(setup, "utf-8", newline="\n")
    shutil.copy(OUT / "AGENTS.md", folder / "blendshape_router")
    shutil.copytree(OUT / "agents", folder / "blendshape_router/agents", dirs_exist_ok=True)
    licences = sorted(f.relative_to(OUT / "licenses").as_posix() for f in (OUT / "licenses").rglob("*") if f.is_file())
    shutil.copytree(OUT / "licenses", folder, dirs_exist_ok=True)
    urls = {"Repository": p["repository"], "Issues": f"{p['repository']}/issues", "Releases": f"{p['repository']}/releases"}
    quote = json.dumps  # a string of JSON is a string of TOML
    lines = [
        "[build-system]", 'requires = ["setuptools>=77"]', 'build-backend = "setuptools.build_meta"', "", "[project]",
        f'name = "blendshape-router{SUFFIX[variant]}"', f"version = {quote(p['version'])}",
        f"description = {quote(p['description'] + '. ' + ABOUT[variant])}", 'readme = "blendshape_router/AGENTS.md"', 'requires-python = ">=3.11"',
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
    shutil.copy(OUT / "AGENTS.md", folder / "src/main/resources/META-INF")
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
