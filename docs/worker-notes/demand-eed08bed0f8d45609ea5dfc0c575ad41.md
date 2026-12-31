Implement the exact-number checker and in-memory regression cases first.
Derive the initial Rust scope from tracked sources without changing library code.
Add the gate fragment, contributor rule, documentation and changelog part.
Run focused self-tests, scope checks and lint; leave the full gate to merge tests.
Read repository rules and lint config; initial rounded-third self-test failed as required. CodeGraph has no indexed symbols; implement lexical masking next.
Implemented Rust lexical masking and all requested self-test cases; self-test passes. Scope audit matches expected 23 passes and 16 refused literals in conformity_nodes.rs. Fixed Ruff naming and quote diagnostics.
Added the exact three-line gate fragment, two contributor-rule lines, arithmetic/marks documentation and changelog part. Focused self-test, live scope check and Ruff all pass; now verify CLI failures and gate integration.
CLI regressions passed for rounded-third rejection, exact-fraction acceptance, empty marks and missing files using in-memory reads. Page checks pass. Base-text comparison was truncated by command output tooling; verify the narrow diff instead.
Finished all requested implementation and documentation. Self-test, 23-file scope check, CLI regression checks, exact gate fragment, Ruff, page checks and diff/path checks pass. Full tools/gate.sh was not run, as instructed; factory validation remains.
