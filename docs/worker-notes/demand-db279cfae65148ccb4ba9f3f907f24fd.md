Inspect gate prerequisites and all missing-tool skip paths.
Add early aggregated checks and regression tests without changing check coverage.
Run focused tests and script checks; the factory owns the full gate run.
Inspected executable and Ada/module skip paths; regression expectations now require aggregated MISSING TOOL diagnostics.
- 2026-12-31T15:37:37Z launcher: no commit for 60 s; 153 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, docs/worker-notes/demand-db279cfae65148ccb4ba9f3f907f24fd.md.
Added aggregated preflight, required Ada and language tools, and consistent missing-tool failures; running prerequisite regression suite.
- 2026-12-31T15:39:09Z launcher: no commit for 60 s; 245 s elapsed. Files changed so far: .github/workflows/gate-prerequisites.mjs, AGENTS.md, CHANGELOG.d/gate-missing-tools.md, cobol/tools/run_tests.sh, csharp/check.sh, csharp/pack-check.sh, csharp/pack.sh, docs/worker-notes/demand-db279cfae65148ccb4ba9f3f907f24fd.md, kotlin/gate.sh, php/gate.sh, swift/gate.sh, tests/gate-arm64.mjs.
First regression run: 157/158 passed; fixed three omitted sandbox tool stubs. Added module, standalone-language, and package-mode checks.
All 197 Node prerequisite, ARM64, and Java regression tests pass in 21 seconds. Rust tests and lint/self-tests are running next.
Rust fixture tooling tests pass so far; lint standard and gate-scope self-tests pass. Checking packaged tests and the special gnatcheck PATH.
Final prerequisite/ARM64 suite passes: 186 tests, no skips. Shell syntax, formatting, and parts checks pass; unpacked-crate checks are running.
Repository-mode Rust tests pass (13 tests), as do 8 unpacked-crate tests; check_fn_docs is absent from the package as intended. Removed Cargo package command’s unrelated unused-patch lock entry.
Final checks: missing Ruff and standalone CRAN prerequisites pass; duplicate late PATH setup removed because preflight now owns it. Final Node suite running.
Finished: 201 Node tests pass with zero failures or skips; 13 repository-mode Rust tests and 8 packaged tests pass. Clippy, lint self-tests, shell syntax, formatting, and parts checks pass. Full gate intentionally left to the factory.
