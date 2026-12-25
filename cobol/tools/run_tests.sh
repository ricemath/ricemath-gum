#!/bin/sh
# Build and run all tests of cobol/ against the C library of target/release.
# Needs cobc (GnuCOBOL 3 or later) and gcc; a missing tool is an error.
set -eu
root=$(cd "$(dirname "$0")/../.." && pwd)
cd "$root"
for tool in cobc gcc; do
  command -v "$tool" >/dev/null 2>&1 || { echo "run_tests: required tool $tool is not installed" >&2; exit 1; }
done
lib=$(ls target/release/lib*_capi.a 2>/dev/null | head -n 1)
[ -n "$lib" ] || { echo "run_tests: build capi first (cargo build --release --manifest-path capi/Cargo.toml)" >&2; exit 1; }
out="target/release/cobol"
mkdir -p "$out"
gcc -std=c99 -O1 -Icapi/include cobol/tools/c_reference.c "$lib" -ldl -lpthread -lm -o "$out/c_reference"
"$out/c_reference" > "$out/reference.tsv"
gcc -std=c99 -O1 -c cobol/tools/helper.c -o "$out/helper.o"
for t in check check_more; do
  cobc -x -Wall -I cobol/copy -o "$out/$t" "cobol/test/$t.cob" "$out/helper.o" "$lib" -ldl -lpthread -lm
done
sh cobol/tools/check_coverage.sh
cobc -x -Wall -I cobol/copy -o "$out/check_scores" cobol/test/check_scores.cob "$out/helper.o" "$lib" -ldl -lpthread -lm
"$out/check_scores" tests/data/comparison.tsv tests/data/conformity.tsv
"$out/check" tests/fixtures/values.tsv "$out/reference.tsv"
"$out/check_more" tests/data/multivariate.tsv tests/data/gum_validation.tsv tests/data/mc_multivariate.tsv \
  tests/fixtures/values.tsv
