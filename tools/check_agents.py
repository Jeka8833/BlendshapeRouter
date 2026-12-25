"""Builds one program from the code of every file for agents, runs it, and looks for names and paths in AGENTS.md and agents/ that do not exist.

Needs the packages of `tools/pack.sh` (full) and `tools/run_examples.sh full`, which makes the Python environment. JAVA_HOME and JAVA8_HOME are the folders of Java.
A real game would get the frames of the programs, so while one is running its discovery is compiled but not run."""
import os
import pathlib
import re
import shutil
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor

ROOT = pathlib.Path(__file__).resolve().parent.parent
DIST = ROOT / "crates/blendshape-router-ffi/dist/full"
OUT = ROOT / "target/check_agents"
WINDOWS = os.name == "nt"
JAVA8 = pathlib.Path(os.environ.get("JAVA8_HOME", pathlib.Path.home() / ".jdks/corretto-1.8.0_482")) / "bin/java"
PYTHON = ROOT / "target/examples/venv-full" / ("Scripts/python" if WINDOWS else "bin/python")
TASKS = subprocess.run(["tasklist"], capture_output=True, text=True, errors="replace").stdout if WINDOWS else ""
GAME = re.search(r"(?m)^(VRChat|ChilloutVR)\.exe", TASKS)


def blocks(path, language):
    return re.findall(rf"(?ms)^```{language}\n(.*?)^```", (ROOT / path).read_text("utf-8"))


def without_game(code, never):
    """The discovery of games is compiled but not run. `never` is a condition that the compiler does not see through."""
    return re.sub(r"(?mi)^(\s*)(.*discover_?vrchat\(.*)$", lambda m: m[1] + never.format(m[2]), code) if GAME else code


def run(name, commands, folder):
    text = ""
    for command in commands:
        done = subprocess.run([str(c) for c in command], cwd=folder, capture_output=True, text=True, encoding="utf-8", errors="replace", timeout=300)
        text += done.stdout + done.stderr
        if done.returncode:
            return f"{name}: FAILED {done.returncode}\n{text[-3000:]}"
    (OUT / f"{name}.txt").write_text(text, "utf-8")
    return f"{name}: ok, {len(text.splitlines())} lines in target/check_agents/{name}.txt"


def python(name, path):
    file = OUT / f"{name}.py"
    file.write_text(without_game("".join(blocks(path, "python")), "if not time: {}"), "utf-8")
    return run(name, [[PYTHON, "-W", "error", file]], OUT)


def csharp():
    folder = OUT / "csharp"
    folder.mkdir(exist_ok=True)
    code = blocks("agents/csharp.md", "csharp")
    classes = [b for b in code if b.lstrip().startswith("/// ")]
    (folder / "Program.cs").write_text(without_game("".join([b for b in code if b not in classes] + classes), "if (Environment.TickCount64 < 0) {}"), "utf-8")
    shutil.copy(ROOT / "examples/csharp/General/General.csproj", folder / "Guide.csproj")
    source = f"-p:RestoreSources={(DIST / 'csharp/packages').as_posix()}"
    # Restored again every time: the version of the package stays the same between two builds.
    shutil.rmtree(folder / "obj", ignore_errors=True)
    return run("C#", [["dotnet", "run", "-c", "Release", source]], folder)


def java():
    folder = OUT / "java"
    shutil.rmtree(folder, ignore_errors=True)
    folder.mkdir()
    code = without_game("".join(blocks("agents/java.md", "java")), "if (System.currentTimeMillis() < 0) {}")
    imports = "".join(re.findall(r"(?m)^import .*\n", code))
    code = re.sub(r"(?m)^import .*\n", "", code)
    (folder / "Guide.java").write_text(f"{imports}public class Guide {{ public static void main(String[] args) throws Exception {{\n{code}}}}}\n", "utf-8")
    shutil.copytree(DIST / "java/native", folder / "classes/native")
    sources = [p for p in (DIST / "java").rglob("*.java")]
    compile_ = [pathlib.Path(os.environ["JAVA_HOME"]) / "bin/javac", "-encoding", "UTF-8", "--release", "8", "-Xlint:-options", "-d", "classes", "Guide.java", *sources]
    return run("Java", [compile_, [JAVA8, "-cp", "classes", "Guide"]], folder)


def rust():
    folder = OUT / "rust"
    (folder / "src/bin").mkdir(parents=True, exist_ok=True)
    crates = "".join(f'blendshape-router-{c} = {{ path = "{(ROOT / f"crates/blendshape-router-{c}").as_posix()}" }}\n' for c in ("core", "vrcft", "general"))
    (folder / "Cargo.toml").write_text(f'[package]\nname = "guide"\nversion = "0.0.0"\nedition = "2024"\n[workspace]\n[dependencies]\n{crates}', "utf-8")
    shutil.copy(ROOT / "Cargo.lock", folder / "Cargo.lock")
    for name, path in (("guide", "agents/rust.md"), ("own_filter", "agents/extending.md")):
        code = without_game("".join(blocks(path, "rust")), "if std::process::id() == 0 {{ {} }}")
        text = f"#![allow(unused)]\nfn main() -> std::result::Result<(), Box<dyn std::error::Error>> {{\n{code}Ok(())\n}}\n"
        (folder / f"src/bin/{name}.rs").write_text(text, "utf-8")
    programs = [["cargo", "run", "-q", "--offline", "--target-dir", ROOT / "target/check_agents_rust", "--bin", b] for b in ("guide", "own_filter")]
    return run("Rust", programs, folder)


def names():
    """Every `Type.Member` and `.method(` in the code of the documents must be somewhere in the real package."""
    known = {
        "python": (DIST / "python/blendshape_router", "*.py*"), "java": (DIST / "java", "*.java"),
        "csharp": (DIST / "csharp/src", "*.cs"), "rust": (ROOT / "crates", "**/*.[rt][so]*"),
    }
    wrong, count = [], 0
    for language, (folder, pattern) in known.items():
        words = set(re.findall(r"\w+", "".join(p.read_text("utf-8", errors="replace") for p in folder.rglob(pattern) if p.suffix != ".pyc")))
        for document in documents():
            for block in blocks(document, language):
                for name in re.findall(r"\b(?:Parameter|\w*Output|Step|OutputPart|DisableMode|SolverMode|EventKind|Decision|OscType|\w+Options|ConnectionConfig|router|calculator|BlendshapeRouter\w*)(?:\.|::)(\w+)", block):
                    count += 1
                    if name not in words:
                        wrong.append(f"{document}: {language}: {name}")
    # In the text: `submit_at(...)`, `with_mode`, `VRC_V2_JAW_OPEN`, `EyeClosedLeft`.
    everything = {"NullPointerException"}
    for folder, pattern in (*known.values(), (ROOT / "tools", "*.*"), (ROOT / "examples", "**/*.*"), (ROOT / "tests", "**/*.*")):
        for file in folder.rglob(pattern):
            if file.is_file() and file.suffix not in (".pyc", ".bin", ".pyd", ".dll", ".so"):
                everything |= set(re.findall(r"\w+", file.read_text("utf-8", errors="replace")))
    for document in documents():
        text = re.sub(r"(?ms)^ *```.*?^ *```", "", (ROOT / document).read_text("utf-8"))
        for code in re.findall(r"`([^`]+)`", text):
            for name in re.findall(r"\b(?:[a-z0-9]+(?:_[a-z0-9]+)+|[A-Z0-9]+(?:_[A-Z0-9]+)+|(?:[A-Z][a-z0-9]+){2,})\b", code):
                count += 1
                family = f"{name}*" in code and any(w.startswith(name) for w in everything)
                if name not in everything and not family and "/" not in code:
                    wrong.append(f"{document}: `{name}`")
    return f"names: {count} checked" + "".join(f"\nFAILED {w}" for w in wrong)


def documents():
    return ["AGENTS.md", *(p.relative_to(ROOT).as_posix() for p in sorted((ROOT / "agents").glob("*.md")))]


def paths():
    """Every `path/of/a/file` in the text must exist, written from the root of the repository. `*` and `<name>` stand for any name."""
    # A file that the reader makes, and a folder that comes with version 1.0. The documents say so.
    others = {"formulas/my_protocol.toml", "tests/compat/1.0"}
    folder, file = r"(?:agents|crates|examples|tests|tools|\.github|\.cargo)/[\w./*<>-]+", r"[\w.*<>-]+/[\w./*<>-]*\.(?:rs|toml|py|sh|md|yml|txt)\b"
    wrong, count = [], 0
    reference = [p.relative_to(ROOT).as_posix() for p in sorted((ROOT / "tools/reference").glob("*.*"))]
    for document in documents() + reference:
        text = re.sub(r"(?ms)^ *```.*?^ *```", "", (ROOT / document).read_text("utf-8"))
        for code in re.findall(r"`([^`]+)`", text):
            for path in [] if "://" in code else re.findall(rf"(?<![\w./]){folder}|(?<![\w./]){file}", code):
                count += 1
                if path not in others and not any(ROOT.glob(re.sub(r"<\w+>", "*", path))):
                    wrong.append(f"{document}: {path}")
    return f"paths: {count} checked" + "".join(f"\nFAILED {w}" for w in wrong)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    if GAME:
        print(f"{GAME[1]} is running: the discovery of games is not run")
    jobs = [names, paths, csharp, java, rust, lambda: python("Python", "agents/python.md")]
    with ThreadPoolExecutor() as pool:
        results = list(pool.map(lambda job: job(), jobs))
    print("\n".join(results))
    sys.exit(any("FAILED" in r for r in results))


if __name__ == "__main__":
    main()
