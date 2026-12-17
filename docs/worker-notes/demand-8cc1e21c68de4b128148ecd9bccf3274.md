# GUM-LINT-CLEAR-ALL

Clear counted lint exceptions in tools/lint/baseline.txt by fixing the code, and keep an exception only when the lint cannot be satisfied, with a specific reason.

Baseline now: src/float.rs 1 (f64-to-f32 round), excel-xll/tests/harness.c 2 (include of .c), src/lib.rs 1 (simd unsafe_code, required by lint standard R1).

Next: confirm check_lints, then remove the harness includes by sharing one translation unit without a .c include, and see whether the f32 cast can be written so clippy accepts it with the same bits.
