step "SVERIF: value-producing C, ctypes and JS examples in both precisions"
cc -std=c99 -Wall -Wextra -Werror -pedantic -Icapi/include capi/tests/sverif_runtime.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/sverif-runtime
target/sverif-runtime
PYTHONPATH=python python3 python/examples/sverif_examples.py
node wasm/tests/sverif_examples.mjs target/wasm/ricemath_gum_wasm.wasm
