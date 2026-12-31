Implement the exact-number checker and in-memory regression cases first.
Derive the initial Rust scope from tracked sources without changing library code.
Add the gate fragment, contributor rule, documentation and changelog part.
Run focused self-tests, scope checks and lint; leave the full gate to merge tests.
Read repository rules and lint config; initial rounded-third self-test failed as required. CodeGraph has no indexed symbols; implement lexical masking next.
Implemented Rust lexical masking and all requested self-test cases; self-test passes. Scope audit matches expected 23 passes and 16 refused literals in conformity_nodes.rs. Fixed Ruff naming and quote diagnostics.
