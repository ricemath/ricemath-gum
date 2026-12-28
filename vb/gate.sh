#!/usr/bin/env bash
# Builds the Visual Basic example and tests over the C# assembly, runs them, and runs the example of the page.
# Run from anywhere; it goes to the repository root. SKIPPED only when dotnet is not installed.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v dotnet >/dev/null 2>&1 || { echo "SKIPPED: Visual Basic: dotnet is not installed, nothing was tested"; exit 0; }
fail() { printf 'vb: ERROR: %s\n' "$1" >&2; exit 1; }
command -v cargo >/dev/null 2>&1 || fail "required tool cargo is not installed"
command -v python3 >/dev/null 2>&1 || fail "required tool python3 is not installed"
cargo build --release --offline --locked -p ricemath-gum-capi
LIB="$PWD/target/release/libricemath_gum_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_gum_capi.dylib"
[ -f "$LIB" ] || fail "the C library was not built"
# The replay data are the committed files of tests/fixtures and tests/data that the C# step reads.
for f in tests/fixtures/values.tsv tests/fixtures/values_f32.tsv tests/data/conformity.tsv; do
  [ -f "$f" ] || fail "replay file $f is absent"
done
OUT=target/vb
mkdir -p "$OUT/nosrc" "$OUT/example"
# The example and its output come from the page.
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("vb/README.md").read_text(encoding="utf-8")
part = text.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```vb\n(.*?)```", part, re.DOTALL)
out = re.search(r"```text\n(.*?)```", part, re.DOTALL)
if not code or not out:
    sys.exit("vb: ERROR: the page has no example or no output")
Path(sys.argv[1], "Program.vb.page").write_text(code.group(1), encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(out.group(1), encoding="utf-8")
PY
# The project file of the example compiles the file of the page, not a second copy.
diff -u "$OUT/example/Program.vb.page" vb/example/Program.vb || fail "vb/example/Program.vb differs from the example of the page"
for p in vb/example/Example.vbproj vb/tests/RiceMath.Gum.Vb.Tests.vbproj; do
  dotnet restore "$p" -nologo -p:RestoreSources="$PWD/$OUT/nosrc"
  dotnet build "$p" -c Release -nologo --no-restore -warnaserror
done
export RICEMATH_GUM_LIB="$LIB"
timeout 100 dotnet "$OUT/bin/RiceMath.Gum.Vb.Tests/Release/net10.0/RiceMath.Gum.Vb.Tests.dll"
dotnet "$OUT/bin/Example/Release/net10.0/Example.dll" > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example output differs from the page"
printf 'vb: all tests and the example passed\n'
