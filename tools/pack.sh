#!/usr/bin/env bash
# Packs the C#, Java and Python libraries for this computer into crates/blendshape-router-ffi/dist. Windows, Linux and macOS.
# Usage: [VARIANT=full|vrcft|general] pack.sh [java] [csharp] [python]
# Needs boltffi of the version in Cargo.toml: cargo install boltffi_cli --version 0.33.2 --locked --root target/tools
#
# For release.yml:
#   NATIVES=<folder>   csharp takes ready native libraries from <folder>/<rust target>/ and builds nothing
#   WHEEL=no           python makes only the source of the package
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"; source "$root/tools/env.sh"; load_compiler
cd "$root/crates/blendshape-router-ffi"; variant="${VARIANT:-full}"; dist="dist/$variant"; logs="$root/target/pack/$variant"; mkdir -p "$logs"
venv="$root/target/venv-build"; make_venv "$venv"
# 77 knows the licence fields of pyproject.toml.
"$venv/$bin/python" -c "import setuptools, sys, wheel; sys.exit(int(setuptools.__version__.split('.')[0]) < 77)" 2>/dev/null ||
  "$venv/$bin/python" -m pip install -q --disable-pip-version-check -U "setuptools>=77" wheel
python="$(native_path "$venv/$bin/python$exe")"
overlay=(); [ "$variant" = full ] || overlay=(--overlay "boltffi.$variant.toml")
# Another version gives errors that nobody understands.
needed="$(sed -n '/^name = "boltffi"$/{n;s/^version = "\(.*\)"$/\1/p;}' "$root/Cargo.lock" | tr -d '\r')"; found="$("$BOLTFFI" --version 2>/dev/null | tr -d '\r' || true)"
[ "$found" = "boltffi $needed" ] || {
  echo "boltffi $needed is needed, found: ${found:-nothing}. cargo install boltffi_cli --version $needed --locked --root target/tools"; exit 1; }
version="$("$python" "$(native_path "$root/tools/package.py")" version | tr -d '\r')"
"$python" "$(native_path "$root/tools/package.py")" texts
# The variants have libraries with one name, so each needs its own target folder.
export CARGO_TARGET_DIR="$(native_path "$root/target/pack/$variant/target")"

java() {
  local sources=$dist/java/io/github/jeka8833/blendshaperouter
  rm -f "$sources/VersionCheck.java"  # ours from the last time: BoltFFI stops at files that it does not know
  # The compiler writes jni_glue.* into the current folder, so only one variant at a time may be here.
  # The lock has the process number: after a stopped run the next one takes it over.
  local lock="$root/target/pack/java.lock"
  until mkdir "$lock" 2>/dev/null; do
    sleep 0.5; if [ -s "$lock/pid" ] && ! kill -0 "$(cat "$lock/pid")" 2>/dev/null; then rm -rf "$lock"; fi
  done
  sh -c 'echo $PPID' > "$lock/pid"  # of this subshell
  trap "rm -rf '$lock'; rm -f jni_glue.obj jni_glue.lib jni_glue.exp" EXIT
  # BoltFFI issue 1116: windows-sys and std bring the same import tables twice. LINK is only read by the linker of Windows.
  [ -z "$windows" ] || export LINK="/FORCE:MULTIPLE"
  "$BOLTFFI" ${overlay[@]+"${overlay[@]}"} pack java --release --deny-skipped
  if grep -aE 'LNK(4006|2005)' "$logs/java.log" | grep -avE '__(NULL_)?IMPORT_DESCRIPTOR|_NULL_THUNK_DATA'; then
    echo "unexpected duplicate symbols"; return 1
  fi
  # BoltFFI has no place for own code. The check runs right after the native library is loaded.
  sed "s/@VERSION@/$version/" extras/java/VersionCheck.java > $sources/VersionCheck.java
  "$python" extras/java/insert_check.py $sources/BlendshapeRouter.java
}
csharp() {
  rm -rf $dist/csharp  # BoltFFI leaves the files of classes that do not exist any more, and they would go into the package
  # The same settings, for this computer or for all platforms that are in the folder.
  local file="$logs/csharp.toml" ids= target targets no_build=()
  if [ -n "${NATIVES:-}" ]; then targets="$(ls "$NATIVES")" no_build=(--no-build); else targets="$(rustc -vV | sed -n 's/^host: //p' | tr -d '\r')"; fi
  for target in $targets; do
    case $target in
      x86_64-pc-windows-msvc) ids+='"win-x64", ';; aarch64-pc-windows-msvc) ids+='"win-arm64", ';;
      x86_64-unknown-linux-gnu) ids+='"linux-x64", ';; aarch64-unknown-linux-gnu) ids+='"linux-arm64", ';;
      x86_64-apple-darwin) ids+='"osx-x64", ';; aarch64-apple-darwin) ids+='"osx-arm64", ';; *) echo "unknown target $target"; return 1;;
    esac
    [ -z "${NATIVES:-}" ] || { mkdir -p "$CARGO_TARGET_DIR/$target/release"; cp "$NATIVES/$target"/* "$CARGO_TARGET_DIR/$target/release/"; }
  done
  if [ "$variant" = full ]; then echo "[targets.csharp]"; else cat "boltffi.$variant.toml"; fi | tr -d '\r' |
    awk -v line="runtime_identifiers = [${ids%, }]" '{ print } $0 == "[targets.csharp]" { print line }' > "$file"
  "$BOLTFFI" --overlay "$(native_path "$file")" pack csharp --release --deny-skipped ${no_build[@]+"${no_build[@]}"}
}
python_() {
  rm -rf $dist/python
  "$BOLTFFI" ${overlay[@]+"${overlay[@]}"} generate python --deny-skipped
  "$python" extras/python/declare_parsers.py $dist/python/blendshape_router/_native.c
  "$python" extras/python/clean_end.py $dist/python/blendshape_router/_native.c
  "$BOLTFFI" ${overlay[@]+"${overlay[@]}"} pack python --release --deny-skipped --regenerate false --python "$python"
  "$python" extras/python/one_file.py $dist/python/blendshape_router
  local library=libblendshape_router_ffi.a; [ -z "$windows" ] || library=blendshape_router_ffi.lib
  cp "$CARGO_TARGET_DIR/release/$library" $dist/python/
  cp extras/python/_extras.py $dist/python/blendshape_router/
  printf '\nfrom ._extras import callback, check_version as _check_version\n\n__version__ = PACKAGE_VERSION\n_check_version(__version__, version())\n__all__.append("callback")\n' >> $dist/python/blendshape_router/__init__.py
  printf '\nfrom collections.abc import Callable\n\n\n__version__: str\n\ndef callback(function: Callable[..., object]) -> object: ...\n' >> $dist/python/blendshape_router/__init__.pyi
  "$python" "$(native_path "$root/tools/package.py")" python "$variant"
  rm -rf $dist/python/wheelhouse $dist/python/build $dist/python/*.egg-info  # of the wheel that BoltFFI has made for itself
  [ "${WHEEL:-yes}" = no ] || "$python" -m pip wheel --no-deps --no-build-isolation -q -w $dist/python/wheelhouse $dist/python
}
show_log() { # BoltFFI gives everything that pip has written as one line, with " | " instead of the ends of lines
  tail -40 "$1" | awk '/^error: command failed/ { gsub(/ [|] /, "\n") } 1' | cut -c1-1000
}
run() { # "if (f)" would switch off "set -e" inside f
  local start=$SECONDS code=0; set +e; (set -e; "$2") > "$logs/$1.log" 2>&1; code=$?; set -e
  if [ $code = 0 ]; then echo "$variant $1 ok $((SECONDS - start))s"; else echo "$variant $1 FAILED"; show_log "$logs/$1.log"; fi
  return $code
}
jobs=(); failed=0
for target in ${@:-java csharp python}; do
  case $target in python) run python python_ & ;; *) run "$target" "$target" & ;; esac
  jobs+=($!)
done
for job in "${jobs[@]}"; do wait "$job" || failed=1; done
exit $failed
