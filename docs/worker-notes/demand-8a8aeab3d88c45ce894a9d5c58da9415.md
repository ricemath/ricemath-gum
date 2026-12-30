# GUM-REVIEW-SKIPS: notes
- Plan: add tools/gate_scope.py (verbatim from packet), gate.sh SCOPED block after cd line, Rust test in tests/, changelog line.
- Do not run full gate. Verify: --self-test, bash -n, shorten() check.
- wrote gate_scope.py; self-test ran
- tests/gate_scope.rs + changelog added; cargo test run
