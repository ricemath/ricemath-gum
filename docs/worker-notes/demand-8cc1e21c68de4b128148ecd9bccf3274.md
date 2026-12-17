# GUM-LINT-CLEAR-ALL

Clear counted lint exceptions in tools/lint/baseline.txt by fixing the code, and keep an exception only when the lint cannot be satisfied, with a specific reason.

Baseline now: src/float.rs 1 (f64-to-f32 round), excel-xll/tests/harness.c 2 (include of .c), src/lib.rs 1 (simd unsafe_code, required by lint standard R1).

Next: confirm check_lints, then remove the harness includes by sharing one translation unit without a .c include, and see whether the f32 cast can be written so clippy accepts it with the same bits.
- 2026-12-17T15:28:03Z launcher: no commit for 60 s; 219 s elapsed. Files changed so far: docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md.
- 2026-12-17T15:29:11Z launcher: no commit for 60 s; 287 s elapsed. Files changed so far: docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md.
- 2026-12-17T15:30:17Z launcher: no commit for 60 s; 353 s elapsed. Files changed so far: docs/worker-notes/demand-8cc1e21c68de4b128148ecd9bccf3274.md.
