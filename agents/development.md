# Working on this repository

## Where everything is

| Path | Content |
|---|---|
| `crates/blendshape-router-core` | Input, chains, formulas, solver, `Router` with its threads. Knows no protocol |
| `crates/blendshape-router-vrcft` | VRChat and ChilloutVR: addresses of an avatar, `VrchatCalculator`; with the feature `network` also OSC, OSCQuery, discovery |
| `crates/blendshape-router-general` | The other protocols, one file for each, `discovery.rs` for all |
| `crates/blendshape-router-build` | Turns `crates/*/formulas/*.toml` into Rust. Only for build scripts. The format: the top of its `lib.rs`, and `agents/extending.md` |
| `crates/blendshape-router-ffi` | The layer for C#, Java and Python with [BoltFFI](https://github.com/boltffi/boltffi). Only conversions, no logic. `extras/` are own files in the packages |
| `examples`, `tests/languages` | Examples; callbacks and the lists of the API from every language |
| `tests/api` | The public API of C#, Java and Python as text |
| `tools` | Packing, examples, checks. Everything runs in bash on Windows (Git Bash), Linux and macOS |

The way of a frame, all in `crates/blendshape-router-core/src`: `input.rs` (checks, chains, eyes) -> `shared.rs` (all connections) -> `worker.rs` (the thread of one connection) -> `view.rs`, `calculator.rs`, `solver.rs` -> `delivery.rs` (what is sent and when) -> `Protocol`.

## Commands

```bash
cargo fmt --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
cargo clippy -p blendshape-router-ffi --no-default-features --features vrcft -- -D warnings    # also vrcft-network and general
cargo install boltffi_cli --version 0.33.1 --locked --root target/tools                        # once
VARIANT=full bash tools/pack.sh             # also vrcft and general; optional: java csharp python
bash tools/run_examples.sh                  # all examples against these packages and a game that is not real
python tools/api_check.py                   # after that: has something disappeared from the public API? New things: --update
python tools/check_agents.py                # after that: the code in AGENTS.md and agents/ works
python tools/check_release.py               # versions agree, actions are pinned
```

Packing needs a C compiler (Visual Studio, clang), JDK 21 (`JAVA_HOME`), JDK 8 (`JAVA8_HOME`), .NET 10 and Python 3.11.

## Rules

- **The public API is stable.** Methods, default values, enum numbers and the meaning of formulas do not change. New things are added: a new method, or a new field at the end of a settings record with a default value and a `with_*` method.
  Numbers of enums are never used again. `cargo test -p blendshape-router-ffi` updates the enums from the formula files and fails once if they have changed.
- Every exported function goes through `guard` or `guard_async`: BoltFFI does not catch panics, the process of the user would end. A test looks for it.
- Nothing from foreign crates in the public API. Enums and structs that the library returns are `#[non_exhaustive]` in Rust.
- `blendshape-router-core` knows nothing about the protocol crates, and `vrcft` and `general` do not depend on each other. Every combination of features must compile.
- No call may wait for the network, the solver or a callback, only `shutdown`, at most 1 s. A frame allocates no memory (`crates/blendshape-router-vrcft/tests/no_allocation.rs`).
- The solver has a normal and an AVX2 version of the same code, chosen at run time. Never compile for one processor (`target-cpu=native`), test both.
- A signed output (`v2/SmileFrownLeft`) is two variables of the solver, but one number can show only one of them. The rule for this is in `crates/blendshape-router-core/src/calculator.rs`, `effects` and `smooth_signed`. Do not send the difference: a smile and a frown are not opposite movements, the smile would get weak.
- Do not set `RUSTFLAGS` when packages are built: it replaces `.cargo/config.toml`, and then the library needs the Visual C++ runtime.
- A test with a game that is not real proves nothing about the real program. Say so.
- After a change of what users see: `agents/*.md`, in the same commit.

## Add something

- **An output**: a line in `crates/*/formulas/<protocol>.toml` with a new number, then `cargo test -p blendshape-router-ffi`. The test also wants the right values in `crates/blendshape-router-ffi/tests/data/formulas.bin`, calculated without our Rust code and TOML files by `tools/reference/formulas.py`. For VRChat add the formula to `tools/reference/composite-blendshapes.md` first. The script needs the old Python project, which only the owner has: without it leave this step to the owner and say so.
- **A step for all languages**: `crates/blendshape-router-core/src/steps.rs` with a test in `crates/blendshape-router-core/tests/chains.rs`, `StepKind` and a constructor of `Step` in `crates/blendshape-router-ffi/src/types.rs`, `agents/api.md`.
- **A protocol for all languages**: `crates/blendshape-router-general/formulas/<name>.toml` with a free range of numbers below 10000 and its line in `crates/blendshape-router-general/build.rs`; `crates/blendshape-router-general/src/<name>.rs`; `crates/blendshape-router-ffi/src/general.rs`; tests with packets from an independent source; `agents/programs.md`.

## Packages and release

Three variants for every language: full, `vrcft`, `general`. `tools/package.py` has names, descriptions and licences. `.github/workflows/ci.yml` tests everything: for every pull request by itself, but only on Linux; on Linux, Windows and macOS (Intel) when it is started by hand: Actions, CI, Run workflow, or `gh workflow run ci.yml --ref main`. A push to a branch without a pull request starts nothing. Its job `Whole library` is green only if all others are. GitHub does not show runs started by hand in a pull request, only in Actions. `.github/workflows/release.yml` is started by hand, builds and checks all packages, and
publishes only if that was chosen.

GitHub has too few Macs with Apple silicon (`macos-15`): a job that waits 15 minutes for one fails with "The job was not acquired by Runner". So `release.yml` uses only one, the job `macOS (macos-arm64)`: it tests and builds everything for this processor. `macOS (macos-x64)` does the same on Intel. If only the first one got no computer, "Re-run failed jobs" repeats it and what comes after it. Do not add other jobs on `macos-15`. Caches have only BoltFFI and compiled crates of others, never our code or a ready library. GitHub keeps 10 GB of them and deletes the oldest, so only the slowest jobs have one.

1. The version: `[workspace.package]` and the four lines `blendshape-router-*` in `[workspace.dependencies]` of `Cargo.toml`, the three tags in `agents/rust.md`, then `cargo check`. `tools/check_release.py` finds a forgotten tag.
2. Push to `main`, start `ci.yml` there by hand and wait until it is green on all systems.
3. Actions, Release, Run workflow: first `nothing`, then `everything`. Order: Maven and NuGet to GitHub Packages, PyPI, then the tag `v<version>` with a release that has all files. A version on PyPI can never be uploaded again.

| What | Where |
|---|---|
| Source code, releases | <https://github.com/Jeka8833/BlendshapeRouter>, `/releases` |
| NuGet | `https://nuget.pkg.github.com/jeka8833/index.json` |
| Maven | `https://maven.pkg.github.com/jeka8833/blendshaperouter`, group `io.github.jeka8833` |
| PyPI | `blendshape-router`, `blendshape-router-vrcft`, `blendshape-router-general` |

The address of the repository is in `Cargo.toml`, `[workspace.package]`. The packages and `cargo doc` take it from there. The other places are compared by `tools/check_release.py`.

Needed once:

- PyPI, "Add a new pending publisher", three times: project = one of the three names, owner `Jeka8833`, repository `BlendshapeRouter`, workflow `release.yml`, environment `publish`. The same on TestPyPI for a trial.
- GitHub, Settings, Environments: `publish` with a required reviewer and only the branch `main`. With the plans Free, Pro and Team a required reviewer exists only in a public repository.
- After the first release: make the six packages of GitHub Packages public.

**In a private repository** minutes of GitHub Actions cost money, on macOS ten times more than on Linux, and `ci.yml` started by hand and `release.yml` use all systems. `release.yml` refuses `everything` there: the links in the packages would lead nowhere.

Before 1.0: copy `examples` to a new folder `tests/compat/1.0`. It does not exist yet, and CI goes on without it. `ci.yml` builds and runs these copies with every later version, they are never changed.
