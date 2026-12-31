#!/usr/bin/env bash
# Python without the GIL: builds its wheel from the sources of tools/pack.sh and runs the examples, the callbacks and many threads at once.
# Usage: PYTHON=<free-threaded python> free_threaded.sh [seconds for every part of the test with threads]
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"; source "$root/tools/env.sh"; cd "$root"
tag="$("$PYTHON" -c 'import sys, sysconfig; print("cp%d%dt" % sys.version_info[:2] if sysconfig.get_config_var("Py_GIL_DISABLED") else "")' | tr -d '\r')"
[ -n "$tag" ] || { echo "$PYTHON has the GIL"; exit 1; }
out="target/free-threaded/$tag"; rm -rf "$out"; mkdir -p "$out"
cp -r crates/blendshape-router-ffi/dist/full/python "$out/source"; rm -rf "$out/source/build" "$out/source/wheelhouse" "$out"/source/*.egg-info
make_venv "$out/venv"; python="$out/venv/$bin/python"
"$python" -m pip wheel -q --disable-pip-version-check --no-deps -w "$out" "./$out/source"
"$python" -m pip install -q --disable-pip-version-check --no-deps "$out"/*-"$tag"-*.whl
cargo build -q -p examples
"target/debug/fake_game$exe" test-threads > "$out/game" & game=$!; trap 'kill $game 2>/dev/null' EXIT
for _ in $(seq 100); do [ -s "$out/game" ] && break; sleep 0.1; done
addresses="$(head -1 "$out/game" | tr -d '\r')"
# A warning is an error here: Python warns if a module switches the GIL on again.
"$python" -W error -c 'import blendshape_router, sys; assert not sys._is_gil_enabled(); print(sys.version)'
for e in offline general; do "$python" -W error examples/python/$e.py; done
"$python" -W error tests/languages/callbacks.py test-threads $addresses
"$python" -W error tests/languages/threads.py test-threads $addresses "${1:-3}"
