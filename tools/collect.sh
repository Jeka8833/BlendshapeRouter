#!/usr/bin/env bash
# Puts the ready packages of all variants into target/package/ready: 3 .nupkg, 3 .jar with sources and javadoc, and the wheels.
# Before: tools/pack.sh for every variant. release.yml puts the native libraries of all platforms into dist first.
# Usage: collect.sh [full] [vrcft] [general]. Needs Maven: MVN=<path>, otherwise mvn.
set -euo pipefail
root="$(cd "$(dirname "$0")/.." && pwd)"; source "$root/tools/env.sh"; cd "$root"
ready=target/package/ready; rm -rf $ready; mkdir -p $ready
"$PYTHON" tools/package.py texts
for v in ${@:-full vrcft general}; do
  dist=crates/blendshape-router-ffi/dist/$v
  cp $dist/csharp/packages/*.nupkg $ready/
  ! compgen -G "$dist/python/wheelhouse/*.whl" > /dev/null || cp $dist/python/wheelhouse/*.whl $ready/
  "$PYTHON" tools/package.py maven $v
  "${MVN:-mvn}" -B -q -ntp -f target/package/maven-$v/pom.xml "-Dmaven.repo.local=$(native_path "$root")/target/m2" package
  cp target/package/maven-$v/target/*.jar $ready/
done
# Every package must have its README, the licences and the files for agents inside.
"$PYTHON" - $ready <<'EOF'
import pathlib, sys, zipfile
files = sorted(p for p in pathlib.Path(sys.argv[1]).iterdir() if not p.name.endswith(("-sources.jar", "-javadoc.jar")))
for file in files:
    archive = zipfile.ZipFile(file)
    names = [n.rsplit("/", 1)[-1] for n in archive.namelist()]
    # A wheel has it inside of METADATA.
    readme = next(n for n in archive.namelist() if n.endswith(".dist-info/METADATA" if file.suffix == ".whl" else "README.md"))
    assert "# BlendshapeRouter" in archive.read(readme).decode("utf-8"), f"{file.name}: no README"
    for text in ("LICENSE", "NOTICE.md", "THIRD_PARTY_LICENSES.txt", "NVIDIA-Open-Model-License.txt", "ICT-FaceKit.txt", "OneEuroFilter.txt", "AGENTS.md", "api.md"):
        assert text in names, f"{file.name}: no {text}"
    libraries = [n for n in zipfile.ZipFile(file).namelist() if n.endswith((".dll", ".so", ".dylib"))]
    print(f"{file.name}: {file.stat().st_size // 1024} KB, {len(libraries)} native: {', '.join(libraries)}")
EOF
