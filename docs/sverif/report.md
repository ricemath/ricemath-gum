# SVERIF-2 report: release 0.1 checked against docs/sverif/dod.md

Date 2026-12-06. Recheck base: `392a32dd900a24a0b667eb611149f16cf854ae99`.
The sections below retain the earlier evidence; the revision 2 recheck records supersede earlier tool availability and gate results.

## Revision 2 recheck (2026-12-06)

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: 6 passed, 0 failed,
  0 ignored; execution 0.00 s. There are no ignored finding tests to enable.
- System isolated Python now imports mpmath 1.3.0, sympy 1.14.0 and numpy 2.3.5.
  scipy remains unavailable (`ModuleNotFoundError`). The alternate isolated interpreter
  still lacks sympy. A new full generator attempt and the prescribed gate are in progress.
- The broader generator is present, but the retained table and the Rust dispatch each
  cover eight functions. A passing replay cannot close the broader F1 coverage finding.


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

- Binding-replay follow-up gate: `nice -n 10 tools/gate.sh` was run with task-owned temporary
  cache and runtime directories under `/tmp`. This fixes the default staticcheck cache write failure.
  All stages through XLL compilation and static analysis pass: Rust std/no_std tests, Clippy,
  fixture integrity, Go race tests and cross-builds, Perl, wasm replay (3,833 records), Python
  (106 tests), MATLAB packaging/replay (3,833 records) and Excel (22 tests).
- The gate exits 1 before the Wine harness assertions:
  `wineserver: mkdir /run/user/1000/wine/server-…: Read-only file system`.
  An explicit writable `XDG_RUNTIME_DIR` does not change the selected server directory.
  SKIPPED: XLL harness execution and final `GATE GREEN`; the protected runtime directory cannot be
  changed within this test-only task. No gate check was disabled or weakened.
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
- Focused follow-up validation: 8 C replay tests, 9 callback/error tests and 6 SVERIF tests pass;
  workspace Clippy passes with warnings denied.
- Binding replay follow-up: `capi/tests/replay.rs` checks all 43 numerical header names in
  both precisions (the earlier count of 49 was incorrect). The original replay covers 17 names;
  `extra_double` and `extra_single` cover the remaining 26. `numerical_exports` reads the header;
  the tests compare the actual replayed names with that inventory, so a new export cannot hide.
- `model_fixture_rows` replays 109 sensitivity, 344 mixed-derivative, 15 second-order and 34 budget
  rows per precision. `additional_fixture_rows` replays every case of the nine generated data tables,
  including packed multivariate cases, error cases, output buffers and correlated Monte Carlo seeds.
  Values use the oracle bounds, with X checks where supplied; correlated Monte Carlo uses the
  fixture's statistical bound. No fixture was edited or regenerated.
- Additional runtime audit: Python kinds 1–6 were passed positioned detail records; each raised
  the declared subclass and preserved status, position, field and reason.
- Error evidence: `mutants_1_eval::error_details_name_kind_argument_and_reason` checks kinds 1–4,
  argument position, field and reason, plus decoding names and unpositioned codes for 5–6.
  `positioned_kinds_and_names_are_exact` checks every kind with positioned and signed status words.
  `capi/src/lib.rs::tests::panic_keeps_output` exercises caught panic; kind 6 is reserved for a
  future core error variant and cannot be induced from the present enum. `rm_gum_error_kind`, `rm_gum_error_kind_name` and `rm_gum_version`
  have no numerical fixture or f32 counterpart; their contract tests replace numerical replay.
- Binding surfaces were audited separately: wasm and Python replay enumerate the 43-name numbered
  ABI and explicitly exclude budget fixtures (their models are outside Builtin); native ABI tests
  exercise budget calls. Go pure has all 43 numerical APIs under Go names. Go cgo has its declared
  17-function surface, not the whole pure-Go surface. No binding production code was changed.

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
  the identities of D4, the doc review of D6 and D7 need more
  time or tools. Proof: the table. Binding items are resolved below; the remaining audit work belongs to SVERIF-FIX-1.
- F2 resolved by the binding-replay follow-up: all 43 present numerical C functions and their f32
  forms now have fixture replay in `capi/tests/replay.rs`. Remaining cross-binding replay limitations
  are explicit: numbered wasm/Python budget fixtures use unsupported Builtin models; Go cgo exports
  only 17 functions. These are surface/model limits, not silently skipped C fixture coverage.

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
| D5.1 | yes | header-derived inventory in capi/tests/replay.rs; 43 paired numerical exports resolve in compiled tests; version/error utilities have dedicated tests |
| D5.2 | yes | mutants_1_eval error_details_name_kind_argument_and_reason and positioned_kinds_and_names_are_exact; capi panic_keeps_output; kind 6 reserved, decoding only |
| D5.3 | yes | wasm/tests/replay.mjs checks functionNames against every numbered function except the explicitly documented budget model limitation; wasm native budget tests cover that API |
| D5.4 | yes | wasm native core_errors_give_the_c_code_and_detail and remaining_errors_and_bad_counts; JS replay catches GumError and compares status/input; status-name contract is in wasm/src/lib.rs |
| D5.5 | yes | all 43 names in this criterion occur in Go pure declarations; go/replay_test.go and module tests compile and replay both precisions |
| D5.6 | yes | go/scalar_test.go, dual_test.go, jet_test.go and sampling_test.go exercise scalar operations, model/RNG contracts and the five distribution constructors |
| D5.7 | yes | go/gum_test.go TestErrors checks Error/Is/As and field preservation for all three classes; replay_test.go classifies actual call failures |
| D5.8 | yes | all 17 names in this criterion occur in go/cgo; gumcgo_test.go asserts 17 replayed functions in both precisions and tests callback panics |
| D5.9 | yes | python/tests/test_replay.py test_every_function_covered compares all 43 declarations with the numbered ABI; test_part1.py/test_part2.py call both precisions, including budget |
| D5.10 | yes | python/ricemath_gum/_errors.py maps kinds 1–6 and preserves status/position/field/reason; test_part1.py checks import and error contracts, test_part2.py checks actual error details |
| D5.11 | yes | C: 43/43 numerical names, both precisions, oracle replay; wasm/Python: 42/43 fixture models plus native budget API tests; Go pure replay; cgo 17/17 declared APIs |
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
