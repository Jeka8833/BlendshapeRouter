"""Looks for mistakes that would only be seen during a release.

check_release.py                       versions that must agree, and actions that are not pinned
check_release.py --packages FOLDER     the ready packages are complete: every platform"""
import os
import pathlib
import re
import sys
import tomllib
import zipfile

ROOT = pathlib.Path(__file__).resolve().parent.parent
CSHARP = {f"runtimes/{p}/native/{lib}" for p, lib in (
    ("win-x64", "blendshape_router_ffi.dll"), ("win-arm64", "blendshape_router_ffi.dll"),
    ("linux-x64", "libblendshape_router_ffi.so"), ("linux-arm64", "libblendshape_router_ffi.so"),
    ("osx-x64", "libblendshape_router_ffi.dylib"), ("osx-arm64", "libblendshape_router_ffi.dylib"))}
# No Java and no Python for Windows on ARM64: BoltFFI cannot do it.
JAVA = {"windows-x86_64", "linux-x86_64", "linux-aarch64", "darwin-x86_64", "darwin-arm64"}
# One wheel for Python 3.11 and everything newer, and one for each free-threaded version.
PYTHON = {(v, p) for v in ("cp311-abi3", "cp314-cp314t", "cp315-cp315t") for p in ("win_amd64", "manylinux_x86_64", "manylinux_aarch64", "macosx_x86_64", "macosx_arm64")}
SUFFIXES = {"": "", "vrcft": ".Vrcft", "general": ".General"}


def source():
    problems = []
    lock = tomllib.loads((ROOT / "Cargo.lock").read_text("utf-8"))["package"]
    boltffi = next(p["version"] for p in lock if p["name"] == "boltffi")
    action = (ROOT / ".github/actions/setup-boltffi/action.yml").read_text("utf-8")
    if f'default: "{boltffi}"' not in action:
        problems.append(f"setup-boltffi installs another version than boltffi {boltffi} of Cargo.lock")
    for file in [*(ROOT / ".github/workflows").glob("*.yml"), *(ROOT / ".github/actions").rglob("*.yml")]:
        for use in re.findall(r"\buses: (\S+)", file.read_text("utf-8")):
            if not use.startswith("./") and not re.search(r"@[0-9a-f]{40}$", use):
                problems.append(f"{file.name}: {use} is not pinned to a commit")
    package = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["workspace"]["package"]
    url, version = package["repository"], package["version"]
    readmes = ("README.md", "crates/blendshape-router-vrcft/README.md", "crates/blendshape-router-general/README.md")
    for file in (*readmes, "agents/rust.md"):
        found = set(re.findall(r'blendshape-router(?:-\w+)?(?: = "|:)(\d[^"]*)"', (ROOT / file).read_text("utf-8")))
        if found != {version}:
            problems.append(f"{file} must name the version {version}, found: {', '.join(sorted(found)) or 'nothing'}")
    for file in (*readmes, "AGENTS.md", "agents/development.md", "crates/blendshape-router-ffi/Directory.Build.props"):
        if url not in (ROOT / file).read_text("utf-8"):
            problems.append(f"{file} has another address of the repository than Cargo.toml: {url}")
    # A crate has only the files of its own folder.
    copies = {f"blendshape-router-{c}/LICENSE": "LICENSE" for c in ("core", "build", "vrcft", "general")} | {"blendshape-router-core/NOTICE.md": "NOTICE.md"}
    copies |= {f"blendshape-router-core/licenses/{p.name}": f"licenses/{p.name}" for p in (ROOT / "licenses").iterdir()}
    for copy, original in copies.items():
        file = ROOT / "crates" / copy
        if not file.exists() or file.read_text("utf-8") != (ROOT / original).read_text("utf-8"):
            problems.append(f"crates/{copy} must be a copy of {original}")
    here = os.environ.get("GITHUB_REPOSITORY")
    if here and url != f"https://github.com/{here}":
        print(f"::warning::this is {here}, but the packages will name {url}. Right for a fork, wrong after a rename: change Cargo.toml")
    for file in ROOT.glob("**/csharp/**/*.csproj"):
        if "target" not in file.parts and "dist" not in file.parts and 'Include="$(PackageName)" Version="*"' not in file.read_text("utf-8"):
            problems.append(f"{file.relative_to(ROOT)}: the package must have the version *")
    return problems


def packages(folder, version):
    problems, wheels = [], {}
    for file in folder.glob("*.whl"):
        name, _, python, abi, platform = file.stem.split("-")
        platform = re.sub(r"^(manylinux|macosx)[\d_]*?_(?=x86_64|aarch64|arm64)", r"\1_", platform.split(".")[0])
        wheels.setdefault(name, set()).add((f"{python}-{abi}", platform))
    for small, nuget in SUFFIXES.items():
        name = "blendshape-router" + (f"-{small}" if small else "")
        for file, expected, found in (
            (f"BlendshapeRouter{nuget}.{version}.nupkg", CSHARP, lambda names: {n for n in names if n.startswith("runtimes/")}),
            (f"{name}-{version}.jar", JAVA, lambda names: {n.split("/")[1] for n in names if n.startswith("native/") and not n.endswith("/")}),
        ):
            if not (folder / file).exists():
                problems.append(f"{file} is absent")
                continue
            real = found(zipfile.ZipFile(folder / file).namelist())
            if real != expected:
                problems.append(f"{file}: absent {sorted(expected - real)}, not expected {sorted(real - expected)}")
        for extra in ("sources", "javadoc"):
            if not (folder / f"{name}-{version}-{extra}.jar").exists():
                problems.append(f"{name}: no {extra}")
        real = wheels.get(name.replace("-", "_"), set())
        if real != PYTHON:
            problems.append(f"{name}: wheels absent {sorted(PYTHON - real)}, not expected {sorted(real - PYTHON)}")
    return problems


def main():
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["workspace"]["package"]["version"]
    if "--packages" in sys.argv:
        problems = packages(pathlib.Path(sys.argv[sys.argv.index("--packages") + 1]), version)
    else:
        problems = source()
    for problem in problems:
        print(f"::error::{problem}")
    print(f"version {version}: {'ok' if not problems else f'{len(problems)} problems'}")
    sys.exit(bool(problems))


main()
