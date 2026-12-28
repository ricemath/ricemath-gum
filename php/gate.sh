#!/usr/bin/env bash
# Gate of the PHP package: generated files, syntax, tests and the example of the page.
# Run from anywhere; works alone in a new clone. Offline.
set -euo pipefail
here=${BASH_SOURCE[0]}
case "$here" in */*) here=${here%/*} ;; *) here=. ;; esac
cd "$here/.."
command -v php >/dev/null 2>&1 || { echo "SKIPPED: PHP: php is not installed, nothing was tested"; exit 0; }
php -r 'exit(PHP_VERSION_ID >= 80200 ? 0 : 1);' || { echo "php: PHP 8.2 or later is needed, found $(php -r 'echo PHP_VERSION;')" >&2; exit 1; }
php -d ffi.enable=1 -r 'exit(extension_loaded("ffi") ? 0 : 1);' || { echo "php: the extension ffi is not loaded" >&2; exit 1; }
printf 'php: %s\n' "$(php -r 'echo PHP_VERSION;')"

python3 -I tools/gen_php.py --check

cargo build --release --offline --locked -p ricemath-gum-capi
LIB="$PWD/target/release/libricemath_gum_capi.so"
[ -f "$LIB" ] || LIB="$PWD/target/release/libricemath_gum_capi.dylib"
[ -f "$LIB" ] || { echo "php: the C library was not built" >&2; exit 1; }

# The replay data is tests/fixtures/values.tsv and values_f32.tsv: the files that the Java step
# reads. No command of the Java step writes them, so there is nothing to make here.
mkdir -p target/php

while IFS= read -r file; do
  php -l "$file" >/dev/null
done < <(find php/src php/tests -name '*.php' | sort)

for test in coverage replay errors loader page; do
  printf 'php: %s\n' "$test"
  RICEMATH_GUM_LIB="$LIB" timeout 55 php -d ffi.enable=1 -d error_reporting=-1 -d display_errors=1 "php/tests/$test.php"
done
echo "php: all tests passed"
