#!/usr/bin/env bash
# The gate: every check of the repository. Run from anywhere: nice -n 10 tools/gate.sh
# Offline on purpose: nothing here may reach the network. The last line of a green run is
# "GATE GREEN".
set -euo pipefail
export PATH="$HOME/.local/bin:$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.."
export CARGO_NET_OFFLINE=true
J="-j 2"

step() { printf '\n== %s\n' "$*"; }

step "fixtures match tests/fixtures/MANIFEST (standard-library check)"
python3 -I tools/check_fixtures.py

step "each public function is in a spec, each spec names a function module (standard-library check)"
python3 -I tools/check_specs.py

step "each public function has its rustdoc sections (standard-library check)"
python3 -I tools/lint/check_fn_docs.py

step "cargo fmt --check"
cargo fmt --all --check

step "cargo clippy -D warnings"
cargo clippy --offline --locked $J --workspace --all-targets -- -D warnings

have() { command -v "$1" >/dev/null 2>&1 || { echo "SKIPPED: $1 is not installed"; return 1; }; }
step "lint standard v1"
python3 -I tools/lint/check_lints.py
python3 -I tools/lint/check_lints.py --self-test
step "C lint v1"
C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"; C_FILES=$(find capi -name '*.c' 2>/dev/null | sort || true)
if [ -z "$C_FILES" ]; then echo "SKIPPED: no C files"
elif have gcc; then
  W="-Wall -Wextra -Wpedantic -Werror"
  cargo build --offline --locked $J --release --manifest-path capi/Cargo.toml
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -; echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -; done
  if [ -f capi/tests/smoke.c ]; then gcc -std=c99 -g -fsanitize=address,undefined -fno-sanitize-recover=all $C_INC capi/tests/smoke.c target/release/lib*_capi.a -ldl -lpthread -lm -o target/release/lint-asan; target/release/lint-asan > /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES; fi
fi
step "JavaScript lint v1"
JS_FILES=$(find wasm js tools \( -name '*.js' -o -name '*.mjs' \) 2>/dev/null | sort || true)
if [ -z "$JS_FILES" ]; then echo "SKIPPED: no JavaScript files"
elif have node; then
  for f in $JS_FILES; do node --check "$f"; done
fi
if [ -n "$(find wasm/js -name '*.js' 2>/dev/null || true)" ] && have tsc; then tsc -p tools/lint/tsconfig.lint.json; fi
step "Python lint v1"
if have ruff; then ruff check --config tools/lint/ruff-baseline.toml $(find tools tests -name '*.py' | sort); fi
step "shell lint v1"
for f in $(find tools -name '*.sh' | sort); do bash -n "$f"; done

step "cargo test"
cargo test --offline --locked $J --workspace

step "cargo test --no-default-features (no_std mode on the host)"
cargo test --offline --locked $J --no-default-features

step "cargo doc, warnings are errors"
RUSTDOCFLAGS="-D warnings" cargo doc --offline --locked $J --workspace --no-deps

step "no_std build for a microcontroller target (thumbv7em-none-eabihf)"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo build --offline --locked $J --no-default-features --target thumbv7em-none-eabihf
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host"
fi

step "C library: header is generated"
python3 -I tools/gen_capi.py --check

step "C library: release build"
cargo build --offline --locked $J --release -p ricemath-gum-capi
mkdir -p target/capi

step "C library: C99 smoke test"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/smoke.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/capi/smoke
  target/capi/smoke
else
  echo "SKIPPED: cc is not installed; C library smoke test"
fi

step "C library: no_std static library for thumbv7em-none-eabihf"
if rustup target list --installed 2>/dev/null | grep -qx thumbv7em-none-eabihf; then
  cargo rustc --offline --locked $J --release -p ricemath-gum-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf -- -D warnings
  test -s target/thumbv7em-none-eabihf/release/libricemath_gum_capi.a
else
  echo "SKIPPED: rust target thumbv7em-none-eabihf is not installed on this host; no_std C static library"
fi

step "C library: example of docs/c-api.md, static and shared library, output as in the document"
if command -v cc >/dev/null 2>&1; then
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/capi/example
  cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/examples/example.c -L target/release -lricemath_gum_capi -lm -o target/capi/example-shared
  awk '
    $0 == "<!-- expected output of capi/examples/example.c -->" { marker = 1; next }
    marker && $0 == "```text" { block = 1; marker = 0; next }
    block && $0 == "```" { exit }
    block { print }
  ' docs/c-api.md > target/capi/example.expected
  test -s target/capi/example.expected
  target/capi/example > target/capi/example.actual
  diff -u target/capi/example.expected target/capi/example.actual
  LD_LIBRARY_PATH=target/release target/capi/example-shared > target/capi/example-shared.actual
  diff -u target/capi/example.expected target/capi/example-shared.actual
else
  echo "SKIPPED: cc is not installed; C library example"
fi

export PATH="$PATH:$HOME/.local/go/bin:$HOME/.local/bin:$HOME/go/bin"
export GOTOOLCHAIN=local GOPROXY=off GOWORK=off GOFLAGS=
have_go() { command -v go >/dev/null 2>&1 || { echo "SKIPPED: go is not installed; $1"; return 1; }; }

step "Go: build, vet, standard library only (go/)"
if have_go "build, vet, standard library only (go/)"; then
  test ! -e go/go.sum
  ! grep -q '^require' go/go.mod
  (cd go && go build ./... && go vet ./...)
fi

step "Go: gofumpt -l and goimports -l print nothing"
if have_go "gofumpt -l and goimports -l print nothing"; then
  for tool in gofumpt goimports; do
    if have "$tool"; then
      out=$("$tool" -l go)
      if [ -n "$out" ]; then printf '%s\n' "$out"; exit 1; fi
    fi
  done
fi

step "Go: staticcheck and golangci-lint"
if have_go "staticcheck and golangci-lint"; then
  if have staticcheck; then (cd go && staticcheck ./...); fi
  if have golangci-lint; then (cd go && golangci-lint run ./...); fi
fi

step "Go: tests with the race detector, benchmarks once"
if have_go "tests with the race detector, benchmarks once"; then
  if command -v cc >/dev/null 2>&1; then
    (cd go && CGO_ENABLED=1 go test -race -count=1 ./... && CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...)
  else
    echo "SKIPPED: cc is not installed; Go race detector and cgo package"
    (cd go && CGO_ENABLED=0 go test -count=1 ./... && CGO_ENABLED=0 go test -run '^$' -bench . -benchtime 1x ./...)
  fi
fi

step "Go: cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"
if have_go "cross builds linux/arm64 darwin/arm64 windows/amd64 js/wasm, big-endian linux/s390x"; then
  for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
    (cd go && CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...)
  done
  (cd go && CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...)
fi

PATH="$PATH:$HOME/perl5/bin"; export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"

perl_files() { find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort; }
perl_test2=false
if perl -MTest2::V0 -e1 2>/dev/null; then perl_test2=true; fi

step "Perl: perl -c and podchecker (perl/)"
if have perl; then
  for f in $(perl_files); do
    if [ "$perl_test2" = false ] && [ "${f##*.}" = t ]; then
      echo "SKIPPED: Perl module Test2::V0 is not installed; syntax check $f"
    else
      perl -Iperl/lib -c "$f"
    fi
  done
  if have podchecker; then
    for f in $(perl_files | grep '\.pm$'); do
      out="$(podchecker -warnings -warnings "$f" 2>&1)" || { printf '%s\n' "$out"; exit 1; }
      if printf '%s\n' "$out" | grep -qE '\*\*\* (ERROR|WARNING)'; then printf '%s\n' "$out"; exit 1; fi
    done
  fi
fi

step "Perl: perlcritic severity 3 with perl/.perlcriticrc"
bad="$(grep -rnE '##[[:space:]]*no critic' perl --include='*.pm' --include='*.t' --include='*.pl' --include='Makefile.PL' | grep -vE '## no critic \([A-Za-z:]+\) -- .+' || true)"
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
if have perlcritic; then
  for f in $(perl_files); do perlcritic --profile perl/.perlcriticrc "$f"; done
fi

step "Perl: perltidy -st shows no change"
if have perltidy; then
  for f in $(perl_files); do perltidy --profile=perl/.perltidyrc -st "$f" | diff -u "$f" -; done
fi

step "Perl: tests under prove"
if [ "$perl_test2" = true ]; then
  prove -I perl/lib -r perl/t
else
  echo "SKIPPED: Perl module Test2::V0 is not installed"
fi

step "WebAssembly: module builds; types check and fixture replay under Node, same bits as the native build"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    cargo build --offline --locked $J --release -p ricemath-gum-wasm --target wasm32-unknown-unknown
    mkdir -p target/wasm
    cp target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm target/wasm/
    node wasm/tests/check-types.mjs
    cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/wasm/fixture_results.tsv
    node wasm/tests/replay.mjs
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly fixture replay"
  fi
fi

step "WebAssembly: example of docs/wasm.md, output as in the document"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    awk '
      $0 == "<!-- expected output of wasm/js/example.mjs -->" { marker = 1; next }
      marker && $0 == "```text" { block = 1; marker = 0; next }
      block && $0 == "```" { exit }
      block { print }
    ' docs/wasm.md > target/wasm/example.expected
    test -s target/wasm/example.expected
    node wasm/js/example.mjs target/wasm/ricemath_gum_wasm.wasm > target/wasm/example.actual
    diff -u target/wasm/example.expected target/wasm/example.actual
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; WebAssembly example"
  fi
fi

step "Python: ruff check and ruff format --check (python/)"
if have ruff; then
  ruff check --config tools/lint/ruff.toml --select ALL python && ruff format --config tools/lint/ruff.toml --check python
fi

step "Python: package tests under pytest (ctypes over the C library)"
if python3 -c 'import pytest' 2>/dev/null; then
  mkdir -p target/python
  cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/python/fixture_results.tsv
  PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1 RICEMATH_GUM_LIB="$PWD/target/release/libricemath_gum_capi.so" RICEMATH_GUM_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
else
  echo "SKIPPED: pytest is not installed"
fi

step "MATLAB: generated files match the C header"
python3 -I tools/matlab/gen_mex.py --check

step "MATLAB: miss_hit mh_style, mh_lint, mh_metric --ci (matlab/)"
bad="$(grep -rnE 'mh:ignore_style|pragma Justify' matlab --include='*.m' | grep -vE 'mh:ignore_style -- .+|pragma Justify\(mh_metric, "[^"]+", "[^"]+"\);' || true)"
if [ -n "$bad" ]; then printf '%s\n' "$bad"; exit 1; fi
for tool in mh_style mh_lint mh_metric; do
  if have "$tool"; then
    if [ "$tool" = mh_metric ]; then "$tool" --ci matlab/; else "$tool" matlab/; fi
  fi
done

step "MATLAB: MEX gateway C lint"
if have mkoctfile; then
  M_INC="$(mkoctfile -p OCTINCLUDEDIR)"
  M_FLAGS="-std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla"
  if have gcc; then gcc $M_FLAGS -fanalyzer -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$M_INC" -c matlab/src/mex_core.c -o /dev/null; fi
  if have clang-tidy; then clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- $M_FLAGS -Icapi/include -Imatlab/src -Imatlab/generated -isystem "$M_INC"; fi
  if have cppcheck; then cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c; fi
fi

step "MATLAB: mkoctfile --mex build and Octave tests"
if have octave && have mkoctfile; then
  cargo build --offline --locked $J --release -p ricemath-gum-capi
  mkdir -p target/matlab
  CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_gum_mex.mex
  cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/matlab/fixture_results.tsv
  RICEMATH_GUM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
fi

JS_TOOLS="${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}"
export PATH="$JS_TOOLS/node_modules/.bin:$PATH"

step "Excel: functions.json matches the JSDoc"
if [ -f excel/tools/addin.mjs ]; then
  if have node; then node excel/tools/addin.mjs functions-json --check; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; functions.json check"
fi

step "Excel: tsc --strict --noEmit"
if have tsc; then
  tsc -p excel/tsconfig.json --noEmit
  if [ -d "$JS_TOOLS/node_modules/@types/node" ]; then
    tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts
  else
    echo "SKIPPED: @types/node is not installed; Excel test types"
  fi
fi

step "Excel: eslint (typescript-eslint strict) and prettier --check"
find excel -type f \( -name '*.ts' -o -name '*.js' -o -name '*.mjs' \) -exec awk '
  /eslint-disable/ && $0 !~ /^[[:space:]]*\/\/ eslint-disable-next-line [@A-Za-z0-9_\/-]+(, ?[@A-Za-z0-9_\/-]+)* -- [^[:space:]].*$/ {
    printf "%s:%d: eslint-disable needs a named rule and -- <reason>\n", FILENAME, FNR
    bad = 1
  }
  END { exit bad }
' {} +
if have eslint; then
  if [ -d "$JS_TOOLS/node_modules/typescript-eslint" ]; then
    eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
  else
    echo "SKIPPED: typescript-eslint is not installed"
  fi
fi
if have prettier; then prettier --config excel/package.json --check excel; fi

step "Excel: manifest check"
if [ -f excel/manifest.xml ]; then
  if have node; then node excel/tools/addin.mjs check-manifest; fi
else
  echo "SKIPPED: excel/manifest.xml is not present; manifest check"
fi

step "Excel: custom functions under Node over the wasm module"
if have node; then
  if rustup target list --installed 2>/dev/null | grep -qx wasm32-unknown-unknown; then
    RICEMATH_GUM_WASM="$PWD/target/wasm/ricemath_gum_wasm.wasm" RICEMATH_GUM_RESULTS="$PWD/target/wasm/fixture_results.tsv" node --experimental-strip-types --test excel/tests/*.test.ts
  else
    echo "SKIPPED: rust target wasm32-unknown-unknown is not installed; Excel custom functions"
  fi
fi

step "Excel: add-in build"
if [ -f excel/tools/addin.mjs ]; then
  if have node && have tsc; then node excel/tools/addin.mjs build target/excel/dist; fi
else
  echo "SKIPPED: excel/tools/addin.mjs is not present; add-in build"
fi

XLL_CC=x86_64-w64-mingw32-gcc
XLL_TARGET=x86_64-pc-windows-gnu
xll_ready() {
  if ! command -v "$XLL_CC" >/dev/null 2>&1; then echo "SKIPPED: $XLL_CC is not installed"; return 1; fi
  if ! rustup target list --installed 2>/dev/null | grep -qx "$XLL_TARGET"; then echo "SKIPPED: Rust target $XLL_TARGET is not installed"; return 1; fi
}
XLL_FLAGS="-std=c11 -O2 -Wall -Wextra -Wpedantic -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -Werror -Icapi/include -Iexcel-xll/src"
step "XLL: capi static library (windows-gnu)"
if xll_ready; then
  cargo build --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-gum-capi
fi
step "XLL: cross build with -Werror"
if xll_ready; then
  mkdir -p target/xll
  NATIVE=$(cargo rustc --offline --locked $J --release --target "$XLL_TARGET" -p ricemath-gum-capi --lib --crate-type staticlib -- --print native-static-libs 2>&1 | sed -n 's/.*native-static-libs: //p')
  NATIVE=${NATIVE:--lkernel32 -ladvapi32 -lntdll -luserenv -lws2_32 -lbcrypt}
  XLL_LIB="target/$XLL_TARGET/release/libricemath_gum_capi.a"
  # Thread-local operands need GCC runtime support; keep it inside the binaries.
  $XLL_CC $XLL_FLAGS -static-libgcc -shared excel-xll/src/xll.c "$XLL_LIB" $NATIVE -o target/xll/ricemath_gum.xll
  $XLL_CC $XLL_FLAGS -static-libgcc excel-xll/tests/harness.c "$XLL_LIB" $NATIVE -o target/xll/harness.exe
fi
step "XLL: clang-tidy and cppcheck"
if command -v "$XLL_CC" >/dev/null 2>&1; then
  XLL_INC="$($XLL_CC -print-sysroot)/include"
  if [ ! -f "$XLL_INC/windows.h" ]; then XLL_INC="/usr/x86_64-w64-mingw32/include"; fi
  if have clang-tidy; then clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 $XLL_FLAGS -isystem "$XLL_INC"; fi
  if have cppcheck; then cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c; fi
else
  echo "SKIPPED: $XLL_CC is not installed; XLL lint"
fi
step "XLL: UDF harness under wine"
if xll_ready && have wine; then
  cargo run --offline --locked $J --quiet -p ricemath-gum-wasm --example fixture_results > target/xll/fixture_results.tsv
  WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_gum.xll target/xll/fixture_results.tsv tests/fixtures
fi

printf '\nGATE GREEN\n'
