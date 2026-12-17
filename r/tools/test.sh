#!/usr/bin/env bash
# Build the C library, install the R package into target/r-lib and run its tests.
set -euo pipefail
cd "$(dirname "$0")/../.."
export PATH="$PATH:$HOME/.local/rlang/bin"
export RICEMATH_GUM_ROOT="$PWD"
cargo build --offline --locked -j 2 --release -p ricemath-gum-capi
mkdir -p target/r-lib
R CMD INSTALL --preclean --clean -l target/r-lib r
R_LIBS="$PWD/target/r-lib" Rscript -e 'testthat::test_dir("r/tests/testthat", package = "ricemathgum", load_package = "installed", stop_on_failure = TRUE)'
