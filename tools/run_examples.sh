#!/usr/bin/env bash
# Runs the examples and tests/languages. Java runs on Java 8. Windows, Linux and macOS.
# Usage: run_examples.sh [full] [vrcft] [general] [rust]
#   Without PACKAGES: against the libraries of tools/pack.sh. `fake_game` plays VRChat, so nothing else has to run.
#   PACKAGES=<folder>: installs the ready packages (.nupkg, .jar, .whl) of the folder and runs the examples without a game.
#   LANGUAGES="csharp java python": only some of them.
#   SOURCES=tests/compat/1.0: the examples of an old version, they must work with every newer one.
set -uo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"; source "$root/tools/env.sh"; cd "$root"
out=target/examples; mkdir -p "$out"
packages="${PACKAGES:-}"; languages="${LANGUAGES:-csharp java python}"
version="$("$PYTHON" -c 'import re; print(re.search(r"(?m)^version = \"(.+)\"", open("Cargo.toml", encoding="utf-8").read())[1])' | tr -d '\r')"
java8="${JAVA8_HOME:-}"; java8="${java8:+$java8/bin/}java"

# Every variant must have its own parts and nothing else.
check_content='
import blendshape_router as b, sys
prefixes = {"VRC": "vrcft", "IFACIALMOCAP": "general", "MEOWFACE": "general", "FOXYFACE": "general", "LIVELINK": "general", "BABBLE": "general"}
found = {prefixes[o.name.split("_")[0]] for o in b.Output}
vrcft, general = hasattr(b, "VrchatCalculator"), hasattr(b, "LivelinkOptions")
assert hasattr(b.Router, "connect_vrchat") == vrcft and hasattr(b.Router, "connect_livelink") == general
expected = {"full": {"vrcft", "general"}}.get(sys.argv[1], {sys.argv[1]})
assert found == expected == {n for n, x in (("vrcft", vrcft), ("general", general)) if x}, found
import time
assert abs(b.now_ns() - time.perf_counter_ns()) < 50_000_000, "not the clock of the system"
for o in b.Output:
    i = b.output_info(o)
    assert i.output == o and i.name and i.minimum <= i.neutral <= i.maximum, o
print("content", sys.argv[1], "ok:", len(b.Output), "outputs")'

# A game for one test: its output goes into <name>.game, the first line has the addresses.
games=(); trap '[ ${#games[@]} = 0 ] || kill "${games[@]}" 2>/dev/null' EXIT
start_game() {
  "target/debug/fake_game$exe" "$1" > "$out/$1.game" 2>&1 & games+=($!)
  for _ in $(seq 100); do [ -s "$out/$1.game" ] && break; sleep 0.1; done
}
addresses() { head -1 "$out/$1.game" | tr -d '\r'; }

# The example with discovery would find a real game too and move the face of the avatar. Then copies are used that allow only
# our game. Rust has no copy, it is left out.
real_game=; sources="${SOURCES:-examples}"
if [ -n "$windows" ] && [ -z "$packages" ] && tasklist 2>/dev/null | grep -qi "^VRChat.exe\|^ChilloutVR.exe"; then
  real_game=1; sources="$out/sources"; echo "A REAL GAME IS RUNNING: the network examples connect only to ours, Rust is left out"
  rm -rf "$out/sources.new"; cp -r "${SOURCES:-examples}" "$out/sources.new"; rm -rf "$out/sources"; mv "$out/sources.new" "$out/sources"
  sed -i 's/request\.ThisComputer ?/request.Name == "VRChat-Client-example" ?/' "$sources/csharp/Network/Program.cs"
  sed -i 's/request\.thisComputer ?/request.name.equals("VRChat-Client-example") ?/' "$sources/java/Network.java"
  sed -i 's/if request\.this_computer else/if request.name == "VRChat-Client-example" else/' "$sources/python/network.py"
  [ "$(cat "$sources"/csharp/Network/Program.cs "$sources"/java/Network.java "$sources"/python/network.py | grep -c '"VRChat-Client-example"')" = 3 ] || { echo "the filter of an example has changed"; exit 1; }
fi
examples() {
  local network=Network; [ -z "$packages" ] || network=
  case $1 in full) echo $network Offline General;; vrcft) echo Offline;; general) echo General;; esac
}
callbacks() { [ "$1" = full ] && [ -z "$packages" ]; } # tests/languages need the game
suffix() { [ "$1" = full ] || echo "$2$1"; }

python_() {
  local v=$1 venv="$out/venv-$1" wheel=blendshape_router$(suffix $1 _)-$version
  make_venv "$venv" || return 1
  local python="$venv/$bin/python" from=(crates/blendshape-router-ffi/dist/$v/python/wheelhouse/$wheel-*.whl)
  [ -z "$packages" ] || from=("--no-index" "--find-links=$(native_path "$packages")" "blendshape-router$(suffix $v -)==$version")
  "$python" -m pip install -q --disable-pip-version-check --force-reinstall --no-deps "${from[@]}" || return 1
  "$python" -c "$check_content" $v || return 1
  local e; for e in $(examples $v); do "$python" -W error "$sources/python/$(echo $e | tr 'A-Z' 'a-z').py" || return 1; done
  ! callbacks $v || { "$python" -W error tests/languages/callbacks.py test-python $(addresses test-python) &&
    "$python" -W error tests/languages/threads.py test-python $(addresses test-python) 1 &&
    PYTHONUTF8=1 "$python" tests/languages/api_list.py | tr -d '\r' > "$out/api-python.txt"; }
}
java_() {
  local v=$1 to="$out/java-$1" dist=crates/blendshape-router-ffi/dist/$1/java e; rm -rf "$to"; mkdir -p "$to/native"
  local files=() library=(); for e in $(examples $v); do files+=("$sources/java/$e.java"); done
  ! callbacks $v || files+=(tests/languages/Callbacks.java tests/languages/ApiList.java)
  local path="$to"
  if [ -n "$packages" ]; then path="$to$separator$(native_path "$packages")/blendshape-router$(suffix $v -)-$version.jar"; library=(-cp "$path")
  else files+=($(find $dist -name '*.java')); cp -r $dist/native/* "$to/native/"; fi
  "${JAVA_HOME:+$JAVA_HOME/bin/}javac" -encoding UTF-8 --release 8 -Xlint:-options ${library[@]+"${library[@]}"} -d "$to" "${files[@]}" || return 1
  "$java8" -version 2>&1 | head -1
  for e in $(examples $v); do "$java8" -cp "$path" $e || return 1; done
  ! callbacks $v || { "$java8" -cp "$path" Callbacks test-java $(addresses test-java) &&
    "$java8" -cp "$path" ApiList $(cd "$to/io/github/jeka8833/blendshaperouter"; ls *.class | grep -v '\$[0-9]' | sed 's/\.class$//' | sort) | tr -d '\r' > "$out/api-java.txt"; }
}
csharp() { # an own copy of the project, so the variants do not share the obj folder
  local v=$1 source e; source="$(native_path "$root")/crates/blendshape-router-ffi/dist/$v/csharp/packages"
  [ -z "$packages" ] || source="$(native_path "$(cd "$packages" && pwd)")"
  for e in $(examples $v) $(! callbacks $v || echo Callbacks ApiList); do
    local from=$sources/csharp/$e arguments=
    case $e in Callbacks) from=tests/languages/csharp/$e; arguments="test-csharp $(addresses test-csharp)";;
      ApiList) from=tests/languages/csharp/$e;; esac
    local to="$out/csharp-$v/x/$e"; rm -rf "$to"; mkdir -p "$to"; cp $from/*.cs* "$to/"
    local call=(dotnet run -c Release --project "$to" -p:Variant=$v "-p:RestoreSources=$source" --)
    if [ $e = ApiList ]; then "${call[@]}" | tr -d '\r' > "$out/api-csharp.txt" || return 1; else "${call[@]}" $arguments || return 1; fi
  done
}
rust_() { "target/debug/own_protocol$exe" && { [ -n "$real_game" ] || "target/debug/network$exe"; }; }
run() { local name=$1; shift; "$@" > "$out/$name.txt" 2>&1; echo "exit $?" >> "$out/$name.txt"; }
names=(); jobs=()  # not a plain `wait`: the games never end
start() { run "$@" & jobs+=($!); names+=("$1"); }
if [ -z "$packages" ]; then
  cargo build -q -p examples || exit 1
  for game in VRChat-Client-example test-python test-java test-csharp; do start_game $game; done
fi
all="full vrcft general"; [ -n "$packages" ] || all+=" rust"
for v in ${@:-$all}; do
  if [ $v = rust ]; then start rust rust_; continue; fi
  for l in $languages; do case $l in csharp) start csharp-$v csharp $v;; *) start $l-$v ${l}_ $v;; esac; done
done; wait "${jobs[@]}"
# The examples must have reached the game.
[ -n "$packages" ] || for f in python-full java-full csharp-full; do
  [[ " ${names[*]} " != *" $f "* ]] || grep -qi "read: success.*true" "$out/$f.txt" || echo "exit: no value from the game" >> "$out/$f.txt"
done
failed=0; for f in "${names[@]}"; do echo "=== $f"; cat "$out/$f.txt"; [ "$(tail -1 "$out/$f.txt")" = "exit 0" ] || failed=1; done; exit $failed
