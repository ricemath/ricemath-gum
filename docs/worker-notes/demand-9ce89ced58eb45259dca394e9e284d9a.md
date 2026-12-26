# Worker notes demand-9ce89ced58eb45259dca394e9e284d9a
Plan: add .github/cross.toml; set CROSS_CONFIG in release-ci.yml job emulated; add a test in capi/tests/ reading both files; fix wasm/src/lib.rs:1026 char cast for ARM Linux; check aarch64 target.
Read AGENTS.md first; gate not run in full (time limit).
- Done: cross.toml, wasm c_char fix, capi/tests/cross_config.rs (3 tests pass), aarch64 check exit 0. release-ci.yml already sets CROSS_CONFIG conditionally after QEMU step: no edit needed.
