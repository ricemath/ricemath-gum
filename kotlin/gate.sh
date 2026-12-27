#!/usr/bin/env bash
# Builds the Kotlin package over the Java package and runs its tests and the example of the page.
# Run from anywhere; it goes to the repository root. SKIPPED only when kotlinc is not installed.
set -euo pipefail
cd "$(dirname "$0")/.."
command -v kotlinc >/dev/null 2>&1 || { echo "SKIPPED: Kotlin: kotlinc is not installed, nothing was tested"; exit 0; }
fail() { printf 'kotlin: ERROR: %s\n' "$1" >&2; exit 1; }
for tool in javac java python3 cargo; do
  command -v "$tool" >/dev/null 2>&1 || fail "required tool $tool is not installed"
done
KOTLINC=$(readlink -f "$(command -v kotlinc)")
STDLIB="$(dirname "$KOTLINC")/../lib/kotlin-stdlib.jar"
[ -f "$STDLIB" ] || fail "kotlin-stdlib.jar is not in ../lib beside $KOTLINC"
python3 -I tools/gen_kotlin.py --check
cargo build --release --offline --locked -p ricemath-gum-capi
LIB="$PWD/target/release/libricemath_gum_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_gum_capi.dylib"
[ -f "$LIB" ] || fail "the C library was not built"
OUT=target/kotlin
rm -rf "$OUT"
mkdir -p "$OUT/java" "$OUT/classes" "$OUT/example"
mapfile -t java_main < <(find java/src/main/java -name '*.java' | sort)
javac --release 22 -d "$OUT/java" "${java_main[@]}"
kotlinc -Werror -jvm-target 22 -cp "$OUT/java" -d "$OUT/classes" \
  kotlin/src/main/kotlin kotlin/src/test/kotlin
CP="$OUT/classes:$OUT/java:$STDLIB"
for t in coverage replay errors page; do
  printf 'kotlin: %s\n' "$t"
  timeout 100 java --enable-native-access=ALL-UNNAMED -Dricemath.gum.lib="$LIB" \
    -cp "$CP" TestMainKt "$t"
done
# The example and its output come from the page.
python3 -I - "$OUT/example" <<'PY'
import re
import sys
from pathlib import Path

text = Path("kotlin/README.md").read_text(encoding="utf-8")
part = text.split("\n## Example\n", 1)[1].split("\n## ", 1)[0]
code = re.search(r"```kotlin\n(.*?)```", part, re.DOTALL)
out = re.search(r"```text\n(.*?)```", part, re.DOTALL)
if not code or not out:
    sys.exit("kotlin: ERROR: the page has no example or no output")
Path(sys.argv[1], "Example.kt").write_text(code.group(1), encoding="utf-8")
Path(sys.argv[1], "expected.txt").write_text(out.group(1), encoding="utf-8")
PY
kotlinc -Werror -jvm-target 22 -cp "$OUT/classes:$OUT/java" -d "$OUT/example/classes" "$OUT/example/Example.kt"
java --enable-native-access=ALL-UNNAMED -Dricemath.gum.lib="$LIB" \
  -cp "$OUT/example/classes:$CP" ExampleKt > "$OUT/example/actual.txt"
diff -u "$OUT/example/expected.txt" "$OUT/example/actual.txt" || fail "the example output differs from the page"
printf 'kotlin: all tests and the example passed\n'
