# Gate parts run before the language builds; prepare each example's artifacts here.
step "SVERIF: build the C and WebAssembly libraries for the binding examples"
cargo build --offline --locked $J --release -p ricemath-gum-capi
cargo build --offline --locked $J --release -p ricemath-gum-wasm --target wasm32-unknown-unknown

step "SVERIF: value-producing C, ctypes and JS examples in both precisions"
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/tests/sverif_runtime.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/sverif-runtime
target/sverif-runtime
PYTHONPATH=python RICEMATH_GUM_LIB="$PWD/target/release/libricemath_gum_capi.so" python3 python/examples/sverif_examples.py
node wasm/tests/sverif_examples.mjs target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm
