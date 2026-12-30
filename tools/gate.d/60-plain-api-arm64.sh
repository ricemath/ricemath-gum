# The plain calls give the same bits on ARM64 under QEMU as on x86-64 (tests/data/plain_api.tsv).
step "ARM64: the plain calls and their bits (tests/plain_api.rs under QEMU)"
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc
export CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_RUNNER="qemu-aarch64 -L /usr/aarch64-linux-gnu"
cargo test --offline --locked $J -p ricemath-gum --target aarch64-unknown-linux-gnu --test plain_api
