#!/usr/bin/env bash
# Builds the Swift package over the C library, runs its tests and the example of the page.
# Run from anywhere; it goes to the repository root. SKIPPED only when swift is not installed.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v swift >/dev/null 2>&1 || { echo "SKIPPED: Swift: swift is not installed, nothing was tested"; exit 0; }
fail() { printf 'swift: ERROR: %s\n' "$1" >&2; exit 1; }
for tool in python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done
python3 -I tools/gen_swift.py --check
cargo build --release --offline --locked -p ricemath-gum-capi
LIB_DIR="$PWD/target/release"
[ -f "$LIB_DIR/libricemath_gum_capi.so" ] || [ -f "$LIB_DIR/libricemath_gum_capi.dylib" ] \
  || fail "the C library was not built"
SCRATCH="$PWD/target/swift"
mkdir -p "$SCRATCH"
# The replay data are the files that the Java tests read: tests/fixtures/values.tsv and
# values_f32.tsv. No command writes them: they are committed. The test fails when one is absent.
for f in values.tsv values_f32.tsv; do
  [ -s "tests/fixtures/$f" ] || fail "the replay file tests/fixtures/$f is missing"
done
export RICEMATH_GUM_ROOT="$PWD"
LINK=(-Xlinker "-L$LIB_DIR" -Xlinker -rpath -Xlinker "$LIB_DIR")
LOG="$SCRATCH/test.log"
swift test --package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors \
  "${LINK[@]}" 2>&1 | tee "$LOG"
count=$(sed -n 's/^[[:space:]]*Executed \([0-9][0-9]*\) tests\{0,1\}, with 0 failures (0 unexpected).*/\1/p' "$LOG" | tail -n 1)
[ -n "$count" ] && [ "$count" -gt 0 ] || fail "no XCTest test was executed"
if grep -q 'skipped' "$LOG"; then fail "a test was skipped"; fi
# The example and its output come from the page.
EXAMPLE="$SCRATCH/example"
mkdir -p "$EXAMPLE"
python3 -I - "$EXAMPLE" <<'PY'
import re
import sys
from pathlib import Path

text = Path("swift/README.md").read_text(encoding="utf-8")
part = text.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```swift\n(.*?)```", part, re.DOTALL)
out = re.search(r"```text\n(.*?)```", part, re.DOTALL)
if not code or not out:
    sys.exit("swift: ERROR: the page has no example or no output")
main = Path("swift/Sources/RiceMathGumExample/main.swift").read_text(encoding="utf-8")
if main != code.group(1):
    sys.exit("swift: ERROR: RiceMathGumExample/main.swift differs from the example of the page")
Path(sys.argv[1], "expected.txt").write_text(out.group(1), encoding="utf-8")
PY
swift run --package-path swift --scratch-path "$SCRATCH" -Xswiftc -warnings-as-errors \
  "${LINK[@]}" RiceMathGumExample > "$EXAMPLE/actual.txt"
diff -u "$EXAMPLE/expected.txt" "$EXAMPLE/actual.txt" || fail "the example output differs from the page"
printf 'swift: all tests (%s) and the example passed\n' "$count"
