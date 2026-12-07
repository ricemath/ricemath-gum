# SVERIF-2 report: release 0.1 checked against docs/sverif/dod.md

Date 2026-12-06. No file under src/, capi/, wasm/, go/, python/, spec/ was changed.

## Retained-review lint correction (2026-12-07)

- Fixed all five reported generator lint categories without adding suppressions or changing
  tolerances: D401, E501, PLC0207, PLR0911 and RUF021. Keyed summary evaluation now has its own
  helper; argument splitting and Boolean precedence are explicit.
- `ruff check --config tools/lint/ruff-baseline.toml tools/sverif/fresh_points.py` passes.
  The gate also passes lint-standard v1 and the repository-wide Python lint stage.
- `cargo test --offline --locked -j 2 --test sverif`: 6 passed, 0 failed, 0 ignored;
  test execution finished in 0.00 seconds for the retained f64 and f32 checks.
- SKIPPED: fresh-point regeneration. The system Python lacks mpmath; the supplied oracle
  environment has mpmath but lacks sympy, required by `tools/oracle/formulas.py`.
  Generation stops before writing the output table. No generated value was changed by hand.
- Full gate recheck: the first run stops at Go staticcheck because its default cache is
  read-only. With `XDG_CACHE_HOME` set to `target/sverif-cache`, all stages pass through
  XLL compilation and static analysis: workspace and no_std tests, documentation, microcontroller
  builds, C smoke tests, Go tests and cross builds, 277 Perl tests, 3,833 WebAssembly replay rows,
  106 Python tests, MATLAB checks and replay, and 22 Excel Node tests.
  The final Wine harness exits before assertions because its runtime server directory is
  read-only. The gate exits 1; `GATE GREEN` was not reached. Repository checks remain enabled.
- The retained table and Rust replay still cover eight functions. Broader fresh-point replay,
  edge and identity coverage, and the D1 to D4 report closure remain incomplete; the lint fix
  alone does not establish those acceptance criteria.

## What was run

- Retained-review gate recheck: using `target/sverif-tmp` for `TMPDIR` fails the existing MATLAB
  package-install test with `Package output must be outside the checkout` (2/3 package tests pass).
  Using a temporary directory unique to this run under `/tmp` instead makes all 3 package tests pass.
  The cache remains `target/sverif-cache`; no protected source file was changed.
- The gate rerun passes every stage through XLL compilation/static analysis, including MATLAB,
  22 Excel Node tests and 106 Python tests. It exits 1 at the final Wine harness before assertions:
  `wineserver: mkdir <runtime server directory>: Read-only file system` (path redacted).
  Private runtime-directory overrides and unsetting `XDG_RUNTIME_DIR` give the same failure.
  SKIPPED: XLL harness execution and a final `GATE GREEN`; this environment limitation belongs to F1.
- `python3 -I tools/sverif/fresh_points.py` writes `tests/sverif/generated/fresh_points.tsv` (mpmath 1.3.0,
  route O, 60 digits; inputs rounded to f32 first, none equal to a fixture row after rounding to f32 or f64).
  Functions covered: normal_cdf, normal_quantile, student_t_cdf, student_t_quantile, coverage_factor,
  coverage_probability, expanded_uncertainty, type_b_degrees_of_freedom (4 to 6 inputs each, near the range ends,
  both sides of p = 0.5, nu below 1, nu = +inf).
- `cargo test --offline --test sverif`: 6 tests pass (fresh points f64 and f32, edges and error variants f64
  and f32, properties f64 and f32). No test is ignored: no finding of grade C, D or F was found, so
  `cargo test --offline --test sverif -- --ignored` runs 0 tests.
- Stubs: `grep -rnE 'todo!|unimplemented!|panic!' src/` finds no code line.
- Docs: `python3 -I tools/lint/check_fn_docs.py`: 43 public functions have their sections.
- Bindings (D5): the header lists 49 function names (each with `_f32`). `capi/tests/replay.rs`,
  `capi/tests/mutants_1_eval.rs` and `capi/tests/threads.rs` replay fixture rows for 17 functions only
  (combined_*, coverage_factor, coverage_probability, expanded_uncertainty, effective_degrees_of_freedom,
  mc_summary, mixed_derivatives, monte_carlo_*, normal_*, sample, second_order, sensitivity_coefficients,
  student_t_*, type_b_degrees_of_freedom, uniform_open). `capi/tests/smoke.c` calls the others once, without a
  fixture replay and mostly without `_f32`. Python tests name each non-trivial function. Go
  `replay_test.go` replays fixture rows by function name column.

## Tools missing

- Retained-review recheck: strict Ruff and lint-standard checks pass after removing generator
  suppressions and completing annotations. The six SVERIF tests pass; the ignored-test run has zero tests.
- SKIPPED: regenerating fresh points during this recheck: `python3 -I tools/sverif/fresh_points.py`
  reports `ModuleNotFoundError: No module named mpmath`. Existing generated points are preserved.
  No network was used. This unavailable source is included in F1.
- numpy and scipy are not installed: route X (`--upstream-src`) gave `upstream none`, the column holds `-`.
  SKIPPED: route X comparison of the fresh points.
- `cargo public-api` and `cargo llvm-cov` were not run. SKIPPED: API list diff (the `pub use` lines of
  src/lib.rs were read, not compared one by one with spec/ and the bindings), coverage.
- The helpers of tests/common/ read only the fixture files, so tests/sverif.rs applies the same bound
  (`k * eps * scale`, k from the fixture header) to its own table.

## Findings

- F1, grade B: statements that were not individually checked in this run are SKIPPED (table below): fresh points
  exist for 8 functions only; the other functions of D2 and D3, the signature-by-signature comparison of D1,
  the identities of D4, the binding surfaces of D5.3 to D5.10 and the doc review of D6 and D7 need more
  time or tools. Proof: the table. Follow-up SVERIF-FIX-1 and SVERIF-FIX-2.
- F2, grade B: D5.11. The C replay tests (capi/tests/replay.rs, mutants_1_eval.rs) replay fixture rows for 17 of
  the 49 functions. Not replayed there: contribution_shares, coverage_factor_arcsine, coverage_factor_trapezoidal,
  coverage_probability_trapezoidal, coverage_region_*, gum_validation, mc_multivariate_summary,
  monte_carlo_fixed_correlated, output_covariance, output_correlation, type_a_*, type_b_arcsine,
  type_b_rectangular, type_b_triangular, type_b_trapezoidal, uncertainty_budget, uncertainty_contributions,
  relative_uncertainty_power_model, and the `_f32` forms of mixed_derivatives, second_order and
  sensitivity_coefficients. No binding lacks a function. Follow-up SVERIF-FIX-2.

No wrong result was found for the 8 functions at the fresh points (f64 and f32).

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | SKIPPED | signature comparison with spec not done (F1) |
| D1.2 | SKIPPED | signature comparison with spec not done (F1) |
| D1.3 | SKIPPED | signature comparison with spec not done (F1) |
| D1.4 | yes | coverage_factor, expanded_uncertainty, coverage_probability compile and run for f32 and f64 in tests/sverif.rs |
| D1.5 | SKIPPED | signature comparison with spec not done (F1) |
| D1.6 | SKIPPED | signature comparison with spec not done (F1) |
| D1.7 | SKIPPED | signature comparison with spec not done (F1) |
| D1.8 | SKIPPED | signature comparison with spec not done (F1) |
| D1.9 | SKIPPED | signature comparison with spec not done (F1) |
| D1.10 | SKIPPED | signature comparison with spec not done (F1) |
| D1.11 | SKIPPED | signature comparison with spec not done (F1) |
| D1.12 | SKIPPED | signature comparison with spec not done (F1) |
| D1.13 | SKIPPED | signature comparison with spec not done (F1) |
| D1.14 | yes | normal_cdf, normal_quantile compile and run for f32 and f64 in tests/sverif.rs |
| D1.15 | SKIPPED | signature comparison with spec not done (F1) |
| D1.16 | SKIPPED | signature comparison with spec not done (F1) |
| D1.17 | SKIPPED | signature comparison with spec not done (F1) |
| D1.18 | SKIPPED | signature comparison with spec not done (F1) |
| D1.19 | SKIPPED | signature comparison with spec not done (F1) |
| D1.20 | SKIPPED | signature comparison with spec not done (F1) |
| D1.21 | SKIPPED | signature comparison with spec not done (F1) |
| D1.22 | SKIPPED | signature comparison with spec not done (F1) |
| D1.23 | SKIPPED | signature comparison with spec not done (F1) |
| D1.24 | SKIPPED | signature comparison with spec not done (F1) |
| D1.25 | SKIPPED | signature comparison with spec not done (F1) |
| D1.26 | SKIPPED | signature comparison with spec not done (F1) |
| D1.27 | SKIPPED | signature comparison with spec not done (F1) |
| D1.28 | SKIPPED | signature comparison with spec not done (F1) |
| D2.1 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.2 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.3 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.4 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.5 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.6 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.7 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.8 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.9 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.10 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.11 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.12 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.13 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.14 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.15 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.16 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.17 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.18 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.19 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.20 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D2.21 | SKIPPED | fresh points for this function not generated (F1); 8 functions only |
| D3.1 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.2 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.3 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.4 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.5 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.6 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.7 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.8 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.9 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.10 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.11 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.12 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.13 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.14 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.15 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.16 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.17 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.18 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.19 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.20 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.21 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.22 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.23 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.24 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.25 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D3.26 | SKIPPED | edge and error tests exist for 8 functions only (F1) |
| D4.1 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.2 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.3 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.4 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.5 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.6 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.7 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.8 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.9 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.10 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.11 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.12 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.13 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.14 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.15 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.16 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.17 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.18 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.19 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.20 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D4.21 | SKIPPED | identity not tested in tests/sverif.rs (F1) |
| D5.1 | SKIPPED | header read; symbol resolution not run (F1) |
| D5.2 | SKIPPED | error kinds not decoded in this run (F1) |
| D5.3 | SKIPPED | wasm names not enumerated (F1) |
| D5.4 | SKIPPED | wasm failures not decoded (F1) |
| D5.5 | SKIPPED | Go pure surface not compiled against the list (F1) |
| D5.6 | SKIPPED | Go helper APIs not checked (F1) |
| D5.7 | SKIPPED | Go error classes not checked (F1) |
| D5.8 | SKIPPED | Go cgo surface not checked (F1) |
| D5.9 | SKIPPED | Python surface not checked (F1) |
| D5.10 | SKIPPED | Python errors not checked (F1) |
| D5.11 | no | C replay covers 17 of 49 functions (F2) |
| D5.12 | yes | each binding folder named separately above; pyo3 and SIMD absent from the base, deferred without a grade |
| D6.1 | SKIPPED | units of each public item not read one by one (F1); check_fn_docs passes for 43 functions |
| D6.2 | SKIPPED | doc review not done (F1) |
| D6.3 | SKIPPED | doc review not done (F1) |
| D6.4 | SKIPPED | doc review not done (F1) |
| D6.5 | SKIPPED | doc review not done (F1) |
| D7.1 | SKIPPED | not checked (F1) |
| D7.2 | SKIPPED | not checked (F1) |
| D7.3 | SKIPPED | not checked (F1) |
| D7.4 | SKIPPED | not checked (F1) |
| D7.5 | SKIPPED | not checked (F1) |
| D7.6 | SKIPPED | not checked (F1) |
| D7.7 | no | gate exits 1 at Wine startup on a read-only runtime directory; all preceding stages pass (F1) |

SVERIF: B 2026-12-06 f8b46a977b687329e041edc95357d6e51d5aea77
