#!/usr/bin/env bash
# Build the WebAssembly module and stage it with the licence files in wasm/js/ for `npm pack`.
# The staged files are git-ignored; a built .wasm is never committed. Extra arguments go to cargo.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
cargo build --release --target wasm32-unknown-unknown --manifest-path wasm/Cargo.toml "$@"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm" wasm/js/gum.wasm
cp LICENSE-MIT LICENSE-APACHE NOTICE wasm/js/
echo "build-npm: staged wasm/js/gum.wasm, LICENSE-MIT, LICENSE-APACHE, NOTICE"
