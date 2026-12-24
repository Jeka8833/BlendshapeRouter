# Source me from bash (on Windows Git Bash): the tools for packing and for the examples, on Windows, Linux and macOS (with its old bash 3.2).
# What is already set stays: JAVA_HOME, JAVA8_HOME, PYTHON, BOLTFFI, DOTNET_ROOT.
_root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
case "$(uname -s)" in MINGW*|MSYS*) windows=1 exe=.exe bin=Scripts separator=";";; *) windows= exe= bin=bin separator=":";; esac
load_compiler() { # Visual Studio: boltffi calls cl and link
  [ -n "$windows" ] || return 0
  local _vs _t _vars _cl
  _vs="$("/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe" -latest -products '*' -property installationPath | tr -d '\r')"
  _t=$(mktemp --suffix=.bat); printf '@call "%s\\VC\\Auxiliary\\Build\\vcvars64.bat" >nul 2>&1\r\n@set\r\n' "$_vs" > "$_t"
  _vars=$(cmd //c "$(cygpath -w "$_t")" | tr -d '\r'); rm -f "$_t"
  export INCLUDE=$(sed -n 's/^INCLUDE=//p' <<<"$_vars") LIB=$(sed -n 's/^LIB=//p' <<<"$_vars")
  _cl=$(sed -n 's/^VCToolsInstallDir=//p' <<<"$_vars"); export PATH="$(cygpath -u "$_cl")bin/Hostx64/x64:$PATH"
}
# Usual places on Windows, only if nothing is set.
[ ! -d "$HOME/.dotnet/sdk" ] || export DOTNET_ROOT="${DOTNET_ROOT:-$HOME/.dotnet}" PATH="$HOME/.dotnet:$PATH"
[ ! -d "/c/Program Files/Java/jdk-21" ] || export JAVA_HOME="${JAVA_HOME:-C:/Program Files/Java/jdk-21}"
[ ! -d "$HOME/.jdks/corretto-1.8.0_482" ] || export JAVA8_HOME="${JAVA8_HOME:-$HOME/.jdks/corretto-1.8.0_482}"
_python="$HOME/AppData/Local/Programs/Python/Python311/python.exe"
[ -x "$_python" ] || { [ -n "$windows" ] && _python=python || _python=python3; }
export PYTHON="${PYTHON:-$_python}" DOTNET_CLI_TELEMETRY_OPTOUT=1
[ -x "$_root/target/tools/bin/boltffi$exe" ] && BOLTFFI="${BOLTFFI:-$_root/target/tools/bin/boltffi$exe}"; export BOLTFFI="${BOLTFFI:-boltffi}"
# A Python environment. The cache of CI brings back an old one without its files, but on Linux and macOS still with the link to Python. That one
# would install into the Python of the system, so it is not enough to look for the folder or the program.
make_venv() {
  "$1/$bin/python$exe" -c "import pip, sys; sys.exit(sys.prefix == sys.base_prefix)" 2>/dev/null || "$PYTHON" -m venv --clear "$1"
}
# A path for programs that are not from Git Bash.
native_path() { if [ -n "$windows" ]; then cygpath -m "$1"; else echo "$1"; fi; }
