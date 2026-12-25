#!/usr/bin/env bash
# Compiles the Java binding with every lint as an error and runs its tests. Run from the
# repository root after the C library is built (target/release). Offline.
set -euo pipefail
cd "$(dirname "$0")/.."
for tool in javac java; do
  command -v "$tool" >/dev/null 2>&1 || { printf "java: required tool %s is not installed\n" "$tool" >&2; exit 1; }
done
mkdir -p target/java
OUT=$(mktemp -d target/java/classes.XXXXXX)
mapfile -t sources < <(find java/src -name '*.java' | sort)
# -restricted is off: the foreign function calls are restricted by design and run with
# --enable-native-access.
javac -Xlint:all,-restricted -Werror -d "$OUT" "${sources[@]}"
LIB="target/release/libricemath_gum_capi.so"
[ -f "$LIB" ] || LIB="target/release/libricemath_gum_capi.dylib"
for test in CoverageTest ReplayTest ConformityTest ErrorsTest ThreadsTest; do
  printf 'java: %s\n' "$test"
  timeout 55 java -Dricemath.gum.lib="$LIB" --enable-native-access=ALL-UNNAMED \
    -cp "$OUT" "com.ricemath.gum.$test"
done
printf 'java: all tests passed\n'
