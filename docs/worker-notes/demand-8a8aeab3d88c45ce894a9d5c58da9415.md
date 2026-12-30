Plan: add tools/gate_scope.py (given text), wire tools/gate.sh, add tests/gate_scope.rs, changelog line.
Why: owner row GUM-REVIEW-SKIPS; review must run only changed-language steps.
Done: gate_scope.py sha ok, self-test ok, bash -n ok, test gate_scope passes, clippy/fmt clean on test. Perl scope leaves out 55 steps. Whole gate not run (time). tools/lint/check_lints.py fails on base: baseline.txt missing (not in base).
