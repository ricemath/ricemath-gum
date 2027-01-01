# SVERIF revision 2 recheck

Current repair dispositions are in the final section, "Offline finding repairs". Earlier
commands, statuses and environment limitations below are historical observations.

Date: 2026-12-06. Base: `392a32dd900a24a0b667eb611149f16cf854ae99`.
This supersedes the earlier report. `yes` means the named evidence establishes the statement;
`no` means its full acceptance condition is not established, not necessarily a production defect.
`SKIPPED` means a required source or tool remains unavailable. No numerical production defect
was demonstrated. The overall grade remains B because verification findings remain open.

## Recheck 2 (after the R2 fix rows)

Date: 2026-12-07. Base: `b3327af0`, after the merge of all six R2 fix rows. This section
supersedes the grade line of revision 2; the new grade line is the last line of this file.

- `cargo test --offline --test sverif`: 27 passed, 0 failed, 0 ignored, 0.24 s. No test of
  tests/sverif.rs carries `#[ignore]`; no ignore was removed by this row because the fix rows
  had removed all of them. `fresh_replay_covers_every_numerical_export` and
  `nonfinite_reference_is_rejected` are active and pass.
- New active evidence from the fix rows, mapped to statements in the table below:
  `shared_surface_both_types` and `foreign_float_implementation_is_rejected_by_seal` (D1.22
  to D1.24); `nonnegative_third_derivative_increases_variance` (D4.4); `identities_both_types`
  (strict p monotonicity of k for D4.8, positive-scale correlation invariance for D4.18,
  common translation and reflection of the validation result for D4.21);
  `infinite_degrees_of_freedom_is_exact` and `nonfinite_reference_is_rejected` (D7.2).
- Tests named by the R2-3 row but not mapped case by case in this report:
  `edges_f32/f64`, `boundaries_both_types`, `distribution_parameter_order_both_types`,
  `target_rounding_changes_contract_boundary`, `derivative_and_mc_boundaries`,
  `mc_digit_and_model_boundaries`, `adaptive_adjacent_probability_batches`,
  `summary_adjacent_ranks_and_ties`. They pass, but the D3 rows need a conjunct-by-conjunct
  map to them before a D3 row can be `yes`. The R2-3 row did not write that map.
- Oracle tool retry: running Python (system or the isolated oracle interpreter) needed an
  approval that this session did not have, so `fresh_points.py --check-duplicates` was not
  rerun here. The table and generator are unchanged since R2-2, whose run is recorded above.
- D1.27 stays SKIPPED: importable packages are not the upstream documentation inventories
  that the statement needs (see the D1.27 section).
- Gate: see "Gate recheck 2" at the end of this file.

## Deterministic fresh replay update

This task extends `tests/sverif.rs::fresh_points_f64` and `fresh_points_f32` to
36 of the 43 numerical exports. The original eight dispatches and bounds remain.
The regenerated table contains independent 60-digit mpmath values. Analytic models
and their partials are evaluated with mpmath; exact polynomial-degree rules eliminate
numerical differentiation residuals for mathematically zero higher partials. The
fresh generator needs mpmath only, and never imports or calls the crate.

Each returned scalar, contribution/share entry, budget coefficient, all ten mixed
partials, Type A field, six scalar-summary fields, validation difference/tolerance/
boolean, and output covariance/correlation entry has its own reference row and scale.
The replay checks complete field sets per argument tuple and checks every element
of the summary's sorted values buffer. Infinite effective degrees of freedom are
matched exactly with finite zero scale. Nonfinite references/scales are rejected.
The nonfinite regression is now active; the all-export completeness regression
remains ignored because the Monte Carlo group is incomplete.

`fresh_points.py --check-duplicates` checks target-rounded argument tuples against
both main tables and every spec-named additional data table, including f32 twins.
It projects unused columns and output selectors away before comparing. This check
caught reused shape-factor and region-factor inputs; those points were replaced
before generation. No protected fixture or production file changed.

Fresh route O is available for the deterministic groups below. The installed
oracle interpreter also provides scipy, so optional fresh normal CDF/quantile
route X values can be requested with `--upstream-src`; the retained table uses O.
Existing fixture O/S/X and module properties remain separate supporting evidence,
and are not counted as fresh replay. No new source text or citation locator was read.

The Monte Carlo group (`uniform_open`, `sample`, `monte_carlo_fixed`,
`monte_carlo_adaptive`, `monte_carlo_fixed_correlated`, `mc_multivariate_summary`,
`mc_coverage_region_factor`) is replayed by `fresh_stochastic_f32/f64` and
`fresh_multivariate_f32/f64` against mpmath (raw-word mappings, transforms, Student-t rank bounds,
fixed/adaptive/correlated summaries, empirical region ranks). All 43 exports now have fresh replay.
D2.10, D2.12, D2.19 and D2.20 are closed; F1 remains open only for other audit/boundary findings.

Validation of this update is recorded below after the final gate run.
Earlier command observations below describe the preceding recheck, not this update.

## Commands and evidence

- `nice -n 10 cargo test --offline --locked -j 2 --test sverif`: initially 6 passed,
  0 failed, 0 ignored, execution 0.00 s. No previous finding test needed its ignore removed.
  The final run: 6 passed, 0 failed, 2 ignored, execution 0.12 s. Both ignored
  regressions identify the remaining F1 and new F3 findings. Shared fixture replay now
  accompanies each of the eight fresh dispatches through tests/common/.
- `cargo test --offline --locked -j 2 --test sverif -- --ignored`: the two new regressions
  fail as intended in 0.00 s: missing fresh dispatch and nonfinite-reference acceptance.
  Their ignore reasons identify the open findings; production behavior is unchanged.
- Isolated system Python: mpmath 1.3.0, sympy 1.14.0, numpy 2.3.5 import successfully.
  `python3 -I -c 'import scipy'` raises `ModuleNotFoundError`. The alternate isolated
  oracle interpreter lacks sympy. No source was downloaded or new locator claimed.
- Isolated `python3 -I`, invoking
  `runpy.run_path("tools/sverif/fresh_points.py")["main"]()`, succeeds at 60 digits:
  450 rows across 34 base functions. The tracked
  table is preserved from the base because generated output is outside the packet's allowed
  paths. The generated output was inspected as temporary build output only, never hand edited.
- Generator audit: its keys omit nine of the 43 public numerical functions. It emits
  `effective_degrees_of_freedom` with oracle `+inf` and scale `nan` for all infinite nu.
  Its duplicate check reads only values.tsv and values_f32.tsv, not additional spec data.
  Contributions currently generate only the returned norm, not every output-buffer entry.
- Optional tool retry: cargo-public-api remains unavailable; the direct normalized
  signature comparison substitutes only for the Rust function-signature check, not a full
  public-type inventory. cargo-llvm-cov is available.
  `nice -n 10 cargo llvm-cov --offline --locked -j 2 --test sverif --summary-only`
  passes (6 tests, 2 ignored); focused line coverage is 16.86%, with entire propagation,
  derivative, sampling and summary modules unexecuted by this focused target. This does
  not describe coverage of the full workspace suite and does not close F1 or D7.5.
- Signature audit: all 43 spec signatures match their anchored Rust declarations after
  whitespace and trailing-comma normalization. Module tests compile both precisions.
- `check_specs`: 21 specs, 43 functions, 43 implemented, all consistent.
  `check_fn_docs`: 43 public functions have their required sections. Fixture integrity:
  seven files match MANIFEST. These structural checks alone do not prove D6 or D7 fully.
- Workspace and no_std tests and all 46 core doctests pass in the prescribed gate attempt.
  Existing property tests below were read before assigning their evidence; this is a recheck,
  not a claim of blind test authorship. Fixture replay is not relabeled as fresh-point evidence.

## Gate recheck

The prescribed command used `TMPDIR` and `XDG_CACHE_HOME` under target, with `nice -n 10`.
It exits 1 during MATLAB/Octave tests. Both replay summaries report zero differences
(3 error-kind rows and 3,833 full rows). Per-file BIST counts identify `test_pkg.m`:
2/3 pass. A verbose rerun of that file reports `Package output must be outside the checkout`
in its first test, which chooses its package staging folder with `tempname()`.
The mandated local TMPDIR therefore conflicts with the existing packaging destination guard.
No protected packaging or gate file was changed. Excel and XLL stages were not reached
in this gate attempt; previous evidence is not presented as a new successful gate.
A separate Wine startup retry (`wine cmd /c exit`, using task-local prefix/cache/temp)
exits 1 before any harness assertion: its runtime server directory is read-only.
SKIPPED: XLL runtime assertions; this restriction persists independently of the Octave failure.
Final focused std/no_std replay passes (6 tests, 2 finding-linked ignores), as does final
workspace all-target Clippy with warnings denied. `GATE GREEN` was not reached.

## Findings

Recheck 4 status (row GUM-SVERIF-4-RECHECK-3): F1 **still open, grade B**, now narrowed to
D3.1, D3.2, D3.4, D3.22, D6.1 to D6.5, D7.1 and D7.3, with D1.27 SKIPPED. F2, F3 and F4 stay
closed. See "Recheck 4 (row GUM-SVERIF-4-RECHECK-3)" at the end of this file.

Recheck 2 status: F1 **still open, grade B**. Fresh replay now covers all 43 exports and
D1.22 to D1.24, D4.4, D4.18 and D4.21 are now yes; still `no`: the D3 boundary rows,
D4.8 to D4.12, D6.1 to D6.5, D7.1, D7.3 to D7.5, with D1.27 SKIPPED. F2 and F3 stay closed.
F4: see "Gate recheck 2" at the end of this file. The earlier text below is history.

- F1 **open, grade B**: fresh-point coverage, remaining boundary/identity assertions,
  shared API contracts, documentation and validation audits are incomplete. The deterministic
  update now replays 36 functions and every generated result field.
  `fresh_replay_covers_every_numerical_export` remains ignored: its 43-name inventory
  reports the seven remaining Monte Carlo-group functions named above.
  Every earlier SKIPPED statement was reconsidered below. Available signatures, normal/t
  fresh checks and existing identities now have evidence; incomplete audits are `no`.
- F2 **closed**: the binding fix retains header-derived C replay of all 43 numerical
  exports in both precisions; version/error utilities have separate contract tests.
  `capi/tests/replay.rs` replays original and additional model/data cases. Workspace replay
  and error-contract tests pass. The D5 table retains the explicit wasm/Python budget-model
  limitation and the 17-function cgo surface; those limits are not hidden omissions.
- F3 **closed by deterministic replay prerequisites**: the comparator now rejects
  nonfinite oracle/actual values, nonfinite or negative scales, and nonfinite computed
  bounds. Mathematical infinite expectations require an exact bit match and finite
  scale. The generator gives infinite effective degrees of freedom a zero scale.
  `nonfinite_reference_is_rejected` is active and passes; no tolerance was widened.

- F4 revision 2 change: `matlab/tests/test_pkg.m` now picks a temporary root outside the checkout
  when `TMPDIR` lies inside it. `build_pkg` keeps its destination rule. Not yet run: the gate run
  was blocked in this session.

- F4 **open, grade B**: the required gate environment conflicts with the MATLAB package
  test's existing destination guard. `matlab/tests/test_pkg.m` is its failing native
  regression; it is not ignored or changed by this row. The failure occurs before package
  installation and demonstrates a test-environment conflict, not a numerical discrepancy.
  Reproduction and the exact rejection are recorded above. A separate follow-up must
  reconcile the temporary-directory policy without weakening protected-source checks.

## Statements

| Id | Result | Evidence |
|---|---|---|
| D1.1 | yes | Normalized spec/budget.yaml signature equals its src declaration; tests/budget.rs compiles calls for both types in workspace/no_std runs |
| D1.2 | yes | Normalized spec/combine.yaml signature equals its src declaration; tests/combine.rs compiles calls for both types in workspace/no_std runs |
| D1.3 | yes | Normalized spec/contributions.yaml signature equals its src declaration; tests/contributions.rs compiles calls for both types in workspace/no_std runs |
| D1.4 | yes | Normalized spec/coverage.yaml signature equals its src declaration; tests/coverage.rs compiles calls for both types in workspace/no_std runs |
| D1.5 | yes | Normalized spec/coverage_region.yaml signature equals its src declaration; tests/coverage_region.rs compiles calls for both types in workspace/no_std runs |
| D1.6 | yes | Normalized spec/coverage_shapes.yaml signature equals its src declaration; tests/coverage_shapes.rs compiles calls for both types in workspace/no_std runs |
| D1.7 | yes | Normalized spec/dual.yaml signature equals its src declaration; tests/dual.rs compiles calls for both types in workspace/no_std runs |
| D1.8 | yes | Normalized spec/gum_validation.yaml signature equals its src declaration; tests/gum_validation.rs compiles calls for both types in workspace/no_std runs |
| D1.9 | yes | Normalized spec/jet.yaml signature equals its src declaration; tests/jet.rs compiles calls for both types in workspace/no_std runs |
| D1.10 | yes | Normalized spec/mc_correlated.yaml signature equals its src declaration; tests/mc_correlated.rs compiles calls for both types in workspace/no_std runs |
| D1.11 | yes | Normalized spec/mc_multivariate.yaml signature equals its src declaration; tests/mc_multivariate.rs compiles calls for both types in workspace/no_std runs |
| D1.12 | yes | Normalized spec/monte_carlo.yaml signature equals its src declaration; tests/monte_carlo.rs compiles calls for both types in workspace/no_std runs |
| D1.13 | yes | Normalized spec/multivariate.yaml signature equals its src declaration; tests/multivariate.rs compiles calls for both types in workspace/no_std runs |
| D1.14 | yes | Normalized spec/normal.yaml signature equals its src declaration; tests/normal.rs compiles calls for both types in workspace/no_std runs |
| D1.15 | yes | Normalized spec/sampling.yaml signature equals its src declaration; tests/sampling.rs compiles calls for both types in workspace/no_std runs |
| D1.16 | yes | Normalized spec/second_order.yaml signature equals its src declaration; tests/second_order.rs compiles calls for both types in workspace/no_std runs |
| D1.17 | yes | Normalized spec/student_t.yaml signature equals its src declaration; tests/student_t.rs compiles calls for both types in workspace/no_std runs |
| D1.18 | yes | Normalized spec/summary.yaml signature equals its src declaration; tests/summary.rs compiles calls for both types in workspace/no_std runs |
| D1.19 | yes | Normalized spec/type_a.yaml signature equals its src declaration; tests/type_a.rs compiles calls for both types in workspace/no_std runs |
| D1.20 | yes | Normalized spec/type_b.yaml signature equals its src declaration; tests/type_b.rs compiles calls for both types in workspace/no_std runs |
| D1.21 | yes | Normalized spec/welch.yaml signature equals its src declaration; tests/welch.rs compiles calls for both types in workspace/no_std runs |
| D1.22 | yes | Recheck 2: tests/sverif.rs shared_surface_both_types exercises the shared surface and operations for f32 and f64; foreign_float_implementation_is_rejected_by_seal proves that a foreign Float implementation does not compile |
| D1.23 | yes | Recheck 2: tests/sverif.rs shared_surface_both_types exercises the shared surface and operations for f32 and f64; foreign_float_implementation_is_rejected_by_seal proves that a foreign Float implementation does not compile |
| D1.24 | yes | Recheck 2: tests/sverif.rs shared_surface_both_types exercises the shared surface and operations for f32 and f64; foreign_float_implementation_is_rejected_by_seal proves that a foreign Float implementation does not compile |
| D1.25 | yes | check_specs: 21 specs, 43 functions, 43 implemented; original twelve modules are present |
| D1.26 | yes | check_specs reports 43 implemented; source stub scan has no todo!/unimplemented!/panic! matches |
| D1.27 | SKIPPED | Upstream text/API inventories unavailable in checkout; no network retrieval permitted; scipy import fails; no completeness claim (F1) |
| D1.28 | yes | PLAN later-scope list reconciled with mc_correlated, multivariate, mc_multivariate, gum_validation, type_b, coverage_shapes and coverage_region specs; absent later APIs deferred |
| D2.1 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all three combination functions, including overflow-prone f32 term squares; complete field sets checked |
| D2.2 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of model values and every sensitivity coefficient; complete field sets checked |
| D2.3 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all ten mixed derivative fields; complete field sets checked |
| D2.4 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of second-order propagation across the analytic models; complete field sets checked |
| D2.5 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of effective degrees of freedom, mixed/all infinite nu, and Type B degrees of freedom; complete field sets checked |
| D2.6 | yes | fresh_points_f64/f32 pass for the named normal/t/coverage functions; retained rows regenerated by the 60-digit oracle |
| D2.7 | yes | fresh_points_f64/f32 pass for the named normal/t/coverage functions; retained rows regenerated by the 60-digit oracle |
| D2.8 | yes | fresh_points_f64/f32 pass for the named normal/t/coverage functions; retained rows regenerated by the 60-digit oracle |
| D2.9 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all five budget scalars and every sensitivity output; complete field sets checked |
| D2.10 | yes | tests/sverif.rs fresh_stochastic_f32/f64: exact word mappings, direct transforms and independent Student-t CDF rank bounds |
| D2.11 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all six scalar-summary fields and the sorted output buffer; complete field sets checked |
| D2.12 | yes | tests/sverif.rs fresh_stochastic_f32/f64: all fixed/adaptive summary fields, exact adaptive stop/count/tolerance and untouched tail |
| D2.13 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of returned norms and every contribution/share entry, and relative power-model uncertainty; complete field sets checked |
| D2.14 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all four Type A fields, covariance of means and correlation; complete field sets checked |
| D2.15 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all five Type B bound functions; complete field sets checked |
| D2.16 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of both trapezoidal functions and the arcsine factor; complete field sets checked |
| D2.17 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of chi-square region factor and probability; complete field sets checked |
| D2.18 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of every entry of output covariance and correlation matrices; complete field sets checked |
| D2.19 | yes | tests/sverif.rs fresh_stochastic_f32/f64: seeded correlated MC with positive/negative covariance and singular/constant cases |
| D2.20 | yes | tests/sverif.rs fresh_multivariate_f32/f64: every empirical mean/covariance field and inverse-quadratic first/central/last region ranks |
| D2.21 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of both endpoint differences, delta and inclusive pass boolean; complete field sets checked |
| D3.1 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.2 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.3 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.4 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.5 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.6 | no | F1: combine no_overflow_and_f32_agrees and Welch scaled_form_avoids_fourth_power_overflow pass; full underflow case mapping remains incomplete |
| D3.7 | yes | tests/normal.rs identities and properties_f64/f32, tests/sverif.rs edges_f64/f32: named z/p errors and exact infinite limits |
| D3.8 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.9 | yes | tests/coverage.rs validation_both_types, replay and properties; SVERIF edges: infinite nu/k, named invalid p/nu/k/u_c, nonnegative finite uncertainty |
| D3.10 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.11 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.12 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.13 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.14 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.15 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.16 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.17 | no | F1: adaptive_batch_size_and_capacity_boundaries passes; PLAN batch-multiple versus spec shorthand reconciliation still lacks explicit case mapping |
| D3.18 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.19 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.20 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.21 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.22 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.23 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.24 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.25 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D3.26 | no | F1: existing module and mutant tests pass, but the complete boundary/error matrix of this statement has no retained case-by-case proof |
| D4.1 | yes | tests/combine.rs order_and_scale, three_forms_agree, full_correlation (f64; separate f32 replay) |
| D4.2 | yes | tests/dual.rs algebra_and_coefficients: bitwise values, exact linear coefficients and seeded sum/product rules, both types |
| D4.3 | yes | tests/jet.rs algebra_and_model_properties and mixed_partials_are_symmetric: polynomial zeros and i=j reduction |
| D4.4 | yes | Recheck 2: tests/second_order.rs route_p_both_types checks linear/product reduction; tests/sverif.rs nonnegative_third_derivative_increases_variance checks the third-derivative term (9/2, not 27/8) |
| D4.5 | yes | tests/welch.rs properties_f64/f32: scale, one term, infinite nu and bounds |
| D4.6 | yes | tests/normal.rs properties_f64/f32 and monotonic_both_types: centers, reflection and round trips |
| D4.7 | yes | tests/student_t.rs properties_f64/f32: reflection, Cauchy, nu=2, round trips and normal limit |
| D4.8 | yes | R3-2: tests/sverif.rs identities_both_types, coverage_identities (f64, f32): assertions `D4.8 nu monotonicity`, `D4.8 inverse`, U scaling (`same(u, k * t(0.75))` and `U(1.5) = 2 U(0.75)`), `D4.8 normal limit` (factor bitwise equal to the normal quantile, probability within 16 eps of 2 Phi(k) - 1); missing_identities keeps strict p monotonicity |
| D4.9 | yes | R3-2: tests/sverif.rs identities_both_types, budget_identities (f64, f32): `same(U, k u_c)`; linear-model c equals (2, -1) bitwise; u_c against an independent sqrt(0.5); infinite nu gives nu_eff = inf and the nu = inf coverage factor |
| D4.10 | yes | R3-2: tests/sverif.rs identities_both_types, sampling_identities (f64, f32), 10000 samples per law: seed reproduction (`same`, bitwise), `D4.10 support` for the bounded laws, `D4.10 mean` (7 standard errors) for all five laws, `D4.10 variance` for the normal and bounded laws; the t variance bound is inapplicable (nu = 5, no finite fourth moment) |
| D4.11 | yes | R3-2: tests/sverif.rs identities_both_types, summary_identities (f64, f32), permuted, repeated and skew sets: `D4.11 sort`, `D4.11 mean`, `D4.11 width` (shortest no wider than symmetric) |
| D4.12 | yes | R3-2: tests/sverif.rs identities_both_types, monte_carlo_identities (f64, f32): determinism (every summary field bitwise for one seed), `D4.12 batch multiple` (trials = batches * 10000), constant model `D4.12 zero u`, exact mean and `D4.12 two batches` |
| D4.13 | yes | tests/contributions.rs generated_f64/f32: shares sum, contribution norm and product/quotient sensitivities |
| D4.14 | yes | tests/type_a.rs generated_f64/f32: input bits, constant data, self/negated correlations and range |
| D4.15 | yes | tests/type_b.rs generated: endpoint identities and beta/d monotonicity for both types |
| D4.16 | yes | tests/coverage_shapes.rs generated_rows_and_route_p_both_types: monotonicity, support, rectangular limit and inverse |
| D4.17 | yes | tests/coverage_region.rs m1_equals_normal_factor, m2_closed_form, factor_and_probability_are_inverse, factor_rises_with_m_and_p (f64) |
| D4.18 | yes | Recheck 2: tests/multivariate.rs proves symmetry, scalar reduction and unit diagonal; tests/sverif.rs identities_both_types proves covariance scaling by s_i s_j and positive-scale correlation invariance |
| D4.19 | yes | tests/mc_correlated.rs diagonal/seed property checks: equal-seed diagonal reduction; fixture replay covers singular handling |
| D4.20 | yes | tests/mc_multivariate.rs generated_f64/f32: scalar reduction, empirical monotonicity and q containment |
| D4.21 | yes | Recheck 2: tests/gum_validation.rs proves flags and exact endpoints; tests/sverif.rs identities_both_types asserts the same result under common translation and under reflection with endpoint swap |
| D5.1 | yes | Header-derived capi/tests/replay.rs inventory resolves 43 paired numerical exports; version/error utilities have dedicated contracts |
| D5.2 | yes | capi mutants_1_eval error_details_name_kind_argument_and_reason and positioned_kinds_and_names_are_exact; panic_keeps_output; kind 6 is reserved and decoded only |
| D5.3 | yes | wasm/tests/replay.mjs enumerates the numbered 43-name ABI; budget fixture models are unsupported Builtin models, with native budget API tests retained |
| D5.4 | yes | wasm core_errors_give_the_c_code_and_detail and remaining_errors_and_bad_counts; JS GumError status/input replay |
| D5.5 | yes | Go pure module/replay tests compile and replay all 43 numerical APIs in both precisions |
| D5.6 | yes | go/scalar_test.go, dual_test.go, jet_test.go and sampling_test.go exercise scalar, model/RNG and distribution constructors |
| D5.7 | yes | go/gum_test.go TestErrors checks Error/Is/As and fields for the three classes; replay classifies actual failures |
| D5.8 | yes | go/cgo/gumcgo_test.go checks its declared 17-function surface in both precisions and callback panic behavior |
| D5.9 | yes | python/tests/test_replay.py test_every_function_covered checks 43 declarations against numbered ABI; part1/part2 exercise both precisions including budget |
| D5.10 | yes | Python error mapping preserves kinds 1 through 6 and details; part1/part2 test actual error and missing-library contracts |
| D5.11 | yes | F2 closed: C oracle replay covers 43/43 numerical functions in both types; wasm/Python explicitly exclude unsupported budget fixture models; Go pure and 17/17 cgo surfaces checked |
| D5.12 | yes | C, wasm, Go pure, Go cgo and Python ctypes distinguished here; absent pyo3/SIMD deferred without a defect grade |
| D6.1 | no | F1: check_fn_docs passes for 43 functions and 46 doctests pass; this checks headings/examples, not every public type, constant and binding item required here |
| D6.2 | no | F1: check_fn_docs passes for 43 functions and 46 doctests pass; this checks headings/examples, not every public type, constant and binding item required here |
| D6.3 | no | F1: check_fn_docs passes for 43 functions and 46 doctests pass; this checks headings/examples, not every public type, constant and binding item required here |
| D6.4 | no | F1: check_fn_docs passes for 43 functions and 46 doctests pass; this checks headings/examples, not every public type, constant and binding item required here |
| D6.5 | no | F1: check_fn_docs passes for 43 functions and 46 doctests pass; this checks headings/examples, not every public type, constant and binding item required here |
| D7.1 | no | F1: MANIFEST integrity passes; fresh oracle imports independent formulas and never calls Rust; complete O/S/X audit including additional data generators remains unproven |
| D7.2 | yes | Recheck 2 (F3 closed): nonfinite_reference_is_rejected passes for NaN/inf oracle, actual, negative and nonfinite scale in both types; infinite_degrees_of_freedom_is_exact passes; no tolerance changed |
| D7.3 | no | F1: fresh replay covers all 43 exports (fresh_replay_covers_every_numerical_export passes); D7.3 section: f32 coverage-region P not mapped and several functions have no independent X |
| D7.4 | yes | R3-2: no test is ignored without a reason; tests/sverif.rs type_b_negative_input_declared_errors, type_b_declared_errors (f64, f32): each Type B negative or out-of-range input matches `Error::InvalidInput` with its declared field (`relative_uncertainty`, `half_width`, `beta`, `d`) through `invalid`, not only is_err |
| D7.5 | no | F1: existing mutants_1 through mutants_4 suites pass; complete mutation-to-criterion map for every named failure mode remains absent |
| D7.6 | yes | SVERIF tests execute in 0.12 s (no_std 0.07 s); new regressions use one header or one retained row; diff contains no Petri or production change |
| D7.7 | no | F4: prescribed gate exits 1 at Octave test_pkg.m (2/3 passed): local TMPDIR puts the package output inside the checkout, which build_pkg rejects; GATE GREEN not reached |

Grade line of revision 2 (superseded by the last line of this file): `B 2026-12-06 392a32dd900a24a0b667eb611149f16cf854ae99`

## D3 conjunct map (revision 3, GUM-SVERIF-FIX-R3-1)

Each D3 statement of docs/sverif/dod.md is split into its conjuncts. Each conjunct names the test that
proves it. `S:` is a test in tests/sverif.rs; `file:` is a module test in tests/<file>.rs. Each S: test
runs for f32 and f64 unless it says f64. `missing_conjuncts_both_types` is new in revision 3 and holds only
the assertions that no earlier test held. This map does not change a verdict in the Statements table; a
reviewer decides whether the mapped evidence is complete. A conjunct marked "gap" has no exact test yet.

| D3 | Conjunct | Test that proves it |
| --- | --- | --- |
| D3.1 | signed zero accepted where valid | S: boundaries_both_types (combine c = -0, +0 gives abs) |
| D3.1 | negative values per domain | S: boundaries_both_types (c = -1 accepted, u = -1 named u); S: edges_f32/f64 (k, u_c, relative_uncertainty negative named) |
| D3.1 | NaN in each argument, slice element and distribution field | S: boundaries_both_types (c[i], u[i] NaN at each index); S: distribution_parameter_order_both_types (each field); S: edges_f32/f64 (z, t, nu, p, k) |
| D3.1 | both infinities | S: boundaries_both_types (c[i], u[i] = +inf, -inf); S: edges_f32/f64 (normal_cdf, student_t_cdf limits, coverage infinite k and nu) |
| D3.1 | smallest subnormal | S: target_rounding_changes_contract_boundary (from_bits(1) in f32 and f64) |
| D3.1 | minimum normal | S: boundaries_both_types (c = MIN_POSITIVE; welch and combine with u = MIN_POSITIVE) |
| D3.1 | largest finite | S: boundaries_both_types (c = MAX; two MAX terms give NoValue) |
| D3.1 | every signature has a full per-argument matrix | gap: no generated per-signature matrix; the cases above cover combine, welch, normal, student-t, coverage and sample only |
| D3.2 | zero-length slices | S: boundaries_both_types (combine empty c); S: derivative_and_mc_boundaries (empty x); S: mc_digit_and_model_boundaries (empty x); S: missing_conjuncts_both_types (type_a empty) |
| D3.2 | output capacity endpoint and one outside | S: derivative_and_mc_boundaries (work of length 0 named work); mutants_1_monte_carlo: adaptive_batch_size_and_capacity_boundaries, correlated_zero_variance_and_work_boundary |
| D3.2 | index endpoint and one outside | S: derivative_and_mc_boundaries (i = 1, j = 1 for n = 1 named i, j) |
| D3.2 | integer parameter endpoints | S: mc_digit_and_model_boundaries (digits 0, 1, 15, 16); S: missing_conjuncts_both_types (region m 0, 1, 100, 101; validation digits 0, 1, 6, 7) |
| D3.2 | interval endpoints | S: missing_conjuncts_both_types (Type B beta 0, 1 and one EPSILON outside; d 0, a and one EPSILON outside; trapezoidal beta) |
| D3.2 | huge-length limits | gap: no executable witness for the u32 length guards |
| D3.3 | first invalid argument in argument order | S: missing_conjuncts_both_types (combine c and u NaN gives c; welch c/u/nu gives c then u; trapezoidal p before beta; gum_validation gives y); dual: errors_and_validation_order; multivariate: boundaries_and_validation_order; welch: input_checks_precede_arithmetic; mutants_4_combine_coverage: budget_reports_probability_before_correlation_degrees_error |
| D3.3 | distribution errors name the field | S: distribution_parameter_order_both_types (mean, standard_deviation, lower, upper, mode, scale, degrees_of_freedom, two invalid fields at once) |
| D3.3 | zero-width Type B with invalid beta or d | S: missing_conjuncts_both_types (type_b_trapezoidal(0, 2) named beta; type_b_curvilinear_trapezoidal(0, 1) named d) |
| D3.4 | nonfinite or empty c | S: boundaries_both_types (NaN, +inf, -inf at each index; empty c named c) |
| D3.4 | negative/nonfinite u | S: boundaries_both_types (u = -1, NaN, +inf, -inf named u) |
| D3.4 | mismatched lengths | S: boundaries_both_types (c length 1, u length 0 named u) |
| D3.4 | malformed matrix | S: boundaries_both_types (empty r, r of length 3 named r) |
| D3.4 | nonunit correlation diagonal | S: boundaries_both_types (diagonal 2 named r); mutants_4_combine_coverage: correlation_checks_every_diagonal_and_uses_its_own_scale |
| D3.4 | out-of-range entries | S: boundaries_both_types (entry 2, NaN named r) |
| D3.4 | bit-asymmetric matrix | S: boundaries_both_types (0.5 against 0 named r) |
| D3.4 | signed-zero symmetry difference | gap: no case with +0 against -0 off the diagonal |
| D3.5 | rounding-negative form within the G6 bound gives zero | S: boundaries_both_types (covariance with 1 + EPSILON gives exactly 0) |
| D3.5 | materially negative variance gives NoValue | S: boundaries_both_types (covariance off-diagonal 2 gives NoValue) |
| D3.5 | true result overflow gives NoValue | S: boundaries_both_types (two MAX terms give NoValue) |
| D3.6 | scaled combination avoids spurious underflow | S: boundaries_both_types (u = MIN_POSITIVE gives MIN_POSITIVE); S: target_rounding_changes_contract_boundary (subnormal) |
| D3.6 | scaled combination avoids spurious overflow | combine: no_overflow_and_f32_agrees |
| D3.6 | Welch avoids fourth-power overflow/underflow | welch: scaled_form_avoids_fourth_power_overflow; S: boundaries_both_types (welch with u = MIN_POSITIVE gives nu) |
| D3.7 | (yes in table) NaN z rejected, infinite z exact, quantile open interval | S: edges_f32/f64; normal: properties_f64/f32 |
| D3.8 | nonpositive, infinite, NaN nu rejected | S: edges_f32/f64 (0, -1, NaN, inf named nu for cdf and quantile) |
| D3.8 | infinite t gives distribution limits | S: boundaries_both_types (student_t_cdf(+-inf, 1) gives 1 and 0 bit for bit) |
| D3.8 | NaN t rejected | S: edges_f32/f64; S: boundaries_both_types (t before nu) |
| D3.8 | invalid p rejected | S: edges_f32/f64 (0, 1, NaN named p) |
| D3.8 | quantile that cannot fit gives NoValue | mutants_3_student_t_summary: quantile_overflow_reports_no_value |
| D3.9 | (yes in table) | S: edges_f32/f64 (edges_coverage); coverage: validation_both_types |
| D3.10 | nonpositive/NaN nu rejected | S: boundaries_both_types (0, -0, -1, NaN, -inf named nu) |
| D3.10 | invalid c/u rejected | S: missing_conjuncts_both_types (NaN c named c; NaN u named u) |
| D3.10 | all zero weighted terms give NoValue | S: boundaries_both_types (c = 0 gives NoValue) |
| D3.10 | all infinite nonzero-term nu give infinity | S: boundaries_both_types (nu = inf gives inf) |
| D3.10 | Type B relative uncertainty zero gives infinity | S: edges_f32/f64 |
| D3.10 | Type B overflow gives NoValue | S: boundaries_both_types (relative uncertainty MIN_POSITIVE gives NoValue) |
| D3.11 | empty/nonfinite x rejected | S: derivative_and_mc_boundaries (empty, NaN, +-inf named x; f64) |
| D3.11 | wrong work/output lengths rejected | S: derivative_and_mc_boundaries (work named work; f64); dual: errors_and_validation_order |
| D3.11 | invalid i/j rejected | S: derivative_and_mc_boundaries (i, j; f64) |
| D3.11 | nonfinite model value or derivative gives NoValue | S: derivative_and_mc_boundaries (x = MAX gives NoValue; f64) |
| D3.11 | second-order negative total gives NoValue | S: derivative_and_mc_boundaries (exact reason text; f64) |
| D3.12 | budget with r and finite nu gives InvalidInput nu | mutants_4_combine_coverage: budget_reports_probability_before_correlation_degrees_error |
| D3.12 | inherits component checks | budget: properties_f64/f32 |
| D3.13 | every active distribution parameter validated | S: distribution_parameter_order_both_types |
| D3.13 | zero normal deviation and t scale accepted | S: distribution_parameter_order_both_types (degenerate_distributions, nu 0.5, 1, 2) |
| D3.13 | triangular mode endpoints accepted | S: distribution_parameter_order_both_types; mutants_4_combine_coverage: triangular_upper_mode_is_valid_and_consumes_one_word |
| D3.13 | equal rectangular/arcsine bounds rejected | S: distribution_parameter_order_both_types (named upper); sampling: invalid_bounds |
| D3.13 | NoConvergence after 1000 gamma rounds | sampling: gamma_rejection_limit |
| D3.14 | strictly inside (0, 1) at 0 and u64::MAX | S: boundaries_both_types; sampling: uniform_endpoints_exact |
| D3.14 | changes only at retained-bit boundaries | S: boundaries_both_types (step - 1, step, step + 1 for each mantissa size) |
| D3.15 | nonfinite values rejected | summary: route_p_f64/f32 |
| D3.15 | insufficient values rejected | S: missing_conjuncts_both_types (one value named values); mutants_3_student_t_summary: empirical_rank_zero_is_rejected |
| D3.15 | invalid p rejected | S: missing_conjuncts_both_types (0, 1, NaN named p) |
| D3.15 | ties choose the smallest s | S: summary_adjacent_ranks_and_ties (shortest_low = 0; f64) |
| D3.15 | rank rounding and parity at adjacent probabilities | S: summary_adjacent_ranks_and_ties (p = 0.3125, 0.4375 and their neighbors; f64) |
| D3.16 | empty inputs / wrong x length rejected | S: mc_digit_and_model_boundaries (x of length 0 named x; f64) |
| D3.16 | invalid p rejected | mutants_1_monte_carlo: invalid_probabilities_fail_before_evaluating_model |
| D3.16 | significant_digits outside 1..15 rejected | S: mc_digit_and_model_boundaries (0, 16 named significant_digits; 1, 15 accepted; f64) |
| D3.16 | nonfinite model output gives NoValue | S: mc_digit_and_model_boundaries (mean MAX gives NoValue; f64) |
| D3.16 | exhausted adaptive buffer gives NoConvergence | S: missing_conjuncts_both_types (20000-value buffer, 15 digits); mutants_1_monte_carlo: adaptive_batch_size_and_capacity_boundaries |
| D3.17 | batch size at the coverage transition | S: adaptive_adjacent_probability_batches (p = 0.99, 0.995 and one representable value on each side; f64) |
| D3.17 | PLAN integer-multiple rule against the spec shorthand recorded | S: adaptive_adjacent_probability_batches: each case states "both" (PLAN c*10000 equals ceil(max(10000, 100/(1-p)))) or "PLAN" (only the PLAN rule gives the batch). Below and at 0.99 and 0.995: both; one step above each: PLAN (20000 and 30000 against shorthand 10001 and 20001) |
| D3.17 | delta at decimal-exponent transitions | mutants_3_student_t_summary: decimal_exponents_with_multiple_digits; mutants_1_monte_carlo: adaptive_accepts_exactly_reached_tolerance |
| D3.18 | too few observations rejected | S: missing_conjuncts_both_types (length 0, 1 named values; 2 accepted) |
| D3.18 | nonfinite observations rejected | S: missing_conjuncts_both_types (NaN named values); type_a: generated_f64/f32 |
| D3.18 | unequal pairs rejected | S: missing_conjuncts_both_types (lengths 2 and 1 named y) |
| D3.18 | constant data give zero s/u and NoValue correlation | S: missing_conjuncts_both_types (covariance of means 0; correlation NoValue); mutants_3_student_t_summary: exactly_one_constant_observation_series |
| D3.18 | Type B width, beta and d endpoints before zero-width return | S: missing_conjuncts_both_types (beta 0, 1, -EPSILON, 1 + EPSILON, NaN; d 0, a, outside; zero width with invalid beta/d) |
| D3.19 | invalid or unequal inputs rejected | S: missing_conjuncts_both_types (unequal c/u lengths named u; short out named out); contributions: generated_f64/f32 |
| D3.19 | relative power model rejects zero x | S: missing_conjuncts_both_types (named x) |
| D3.19 | zero combined uncertainty gives NoValue shares | S: missing_conjuncts_both_types |
| D3.19 | nonfinite terms/results give NoValue | contributions: generated_f64/f32 |
| D3.20 | beta in [0, 1] | S: missing_conjuncts_both_types (0, 1 accepted; -EPSILON, 1 + EPSILON named beta) |
| D3.20 | p in (0, 1) | S: missing_conjuncts_both_types (0, 1, NaN named p) |
| D3.20 | k nonnegative; infinite k gives one | S: missing_conjuncts_both_types (-1 named k; inf gives 1) |
| D3.20 | continuous central probabilities on both sides of x = beta | coverage_shapes: generated_rows_and_route_p_both_types |
| D3.21 | m restricted to 1..100 | S: missing_conjuncts_both_types (0, 101 named m; 1, 100 accepted); coverage_region: boundaries |
| D3.21 | invalid p/k named | S: missing_conjuncts_both_types (p 0, 1, NaN; k -1) |
| D3.21 | infinite k gives one | S: missing_conjuncts_both_types (m = 1 and 100) |
| D3.21 | dimension/probability endpoints obey chi-square limits | coverage_region: boundaries, m1_equals_normal_factor, m2_closed_form |
| D3.22 | shape/finite constraints, pivots, rank zero | multivariate: boundaries_and_validation_order, generated_bounds_and_errors; mutants_3_student_t_summary: empirical_rank_zero_is_rejected |
| D3.22 | u32 length guard without huge buffers | gap: no executable witness |
| D3.23 | semidefinite pivot within threshold accepted as zero column | mutants_1_monte_carlo: correlated_zero_variance_and_work_boundary |
| D3.23 | below negative threshold gives NoValue; malformed covariance named v | mc_correlated: rows_f64/f32 |
| D3.24 | finite ordered endpoints | S: missing_conjuncts_both_types (low = inf named low; high < low named high) |
| D3.24 | nonnegative U | S: missing_conjuncts_both_types (-0.5 named u_expanded) |
| D3.24 | positive u_mc | S: missing_conjuncts_both_types (0 named u_mc) |
| D3.24 | significant_digits 1..6 | S: missing_conjuncts_both_types (0, 7 named; 1, 6 accepted) |
| D3.24 | overflowed endpoint differences give NoValue; equality with delta passes | gum_validation: replay_and_properties |
| D3.25 | separately target-rounded inputs give the type-specific result | S: target_rounding_changes_contract_boundary (normal_quantile p, Type B width, subnormal combine) |
| D3.26 | InvalidInput reachable with payload and Display | S: missing_conjuncts_both_types (normal_quantile(0) displays "invalid input p: ") |
| D3.26 | NoValue reachable with Display | S: missing_conjuncts_both_types (two MAX terms display "no value: ") |
| D3.26 | NoConvergence reachable with Display | S: missing_conjuncts_both_types (exhausted adaptive buffer displays "no convergence: ") |
| D3.26 | core::error::Error caller compiles | S: missing_conjuncts_both_types (as_error takes &dyn core::error::Error) |

## D6 item audit (documentation-only recheck)

This audit records defects for a later authorized documentation row. None of the five D6
statements is promoted to yes. A source cell identifies the exact declaration's rustdoc,
not a claim that a heading proves its content. U=units, D=domain/infinities,
M=mutation, E=errors/validation order, C=citation, F=precision policy, A=example.
Codes apply separately to each named item, including each member named in a grouped row.
N/A means the requirement has no operation to constrain, not missing evidence.

Concrete open documentation findings (all part of F1):

- C1: public rustdoc lacks the source/locator/read triple. Spec citations are evidence
  of honest `read: none`, locator `missing`, not a replacement for missing API citation metadata.
- F1-D45: saying f32/f64 are supported does not state whether operations run in T or
  use f64 coefficients and round once. The item lacks that calculation-policy statement.
  No published coefficient source was read; no D45 conformance is inferred from a type parameter.
- U1: declaration docs lack an explicit unit or dimensionless/unit-neutral statement.
  Crate-level G3 prose does not settle the item-local requirement of D6.1.
- E1: docs describe errors but do not explicitly establish all validation precedence.
  G4 in private error-module docs is not visible as an item-local public contract.
- D1: trait/record docs do not specify all nonfinite/domain constraints of operations or fields;
  users can construct these public records directly. No new constructor restriction is asserted.
- A1: no compiling example attached to this item. An example of a consuming function is
  useful indirect evidence, but does not meet D6.5's per-item example condition.
- B1: binding declaration lacks item-local source/locator/read metadata (C), calculation
  precision policy (F), and a dedicated compiling example (A). These omissions alone keep
  D6 open even where a guide supplies units, domains, mutation and errors. U/D/M/E binding
  evidence is identified below; missing per-item statements are recorded as B2.
- B2: guide-level contracts are not repeated or linked for each declared member's units,
  valid domain/infinities, mutation-on-error, and validation precedence. This is a concrete
  documentation coverage gap, not a claim that each implementation mishandles those cases.

The active test `documentation_inventory_has_item_findings` compares source declarations
against this ledger; it detects an omitted item, not semantic correctness of prose.
Existing doctests execute function examples; they do not prove citation or precision claims.

| Public item | Source and requirement disposition |
|---|---|
| `src/budget.rs::Budget` | rustdoc `src/budget.rs:49`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/budget.rs::uncertainty_budget` | rustdoc `src/budget.rs:111`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/budget.rs::uncertainty_contributions` | rustdoc `src/budget.rs:174`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/budget.rs::contribution_shares` | rustdoc `src/budget.rs:196`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/budget.rs::relative_uncertainty_power_model` | rustdoc `src/budget.rs:242`; U:open U1; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::combined_standard_uncertainty` | rustdoc `src/combine.rs:126`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::combined_standard_uncertainty_correlated` | rustdoc `src/combine.rs:181`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::combined_standard_uncertainty_covariance` | rustdoc `src/combine.rs:253`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::output_covariance` | rustdoc `src/combine.rs:314`; U:open U1; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::output_correlation` | rustdoc `src/combine.rs:381`; U:open U1; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_factor_trapezoidal` | rustdoc `src/coverage.rs:73`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_probability_trapezoidal` | rustdoc `src/coverage.rs:114`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_factor_arcsine` | rustdoc `src/coverage.rs:152`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::Decision` | rustdoc `src/conformity.rs:48`; U:rustdoc; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1 (type of a function in the same module; see its rustdoc # Citation); F:N/A record; A:open A1 |
| `src/conformity.rs::DecisionRule` | rustdoc `src/conformity.rs:57`; U:rustdoc; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1 (type of a function in the same module; see its rustdoc # Citation); F:N/A record; A:open A1 |
| `src/conformity.rs::DecisionResult` | rustdoc `src/conformity.rs:68`; U:rustdoc; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1 (type of a function in the same module; see its rustdoc # Citation); F:N/A record; A:open A1 |
| `src/conformity.rs::conformity_probability` | rustdoc `src/conformity.rs:170`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::nonconformance_probability` | rustdoc `src/conformity.rs:211`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::acceptance_limits` | rustdoc `src/conformity.rs:283`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::guard_band_simple` | rustdoc `src/conformity.rs:339`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::acceptance_limits_guarded` | rustdoc `src/conformity.rs:381`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::decision` | rustdoc `src/conformity.rs:424`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::measurement_capability_index` | rustdoc `src/conformity.rs:483`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::test_uncertainty_ratio` | rustdoc `src/conformity.rs:521`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::consumer_risk` | rustdoc `src/conformity.rs:665`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/conformity.rs::producer_risk` | rustdoc `src/conformity.rs:708`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_factor` | rustdoc `src/coverage.rs:202`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::expanded_uncertainty` | rustdoc `src/coverage.rs:247`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_probability` | rustdoc `src/coverage.rs:286`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_region_probability` | rustdoc `src/coverage.rs:361`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_region_factor` | rustdoc `src/coverage.rs:405`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/dual.rs::Dual` | rustdoc `src/dual.rs:45`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/dual.rs::sensitivity_coefficients` | rustdoc `src/dual.rs:209`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/error.rs::Error` | rustdoc `src/error.rs:14`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/number.rs::ExactNumber` | rustdoc `src/number.rs:23`; U:rustdoc; D:rustdoc describes accepted inputs; M:trait signature; E:None for invalid ratio or inexact integer conversion; C:rustdoc # Citation (source, locator missing, read none); F:ratio rounded once by `to_f64`; A:rustdoc compiling example |
| `src/number.rs::Fraction` | re-export of `num_core::Fraction` in `src/number.rs:7`; U:exact rational input; D:shared number crate contract; M:re-export; E:constructor may reject zero denominator; C:rustdoc # Citation (source, locator missing, read none); F:exact rational representation; A:covered by `ExactNumber` example |
| `src/batch.rs::batch_kernel` | rustdoc `src/batch.rs`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/batch.rs::force_scalar_kernel` | rustdoc `src/batch.rs`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/batch.rs::type_b_rectangular_batch` | rustdoc `src/batch.rs`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/batch.rs::type_b_triangular_batch` | rustdoc `src/batch.rs`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/batch.rs::type_b_arcsine_batch` | rustdoc `src/batch.rs`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/batch.rs::type_b_degrees_of_freedom_batch` | rustdoc `src/batch.rs`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/batch.rs::BatchError` | rustdoc `src/batch.rs`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/float.rs::Float` | rustdoc `src/float.rs:21`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/jet.rs::Jet` | rustdoc `src/jet.rs:29`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/jet.rs::Derivatives` | rustdoc `src/jet.rs:183`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/jet.rs::mixed_derivatives` | rustdoc `src/jet.rs:237`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/lib.rs::VERSION` | rustdoc `src/lib.rs:83`; U:N/A version text; D:Cargo package version; M:N/A constant; E:N/A constant; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/monte_carlo.rs::McResult` | rustdoc `src/monte_carlo.rs:67`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/monte_carlo.rs::monte_carlo_fixed` | rustdoc `src/monte_carlo.rs:139`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/monte_carlo.rs::monte_carlo_fixed_correlated` | rustdoc `src/monte_carlo.rs:226`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/monte_carlo.rs::monte_carlo_adaptive` | rustdoc `src/monte_carlo.rs:361`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/normal.rs::normal_cdf` | rustdoc `src/normal.rs:67`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/normal.rs::normal_quantile` | rustdoc `src/normal.rs:106`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/sampling.rs::RandomSource` | rustdoc `src/sampling.rs:76`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/sampling.rs::Distribution` | rustdoc `src/sampling.rs:84`; U:rustdoc; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/sampling.rs::uniform_open` | rustdoc `src/sampling.rs:148`; U:open U1; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:N/A infallible; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/sampling.rs::sample` | rustdoc `src/sampling.rs:237`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/scalar.rs::Scalar` | rustdoc `src/scalar.rs:40`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/scalar.rs::Model` | rustdoc `src/scalar.rs:116`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/second_order.rs::second_order_standard_uncertainty` | rustdoc `src/second_order.rs:81`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/student_t.rs::student_t_cdf` | rustdoc `src/student_t.rs:213`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/student_t.rs::student_t_quantile` | rustdoc `src/student_t.rs:255`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::TypeA` | rustdoc `src/summary.rs:29`; U:rustdoc; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/summary.rs::type_a_evaluation` | rustdoc `src/summary.rs:53`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::type_a_covariance_of_means` | rustdoc `src/summary.rs:71`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::type_a_correlation` | rustdoc `src/summary.rs:91`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::McSummary` | rustdoc `src/summary.rs:142`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/summary.rs::mc_summary` | rustdoc `src/summary.rs:195`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::GumValidation` | rustdoc `src/summary.rs:229`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:open A1 |
| `src/summary.rs::gum_validation` | rustdoc `src/summary.rs:259`; U:open U1; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::mc_multivariate_summary` | rustdoc `src/summary.rs:450`; U:open U1; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::mc_coverage_region_factor` | rustdoc `src/summary.rs:487`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::EN_LIMIT` | rustdoc `src/comparison.rs:31`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::SCORE_WARNING_LIMIT` | rustdoc `src/comparison.rs:33`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::SCORE_ACTION_LIMIT` | rustdoc `src/comparison.rs:35`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::ScoreKind` | rustdoc `src/comparison.rs:46`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::ScoreClass` | rustdoc `src/comparison.rs:61`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::en_number` | rustdoc `src/comparison.rs:189`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::zeta_score` | rustdoc `src/comparison.rs:223`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::z_score` | rustdoc `src/comparison.rs:256`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::z_prime_score` | rustdoc `src/comparison.rs:286`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::score_class` | rustdoc `src/comparison.rs:316`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::degree_of_equivalence` | rustdoc `src/comparison.rs:361`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::pairwise_degree_of_equivalence` | rustdoc `src/comparison.rs:410`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::degree_of_equivalence_to_weighted_mean` | rustdoc `src/comparison.rs:446`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::consistency_chi_square` | rustdoc `src/comparison.rs:521`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::consensus_dersimonian_laird` | rustdoc `src/comparison.rs:575`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/comparison.rs::consensus_mandel_paule` | rustdoc `src/comparison.rs:629`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::effective_degrees_of_freedom` | rustdoc `src/welch.rs:84`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_degrees_of_freedom` | rustdoc `src/welch.rs:154`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_rectangular` | rustdoc `src/welch.rs:175`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_triangular` | rustdoc `src/welch.rs:193`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_arcsine` | rustdoc `src/welch.rs:211`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_trapezoidal` | rustdoc `src/welch.rs:231`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_curvilinear_trapezoidal` | rustdoc `src/welch.rs:256`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:rustdoc # Citation (source, locator missing, read none); F:rustdoc # Precision; A:rustdoc fenced example; cargo doctests |

Module aliases in `src/lib.rs` resolve to the same declaration above; re-exports do not
create a second implementation. Private `float::private::Sealed` is excluded. The twelve
public modules have module rustdoc (U:crate G3; D/M/E:their function rows; C:C1; F:F1-D45;
A:module examples where present). Trait arithmetic implementations use the trait contracts;
no claim of independent examples for each Add/Sub/Mul/Div/Neg/Display implementation is made.

Public members are explicitly included below; the source is the enclosing type's declaration.
For each member U:open U1 unless its field doc says dimensionless or inherits the type's
stated measurement unit; D:open D1; M:public field or trait receiver; E:N/A field/constant,
open D1 for methods; C:open C1; F:open F1-D45; A:open A1. This conservative finding applies
also when a consuming function has stronger documentation.

| Enclosing item | Every declared member (including variant payloads) |
|---|---|
| `src/budget.rs::Budget` members | `y`, `combined_standard_uncertainty`, `effective_degrees_of_freedom`, `coverage_factor`, `expanded_uncertainty` |
| `src/dual.rs::Dual` members | `value`, `derivative` |
| `src/error.rs::Error` members | `InvalidInput`, `name`, `reason`, `NoValue`, `NoConvergence` |
| `src/batch.rs::BatchError` members | `LengthMismatch`, `input`, `output`, `Lane`, `index`, `error` |
| `src/float.rs::Float` members | `ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`, `from_f64`, `to_f64`, `from_u32`, `abs`, `min`, `max`, `floor`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `powi`, `powf`, `erf`, `erfc`, `ln_gamma`, `is_nan`, `is_finite` |
| `src/jet.rs::Jet` members | `coefficients` |
| `src/jet.rs::Derivatives` members | `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`, `d_iii`, `d_iij`, `d_ijj`, `d_jjj` |
| `src/monte_carlo.rs::McResult` members | `summary`, `trials`, `batches`, `numerical_tolerance` |
| `src/sampling.rs::RandomSource` members | `next_u64` |
| `src/sampling.rs::Distribution` members | `Normal`, `mean`, `standard_deviation`, `Rectangular`, `lower`, `upper`, `Triangular`, `mode`, `Arcsine`, `StudentT`, `scale`, `degrees_of_freedom` |
| `src/conformity.rs::Decision` members | `Accept`, `Reject` |
| `src/conformity.rs::DecisionRule` members | `SimpleAcceptance`, `GuardBand`, `MinProbability` |
| `src/conformity.rs::DecisionResult` members | `decision`, `probability` |
| `src/scalar.rs::Scalar` members | `constant`, `value`, `sqrt`, `exp`, `ln`, `sin`, `cos`, `powi` |
| `src/number.rs::ExactNumber` members | `to_fraction`, `to_f64` |
| `src/scalar.rs::Model` members | `eval` |
| `src/summary.rs::TypeA` members | `mean`, `standard_deviation`, `standard_uncertainty`, `degrees_of_freedom` |
| `src/summary.rs::McSummary` members | `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high` |
| `src/summary.rs::GumValidation` members | `d_low`, `d_high`, `delta`, `passed` |

Binding inventory: each explicitly listed name below has U/D/M/E:guide plus open B2;
C/F/A:open B1. This is an item-by-item open disposition, not a blanket documentation pass.
Nested public fields and callback signatures are part of their enclosing declaration.
Private helpers (leading underscore, Go lowercase, C static, MATLAB local helpers) are
excluded. Exported aliases refer to the original contract. The C header is the canonical
inventory for both Rust C exports and the generated MATLAB MEX dispatch.

| Declaration source | Named binding items with the above dispositions |
|---|---|
| `capi/include/ricemath_gum.h` | `RM_GUM_MAX_INPUTS`, `RM_GUM_OK`, `RM_GUM_INVALID_INPUT`, `RM_GUM_NO_VALUE`, `RM_GUM_NO_CONVERGENCE`, `RM_GUM_NULL_POINTER`, `RM_GUM_PANIC`, `RM_GUM_UNKNOWN_ERROR`, `RM_GUM_DETAIL_EXPECTED`, `RM_GUM_DETAIL_FOUND`, `RM_GUM_DETAIL_INDEX`, `RM_GUM_DETAIL_EXPECTED_VALUE`, `RM_GUM_DETAIL_FOUND_VALUE`, `RM_GUM_DIST_NORMAL`, `RM_GUM_DIST_RECTANGULAR`, `RM_GUM_DIST_TRIANGULAR`, `RM_GUM_DIST_ARCSINE`, `RM_GUM_DIST_STUDENT_T`, `rm_gum_error_detail`, `rm_gum_distribution`, `rm_gum_distribution_f32`, `rm_gum_mc_summary_values`, `rm_gum_mc_summary_values_f32`, `rm_gum_mc_result`, `rm_gum_mc_result_f32`, `rm_gum_random_fn`, `rm_gum_model_fn`, `rm_gum_model_fn_f32`, `rm_gum_taylor_fn`, `rm_gum_taylor_fn_f32`, `rm_gum_error_kind`, `rm_gum_error_kind_name`, `rm_gum_version`, `rm_gum_normal_cdf`, `rm_gum_normal_cdf_f32`, `rm_gum_normal_quantile`, `rm_gum_normal_quantile_f32`, `rm_gum_student_t_cdf`, `rm_gum_student_t_cdf_f32`, `rm_gum_student_t_quantile`, `rm_gum_student_t_quantile_f32`, `rm_gum_coverage_factor`, `rm_gum_coverage_factor_f32`, `rm_gum_expanded_uncertainty`, `rm_gum_expanded_uncertainty_f32`, `rm_gum_coverage_probability`, `rm_gum_coverage_probability_f32`, `rm_gum_type_b_degrees_of_freedom`, `rm_gum_type_b_degrees_of_freedom_f32`, `rm_gum_combined_standard_uncertainty`, `rm_gum_combined_standard_uncertainty_f32`, `rm_gum_combined_standard_uncertainty_correlated`, `rm_gum_combined_standard_uncertainty_correlated_f32`, `rm_gum_combined_standard_uncertainty_covariance`, `rm_gum_combined_standard_uncertainty_covariance_f32`, `rm_gum_effective_degrees_of_freedom`, `rm_gum_effective_degrees_of_freedom_f32`, `rm_gum_uniform_open`, `rm_gum_uniform_open_f32`, `rm_gum_mc_summary`, `rm_gum_mc_summary_f32`, `rm_gum_sample`, `rm_gum_sample_f32`, `rm_gum_monte_carlo_fixed`, `rm_gum_monte_carlo_fixed_f32`, `rm_gum_monte_carlo_adaptive`, `rm_gum_monte_carlo_adaptive_f32`, `rm_gum_sensitivity_coefficients`, `rm_gum_sensitivity_coefficients_f32`, `rm_gum_mixed_derivatives`, `rm_gum_mixed_derivatives_f32`, `rm_gum_coverage_factor_trapezoidal`, `rm_gum_coverage_factor_trapezoidal_f32`, `rm_gum_coverage_probability_trapezoidal`, `rm_gum_coverage_probability_trapezoidal_f32`, `rm_gum_coverage_factor_arcsine`, `rm_gum_coverage_factor_arcsine_f32`, `rm_gum_type_b_rectangular`, `rm_gum_type_b_rectangular_f32`, `rm_gum_type_b_triangular`, `rm_gum_type_b_triangular_f32`, `rm_gum_type_b_arcsine`, `rm_gum_type_b_arcsine_f32`, `rm_gum_type_b_trapezoidal`, `rm_gum_type_b_trapezoidal_f32`, `rm_gum_type_b_curvilinear_trapezoidal`, `rm_gum_type_b_curvilinear_trapezoidal_f32`, `rm_gum_relative_uncertainty_power_model`, `rm_gum_relative_uncertainty_power_model_f32`, `rm_gum_type_a_covariance_of_means`, `rm_gum_type_a_covariance_of_means_f32`, `rm_gum_type_a_correlation`, `rm_gum_type_a_correlation_f32`, `rm_gum_coverage_region_probability`, `rm_gum_coverage_region_probability_f32`, `rm_gum_coverage_region_factor`, `rm_gum_coverage_region_factor_f32`, `rm_gum_uncertainty_contributions`, `rm_gum_uncertainty_contributions_f32`, `rm_gum_contribution_shares`, `rm_gum_contribution_shares_f32`, `rm_gum_output_covariance`, `rm_gum_output_covariance_f32`, `rm_gum_output_correlation`, `rm_gum_output_correlation_f32`, `rm_gum_type_a_evaluation`, `rm_gum_type_a_evaluation_f32`, `rm_gum_gum_validation`, `rm_gum_gum_validation_f32`, `rm_gum_mc_multivariate_summary`, `rm_gum_mc_multivariate_summary_f32`, `rm_gum_mc_coverage_region_factor`, `rm_gum_mc_coverage_region_factor_f32`, `rm_gum_second_order_standard_uncertainty`, `rm_gum_second_order_standard_uncertainty_f32`, `rm_gum_uncertainty_budget`, `rm_gum_uncertainty_budget_f32`, `rm_gum_monte_carlo_fixed_correlated`, `rm_gum_monte_carlo_fixed_correlated_f32`, `rm_gum_acceptance_limits`, `rm_gum_acceptance_limits_f32`, `rm_gum_acceptance_limits_guarded`, `rm_gum_acceptance_limits_guarded_f32`, `rm_gum_conformity_decision`, `rm_gum_conformity_decision_f32`, `rm_gum_conformity_probability`, `rm_gum_conformity_probability_f32`, `rm_gum_consensus_dersimonian_laird`, `rm_gum_consensus_dersimonian_laird_f32`, `rm_gum_consensus_mandel_paule`, `rm_gum_consensus_mandel_paule_f32`, `rm_gum_consistency_chi_square`, `rm_gum_consistency_chi_square_f32`, `rm_gum_consumer_risk`, `rm_gum_consumer_risk_f32`, `rm_gum_degree_of_equivalence`, `rm_gum_degree_of_equivalence_f32`, `rm_gum_degree_of_equivalence_to_weighted_mean`, `rm_gum_degree_of_equivalence_to_weighted_mean_f32`, `rm_gum_en_number`, `rm_gum_en_number_f32`, `rm_gum_guard_band_simple`, `rm_gum_guard_band_simple_f32`, `rm_gum_measurement_capability_index`, `rm_gum_measurement_capability_index_f32`, `rm_gum_nonconformance_probability`, `rm_gum_nonconformance_probability_f32`, `rm_gum_pairwise_degree_of_equivalence`, `rm_gum_pairwise_degree_of_equivalence_f32`, `rm_gum_producer_risk`, `rm_gum_producer_risk_f32`, `rm_gum_score_class`, `rm_gum_score_class_f32`, `rm_gum_test_uncertainty_ratio`, `rm_gum_test_uncertainty_ratio_f32`, `rm_gum_z_prime_score`, `rm_gum_z_prime_score_f32`, `rm_gum_z_score`, `rm_gum_z_score_f32`, `rm_gum_zeta_score`, `rm_gum_zeta_score_f32` |
| `wasm/js/gum.d.ts` | `STATUS`, `GumError`, `Values`, `McSummary`, `McResult`, `Budget`, `Derivatives`, `Sensitivity`, `TypeA`, `GumValidation`, `Contributions`, `Shares`, `MultivariateSummary`, `Functions`, `GumModule`, `load`, `constructor`, `status`, `code`, `input`, `reason`, `call`, `normalCdf`, `normalQuantile`, `studentTCdf`, `studentTQuantile`, `coverageFactor`, `expandedUncertainty`, `coverageProbability`, `typeBDegreesOfFreedom`, `combinedStandardUncertainty`, `combinedStandardUncertaintyCorrelated`, `combinedStandardUncertaintyCovariance`, `effectiveDegreesOfFreedom`, `uniformOpen`, `mcSummary`, `sample`, `monteCarloFixed`, `monteCarloAdaptive`, `uncertaintyBudget`, `sensitivityCoefficients`, `mixedDerivatives`, `secondOrderStandardUncertainty`, `uncertaintyContributions`, `contributionShares`, `relativeUncertaintyPowerModel`, `outputCovariance`, `outputCorrelation`, `coverageFactorTrapezoidal`, `coverageProbabilityTrapezoidal`, `coverageFactorArcsine`, `coverageRegionProbability`, `coverageRegionFactor`, `monteCarloFixedCorrelated`, `typeAEvaluation`, `typeACovarianceOfMeans`, `typeACorrelation`, `gumValidation`, `mcMultivariateSummary`, `mcCoverageRegionFactor`, `typeBRectangular`, `typeBTriangular`, `typeBArcsine`, `typeBTrapezoidal`, `typeBCurvilinearTrapezoidal`, `version`, `exports`, `functionNames`, `f64`, `f32`, `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`, `BAD_CALL`, `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`, `summary`, `trials`, `batches`, `numerical_tolerance`, `y`, `combined_standard_uncertainty`, `effective_degrees_of_freedom`, `coverage_factor`, `expanded_uncertainty`, `c`, `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`, `standard_deviation`, `degrees_of_freedom`, `d_low`, `d_high`, `delta`, `passed`, `contributions`, `shares`, `estimate`, `covariance`, `name`, `args`, `z`, `p`, `t`, `nu`, `u_c`, `k`, `relative_uncertainty`, `u`, `r`, `v`, `bits`, `values`, `kind`, `a`, `b`, `seed`, `model`, `distributions`, `capacity`, `significant_digits`, `x`, `i`, `j`, `m`, `u_y`, `beta`, `u_expanded`, `low`, `high`, `u_mc`, `half_width`, `d`, `source`, `conformityProbability`, `nonconformanceProbability`, `acceptanceLimits`, `guardBandSimple`, `acceptanceLimitsGuarded`, `conformityDecision`, `measurementCapabilityIndex`, `testUncertaintyRatio`, `consumerRisk`, `producerRisk`, `enNumber`, `zetaScore`, `zScore`, `zPrimeScore`, `scoreClass`, `degreeOfEquivalence`, `pairwiseDegreeOfEquivalence`, `degreeOfEquivalenceToWeightedMean`, `consistencyChiSquare`, `consensusDersimonianLaird`, `consensusMandelPaule` |
| `go/budget.go` | `UncertaintyBudget`, `UncertaintyContributions`, `ContributionShares`, `RelativeUncertaintyPowerModel`, `Budget` |
| `go/combine.go` | `CombinedStandardUncertainty`, `CombinedStandardUncertaintyCorrelated`, `CombinedStandardUncertaintyCovariance`, `OutputCovariance`, `OutputCorrelation` |
| `go/coverage.go` | `CoverageFactorTrapezoidal`, `CoverageProbabilityTrapezoidal`, `CoverageFactorArcsine`, `CoverageFactor`, `ExpandedUncertainty`, `CoverageProbability`, `CoverageRegionProbability`, `CoverageRegionFactor` |
| `go/dual.go` | `Add`, `Sub`, `Mul`, `Div`, `Neg`, `From`, `Constant`, `Value`, `Sqrt`, `Exp`, `Ln`, `Sin`, `Cos`, `Powi`, `SensitivityCoefficients`, `Dual` |
| `go/errors.go` | `Error`, `Is`, `ErrInvalidInput`, `ErrNoValue`, `ErrNoConvergence`, `InvalidInputError`, `NoValueError`, `NoConvergenceError` |
| `go/gum.go` | `Version`, `Float` |
| `go/jet.go` | `Jet`, `Add`, `Sub`, `Mul`, `Div`, `Neg`, `From`, `Constant`, `Value`, `Sqrt`, `Exp`, `Ln`, `Sin`, `Cos`, `Powi`, `MixedDerivatives`, `Derivatives` |
| `go/monte_carlo.go` | `MonteCarloFixed`, `MonteCarloFixedCorrelated`, `MonteCarloAdaptive`, `McResult`, `Summary`, `NumericalTolerance` |
| `go/normal.go` | `NormalCdf`, `NormalQuantile` |
| `go/sampling.go` | `NewNormal`, `NewRectangular`, `NewTriangular`, `NewArcsine`, `NewStudentT`, `UniformOpen`, `Sample`, `RandomSource`, `DistributionKind`, `Distribution`, `DistributionNormal`, `Kind` |
| `go/scalar.go` | `Eval`, `EvalFloat`, `Add`, `Sub`, `Mul`, `Div`, `Neg`, `From`, `Constant`, `Sqrt`, `Exp`, `Ln`, `Sin`, `Cos`, `Powi`, `Value`, `Scalar`, `Model`, `Plain`, `ModelFunc` |
| `go/second_order.go` | `SecondOrderStandardUncertainty` |
| `go/student_t.go` | `StudentTCdf`, `StudentTQuantile` |
| `go/summary.go` | `TypeAEvaluation`, `TypeACovarianceOfMeans`, `TypeACorrelation`, `NewMcSummary`, `NewGumValidation`, `McMultivariateSummary`, `McCoverageRegionFactor`, `TypeA`, `McSummary`, `Validation`, `Passed` |
| `go/welch.go` | `EffectiveDegreesOfFreedom`, `TypeBDegreesOfFreedom`, `TypeBRectangular`, `TypeBTriangular`, `TypeBArcsine`, `TypeBTrapezoidal`, `TypeBCurvilinearTrapezoidal` |
| `go/cgo/gumcgo.go` | `NormalCdf`, `NormalQuantile`, `StudentTCdf`, `StudentTQuantile`, `CoverageFactor`, `ExpandedUncertainty`, `CoverageProbability`, `TypeBDegreesOfFreedom`, `CombinedStandardUncertainty`, `CombinedStandardUncertaintyCorrelated`, `CombinedStandardUncertaintyCovariance`, `EffectiveDegreesOfFreedom`, `UniformOpen`, `NewMcSummary`, `Sample`, `MonteCarloFixed`, `MonteCarloAdaptive`, `NormalCdfF32`, `NormalQuantileF32`, `StudentTCdfF32`, `StudentTQuantileF32`, `CoverageFactorF32`, `ExpandedUncertaintyF32`, `CoverageProbabilityF32`, `TypeBDegreesOfFreedomF32`, `CombinedStandardUncertaintyF32`, `CombinedStandardUncertaintyCorrelatedF32`, `CombinedStandardUncertaintyCovarianceF32`, `EffectiveDegreesOfFreedomF32`, `UniformOpenF32`, `NewMcSummaryF32`, `SampleF32`, `MonteCarloFixedF32`, `MonteCarloAdaptiveF32` |
| `python/ricemath_gum/__init__.py` | `__version__`, `__all__`, `Distribution`, `DistributionKind`, `GumError`, `InvalidInputError`, `LibraryNotFoundError`, `NoConvergenceError`, `NoValueError`, `NullPointerError`, `PanicError`, `UnknownError` |
| `python/ricemath_gum/_errors.py` | `GumError`, `InvalidInputError`, `NoValueError`, `NoConvergenceError`, `NullPointerError`, `PanicError`, `UnknownError`, `check` |
| `python/ricemath_gum/_functions.py` | `DistributionKind`, `Distribution`, `g`, `q`, `w`, `h`, `ao`, `dg`, `r`, `f`, `x`, `u`, `t`, `s` |
| `python/ricemath_gum/_native.py` | `LibraryNotFoundError`, `Detail`, `taylor`, `argtypes`, `load` |
| `perl/lib/Math/RiceMath/Gum.pm` | `VERSION`, `EXPORT_OK`, `effective_degrees_of_freedom`, `type_b_degrees_of_freedom`, `type_b_rectangular`, `type_b_triangular`, `type_b_arcsine`, `type_b_trapezoidal`, `type_b_curvilinear_trapezoidal`, `uncertainty_budget`, `uncertainty_contributions`, `contribution_shares`, `relative_uncertainty_power_model`, `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`, `output_covariance`, `output_correlation`, `normal_cdf`, `normal_quantile`, `uniform_open`, `second_order_standard_uncertainty`, `sensitivity_coefficients`, `mixed_derivatives`, `student_t_cdf`, `student_t_quantile`, `coverage_factor_trapezoidal`, `coverage_probability_trapezoidal`, `coverage_factor_arcsine`, `coverage_factor`, `expanded_uncertainty`, `coverage_probability`, `coverage_region_probability`, `coverage_region_factor`, `type_a_evaluation`, `type_a_covariance_of_means`, `type_a_correlation`, `mc_summary`, `gum_validation`, `mc_multivariate_summary`, `mc_coverage_region_factor`, `monte_carlo_fixed`, `monte_carlo_fixed_correlated`, `monte_carlo_adaptive` |
| `perl/lib/Math/RiceMath/Gum/Budget.pm` | `new`, `uncertainty_budget`, `uncertainty_contributions`, `contribution_shares`, `relative_uncertainty_power_model`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/Combine.pm` | `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`, `output_covariance`, `output_correlation`, `VERSION`, `EXPORT_OK`, `PRECISION` |
| `perl/lib/Math/RiceMath/Gum/Coverage.pm` | `coverage_factor_trapezoidal`, `coverage_probability_trapezoidal`, `coverage_factor_arcsine`, `coverage_factor`, `expanded_uncertainty`, `coverage_probability`, `coverage_region_probability`, `coverage_region_factor`, `EXPORT_OK`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/Dual.pm` | `new`, `constant`, `value`, `sqrt`, `exp`, `ln`, `sin`, `cos`, `powi`, `sensitivity_coefficients`, `VERSION`, `EXPORT_OK` |
| `perl/lib/Math/RiceMath/Gum/Error.pm` | `new`, `throw`, `kind`, `message`, `name`, `reason`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/Jet.pm` | `new`, `constant`, `value`, `sqrt`, `exp`, `ln`, `sin`, `cos`, `powi`, `mixed_derivatives`, `VERSION`, `EXPORT_OK` |
| `perl/lib/Math/RiceMath/Gum/Normal.pm` | `normal_cdf`, `normal_quantile`, `EXPORT_OK`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/Sampling.pm` | `uniform_open`, `sample`, `new`, `next_u64`, `EXPORT_OK`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/Scalar.pm` | `new`, `constant`, `value`, `sqrt`, `exp`, `ln`, `sin`, `cos`, `powi`, `eval`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/SecondOrder.pm` | `second_order_standard_uncertainty`, `EXPORT_OK`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/StudentT.pm` | `student_t_cdf`, `student_t_quantile`, `EXPORT_OK`, `VERSION` |
| `perl/lib/Math/RiceMath/Gum/Summary.pm` | `type_a_evaluation`, `type_a_covariance_of_means`, `type_a_correlation`, `mc_summary`, `gum_validation`, `mc_multivariate_summary`, `mc_coverage_region_factor`, `new`, `VERSION`, `EXPORT_OK` |
| `perl/lib/Math/RiceMath/Gum/Welch.pm` | `effective_degrees_of_freedom`, `type_b_degrees_of_freedom`, `type_b_rectangular`, `type_b_triangular`, `type_b_arcsine`, `type_b_trapezoidal`, `type_b_curvilinear_trapezoidal`, `VERSION` |
| `matlab/generated/+ricemath/+gum/combined_standard_uncertainty.m` | `combined_standard_uncertainty` |
| `matlab/generated/+ricemath/+gum/combined_standard_uncertainty_correlated.m` | `combined_standard_uncertainty_correlated` |
| `matlab/generated/+ricemath/+gum/combined_standard_uncertainty_covariance.m` | `combined_standard_uncertainty_covariance` |
| `matlab/generated/+ricemath/+gum/contribution_shares.m` | `contribution_shares` |
| `matlab/generated/+ricemath/+gum/coverage_factor.m` | `coverage_factor` |
| `matlab/generated/+ricemath/+gum/coverage_factor_arcsine.m` | `coverage_factor_arcsine` |
| `matlab/generated/+ricemath/+gum/coverage_factor_trapezoidal.m` | `coverage_factor_trapezoidal` |
| `matlab/generated/+ricemath/+gum/coverage_probability.m` | `coverage_probability` |
| `matlab/generated/+ricemath/+gum/coverage_probability_trapezoidal.m` | `coverage_probability_trapezoidal` |
| `matlab/generated/+ricemath/+gum/coverage_region_factor.m` | `coverage_region_factor` |
| `matlab/generated/+ricemath/+gum/coverage_region_probability.m` | `coverage_region_probability` |
| `matlab/generated/+ricemath/+gum/effective_degrees_of_freedom.m` | `effective_degrees_of_freedom` |
| `matlab/generated/+ricemath/+gum/expanded_uncertainty.m` | `expanded_uncertainty` |
| `matlab/generated/+ricemath/+gum/gum_validation.m` | `gum_validation` |
| `matlab/generated/+ricemath/+gum/mc_coverage_region_factor.m` | `mc_coverage_region_factor` |
| `matlab/generated/+ricemath/+gum/mc_multivariate_summary.m` | `mc_multivariate_summary` |
| `matlab/generated/+ricemath/+gum/mc_summary.m` | `mc_summary` |
| `matlab/generated/+ricemath/+gum/mixed_derivatives.m` | `mixed_derivatives` |
| `matlab/generated/+ricemath/+gum/monte_carlo_adaptive.m` | `monte_carlo_adaptive` |
| `matlab/generated/+ricemath/+gum/monte_carlo_fixed.m` | `monte_carlo_fixed` |
| `matlab/generated/+ricemath/+gum/monte_carlo_fixed_correlated.m` | `monte_carlo_fixed_correlated` |
| `matlab/generated/+ricemath/+gum/normal_cdf.m` | `normal_cdf` |
| `matlab/generated/+ricemath/+gum/normal_quantile.m` | `normal_quantile` |
| `matlab/generated/+ricemath/+gum/output_correlation.m` | `output_correlation` |
| `matlab/generated/+ricemath/+gum/output_covariance.m` | `output_covariance` |
| `matlab/generated/+ricemath/+gum/relative_uncertainty_power_model.m` | `relative_uncertainty_power_model` |
| `matlab/generated/+ricemath/+gum/sample.m` | `sample` |
| `matlab/generated/+ricemath/+gum/second_order_standard_uncertainty.m` | `second_order_standard_uncertainty` |
| `matlab/generated/+ricemath/+gum/sensitivity_coefficients.m` | `sensitivity_coefficients` |
| `matlab/generated/+ricemath/+gum/student_t_cdf.m` | `student_t_cdf` |
| `matlab/generated/+ricemath/+gum/student_t_quantile.m` | `student_t_quantile` |
| `matlab/generated/+ricemath/+gum/type_a_correlation.m` | `type_a_correlation` |
| `matlab/generated/+ricemath/+gum/type_a_covariance_of_means.m` | `type_a_covariance_of_means` |
| `matlab/generated/+ricemath/+gum/type_a_evaluation.m` | `type_a_evaluation` |
| `matlab/generated/+ricemath/+gum/type_b_arcsine.m` | `type_b_arcsine` |
| `matlab/generated/+ricemath/+gum/type_b_curvilinear_trapezoidal.m` | `type_b_curvilinear_trapezoidal` |
| `matlab/generated/+ricemath/+gum/type_b_degrees_of_freedom.m` | `type_b_degrees_of_freedom` |
| `matlab/generated/+ricemath/+gum/type_b_rectangular.m` | `type_b_rectangular` |
| `matlab/generated/+ricemath/+gum/type_b_trapezoidal.m` | `type_b_trapezoidal` |
| `matlab/generated/+ricemath/+gum/type_b_triangular.m` | `type_b_triangular` |
| `matlab/generated/+ricemath/+gum/uncertainty_budget.m` | `uncertainty_budget` |
| `matlab/generated/+ricemath/+gum/uncertainty_contributions.m` | `uncertainty_contributions` |
| `matlab/generated/+ricemath/+gum/uniform_open.m` | `uniform_open` |
| `matlab/generated/+ricemath/+gum/version.m` | `version` |
| `excel/src/engine.ts` | `ExcelErrorCode`, `setEngine`, `engine`, `setErrorFactory`, `call` |
| `excel/src/functions.ts` | `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`, `output_covariance`, `output_correlation`, `sensitivity_coefficients`, `mixed_derivatives`, `normal_cdf`, `normal_quantile`, `uniform_open`, `sample`, `second_order_standard_uncertainty`, `student_t_cdf`, `student_t_quantile`, `coverage_factor_trapezoidal`, `coverage_probability_trapezoidal`, `coverage_factor_arcsine`, `coverage_factor`, `expanded_uncertainty`, `coverage_probability`, `coverage_region_probability`, `coverage_region_factor`, `type_a_evaluation`, `type_a_covariance_of_means`, `type_a_correlation`, `mc_summary`, `gum_validation`, `mc_multivariate_summary`, `mc_coverage_region_factor`, `monte_carlo_fixed`, `monte_carlo_fixed_correlated`, `monte_carlo_adaptive`, `effective_degrees_of_freedom`, `type_b_degrees_of_freedom`, `type_b_rectangular`, `type_b_triangular`, `type_b_arcsine`, `type_b_trapezoidal`, `type_b_curvilinear_trapezoidal`, `uncertainty_budget`, `uncertainty_contributions`, `contribution_shares`, `relative_uncertainty_power_model` |
| `excel/src/register.ts` | `registrations` |
| `excel-xll/src/udf_list.h` | `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`, `output_covariance`, `normal_cdf`, `normal_quantile`, `coverage_factor_arcsine`, `type_b_degrees_of_freedom`, `type_b_rectangular`, `type_b_triangular`, `type_b_arcsine`, `student_t_cdf`, `student_t_quantile`, `coverage_factor`, `coverage_probability`, `coverage_factor_trapezoidal`, `coverage_probability_trapezoidal`, `type_b_trapezoidal`, `type_b_curvilinear_trapezoidal`, `expanded_uncertainty`, `coverage_region_probability`, `coverage_region_factor`, `uniform_open`, `type_a_evaluation`, `mc_summary`, `output_correlation`, `uncertainty_contributions`, `contribution_shares`, `sensitivity_coefficients`, `mixed_derivatives`, `second_order_standard_uncertainty`, `gum_validation`, `mc_multivariate_summary`, `mc_coverage_region_factor`, `uncertainty_budget`, `sample`, `monte_carlo_fixed`, `monte_carlo_adaptive`, `monte_carlo_fixed_correlated`, `type_a_covariance_of_means`, `type_a_correlation`, `effective_degrees_of_freedom`, `relative_uncertainty_power_model`, `xlAutoOpen`, `xlAutoClose`, `xlAutoFree12` |
| `excel-xll/src/xll_abi.h` | `XLL`, `XLOPER12`, `xltype`, `xltypeNum`, `xltypeStr`, `xltypeErr`, `xltypeMulti`, `xltypeInt`, `xlerrValue`, `xlerrNum`, `xlretSuccess`, `xlSpecial`, `xlFree`, `xlGetName`, `xlCoerce`, `xlfRegister` |

Binding evidence sources: `docs/c-api.md` (callbacks, buffers, error detail and examples),
`docs/wasm.md` and `wasm/js/example.mjs` (load, f64/f32 and copied arrays), `docs/go.md`
and `go/example_test.go`, `go/cgo/doc.go` (17 numerical functions per precision),
`docs/python.md` and `python/examples/example.py`, `docs/perl.md` and `perl/t/20-docs.t`,
`docs/matlab.md` and `matlab/tests/test_docs.m`, `docs/excel.md` and `excel/tests/`,
`docs/excel-xll.md` and `excel-xll/tests/harness.c`. These execute examples or check
contracts at surface level; B1 remains open for individual constants, fields and utility items.
Concrete additional gaps: `summary::mc_multivariate_summary` says only "Named invalid inputs"
and does not enumerate argument names/ranges/order; `mc_coverage_region_factor` omits the
finite/symmetry checks from its Errors prose. `lib.rs` says every function returns a value
or Error although trait operations and uniform_open are infallible; its root-and-module
availability statement omits the later functions and TypeA/GumValidation that are module-only.
These are documentation findings for a later row; public API behavior is unchanged.

Revision 3 documentation row (GUM-SVERIF-FIX-R3-3, rustdoc comments only, no code change):

- C1 fixed for each public function, type, trait and constant of the item table above: its
  rustdoc has a `# Citation` section with the source, locator `missing` and `read: none`, and
  names its spec file. No source was read; no locator was written. C1 stays open for the
  module rustdoc, the members of the second table (they share the enclosing declaration)
  and the binding items (B1).
- F1-D45 fixed for the same items: a `# Precision` section states the calculation policy.
  `student_t_cdf` and `student_t_quantile` compute in f64 and round once to `T`;
  `coverage_factor`, `coverage_probability`, `expanded_uncertainty` and `uncertainty_budget`
  compute in `T` except the t-distribution value from those two functions; `mc_summary`,
  `mc_coverage_region_factor` and `monte_carlo_fixed(_correlated)` compute the coverage rank
  in f64; `monte_carlo_adaptive` and `gum_validation` compute the numerical tolerance in f64
  and round it once; every other item computes in `T`. This states the policy of the code; it
  does not claim D45 conformance, because no published coefficient source was read.
- `mc_coverage_region_factor` and `mc_multivariate_summary` Errors prose now lists every
  check in validation order with its argument name, including the finite checks of
  `estimate` and `covariance`, and states that symmetry of `covariance` is not checked (only
  its lower triangle is read).
- `lib.rs` now says that only fallible functions return `Result` and names the infallible
  items, and its availability statement names the root-only items and the module-only items
  (including `TypeA` and `GumValidation`).
- Still open, with reason: U1, D1, E1 (rows marked open above), A1 (no compiling example per
  type, trait and constant), B1 and B2 (binding declarations are outside `src/`). Therefore
  D6.1 to D6.5 stay `no`.

## D7.1 generator dependency audit

Audit boundary: independent means expected values do not execute the Rust crate, C library,
wasm or another binding. It does not mean O and X share no inputs or Python utilities.
P deliberately calls the implementation to test relations; it does not construct an O/X value.
A float mirror is not an independent method: it estimates target-arithmetic errors for k.
Binding-vs-native result tables are ABI consistency tests, not independent numerical oracles.

| Generator / dependencies | Expected-value construction and independence limits |
|---|---|
| `tools/oracle/gen_fixtures.py` → `formulas.py`, `models.py`, `sampling.py`, `mirror.py`, mpmath/sympy/numpy/scipy | O: 60-digit closed forms, exact fractions, symbolic derivatives and analytic MC distributions. S: fraction sums, density quadrature, erfinv/closed quantiles, mpmath.diff. S is selective, not present on every row. X: textbook NumPy sums, complex step, SciPy CDF/PPF and selected exact normal moments; absent X stays absent. Mirror only sets k/decision consistency. No crate/binding import or execution. |
| `tools/oracle/gen_contributions.py` → `mirror.py`, mpmath/numpy | O: each norm and output entry from defining sums; X: float64 hypot and normalized squares, including each buffer entry; mirror sets k. No crate calls. |
| `tools/oracle/gen_type_a.py` → Fraction/mpmath/numpy | O: exact rounded-input moments, then roots; X: mean/std/cov/corrcoef float64. Target compensated mirror sets k, not O. No crate calls. |
| `tools/oracle/gen_type_b.py` → mpmath/numpy/scipy.stats/scipy.integrate | O: closed moments; X: unit-width SciPy moments/dblquad scaled back to physical width. Typed mirror sets k; no crate calls. |
| `tools/oracle/gen_coverage_shapes.py` → mpmath/numpy/scipy.stats | O: piecewise trapezoid and sine arcsine formulas; X: SciPy distribution PPF/CDF. No crate calls. |
| `tools/oracle/gen_coverage_region.py` → mpmath/numpy/scipy.stats | O: gammainc and findroot, with SciPy chi2 PPF as initial guess. X: chi2 CDF/PPF. O's root equation is independent of the crate but its starting point depends on X; not two fully isolated calculations. Target tail mirror sets k. |
| `tools/oracle/gen_multivariate.py` → Fraction/Decimal/numpy | O: exact bilinear products, Decimal roots at precision 80; X: NumPy matrix multiplication / float64 correlation normalization. Mirror sets k. No crate calls. |
| `tools/oracle/gen_mc_correlated.py` → Fraction/statistics/numpy | O: exact linear mean/variance, float64 root and NormalDist quantile, not 60-digit O. X: NumPy eigensystem and fresh standard_normal trials, checked against statistical bound before writing; X numerical results are not retained in the TSV (last column is seed/field). Rust replay checks O only; no retained per-row X replay. |
| `tools/oracle/gen_mc_multivariate.py` → Fraction/mpmath/numpy/scipy.linalg | O: exact moments and 60-digit Cholesky distances; X: NumPy moments/SciPy triangular solve. Valid grouped summary rows contain region-factor values as well; standalone region rows are errors. No crate calls. |
| `tools/oracle/gen_gum_validation.py` → Decimal/numpy | O: 1200-digit decimal differences and significant rounding; X: float64 scientific formatting. Both branches share fields() but execute different arithmetic. Mirror sets k; no crate calls. |
| `tools/sverif/fresh_points.py` → oracle formulas/models, mpmath | O: same independent oracle building blocks, not independent of the original oracle. It calls no core/binding. Only eight fresh function dispatches are retained; fresh-X generation absent. F1 and F3 stay open. |

New audit finding F1-ROUTES: `tools/check_fixtures.py` covers the seven MANIFEST entries
(two value files and five generator sources), not `tests/data/` or its nine generators.
The additional data have generator headers but lack the equivalent manifest integrity gate.
`gen_mc_correlated.py` has a generator-time X check, not a saved numerical X column;
its header label x must not be interpreted as a replayed independent result.
The active audit test guards these limits, not just the existence of a field named x.
No fixtures, generators, tolerances or citation locators were edited or regenerated.

## D7.3 function and precision route matrix

Each row covers f64 and f32 with the named test target. O describes retained expected
values; X describes retained independent evidence where present. A retained SciPy column
is historical evidence, not a new SciPy run: SciPy regeneration unavailable in this session.
P names the executable property entry points. Neither O nor P is replaced by binding replay.
The incomplete full boundary/property/fresh coverage findings in earlier statements remain.

| Function | Precisions | Expected values and executable evidence |
|---|---|---|
| `normal_cdf` | f64, f32 | O:formulas.py erfc/root; selective quadrature/erfinv S; X:SciPy norm; P:`tests/normal.rs::properties_f64/f32, monotonic_both_types` |
| `normal_quantile` | f64, f32 | O:formulas.py erfc/root; selective quadrature/erfinv S; X:SciPy norm; P:`tests/normal.rs::properties_f64/f32, monotonic_both_types` |
| `student_t_cdf` | f64, f32 | O:formulas.py betainc/root; selective quadrature/closed S; X:SciPy t; P:`tests/student_t.rs::properties_f64/f32` |
| `student_t_quantile` | f64, f32 | O:formulas.py betainc/root; selective quadrature/closed S; X:SciPy t; P:`tests/student_t.rs::properties_f64/f32` |
| `coverage_factor` | f64, f32 | O:formulas.py normal/t composition; X:SciPy norm/t composition; P:`tests/coverage.rs::properties_f64/f32` |
| `expanded_uncertainty` | f64, f32 | O:formulas.py normal/t composition; X:SciPy norm/t composition; P:`tests/coverage.rs::properties_f64/f32` |
| `coverage_probability` | f64, f32 | O:formulas.py normal/t composition; X:SciPy norm/t composition; P:`tests/coverage.rs::properties_f64/f32` |
| `type_b_degrees_of_freedom` | f64, f32 | O:formulas.py effective_dof + exact fraction S; X:NumPy textbook dof; P:`tests/welch.rs::properties_f64/f32` |
| `combined_standard_uncertainty` | f64, f32 | O:formulas.py combined/cov + exact fraction S; X:NumPy textbook quadratic forms; P:`tests/combine.rs::order_and_scale, three_forms_agree, full_correlation` |
| `combined_standard_uncertainty_correlated` | f64, f32 | O:formulas.py combined/cov + exact fraction S; X:NumPy textbook quadratic forms; P:`tests/combine.rs::order_and_scale, three_forms_agree, full_correlation` |
| `combined_standard_uncertainty_covariance` | f64, f32 | O:formulas.py combined/cov + exact fraction S; X:NumPy textbook quadratic forms; P:`tests/combine.rs::order_and_scale, three_forms_agree, full_correlation` |
| `effective_degrees_of_freedom` | f64, f32 | O:formulas.py effective_dof + exact fraction S; X:NumPy textbook dof; P:`tests/welch.rs::properties_f64/f32` |
| `uniform_open` | f64, f32 | O:sampling.py exact bits / high precision draws; X:unavailable; exact bit mapping O and P instead; P:`tests/sampling.rs::uniform_endpoints_exact, support_and_determinism` |
| `mc_summary` | f64, f32 | O:Fraction moments; sorted rank definitions in formulas.py; X:unavailable; no retained X; P:`tests/summary.rs::route_p_f64/f32` |
| `sample` | f64, f32 | O:sampling.py exact bits / high precision draws; X:NumPy draw mirror for sample; method shares design; P:`tests/sampling.rs::uniform_endpoints_exact, support_and_determinism` |
| `monte_carlo_fixed` | f64, f32 | O:analytic distribution fields with statistical/adaptive bounds; X:unavailable; no retained X; P:`tests/monte_carlo.rs::route_p_both_types` |
| `monte_carlo_adaptive` | f64, f32 | O:analytic distribution fields with statistical/adaptive bounds; X:unavailable; no retained X; P:`tests/monte_carlo.rs::route_p_both_types` |
| `sensitivity_coefficients` | f64, f32 | O:sympy derivatives; mpmath.diff S; X:NumPy complex step (coefficients only); P:`tests/dual.rs::algebra_and_coefficients` |
| `mixed_derivatives` | f64, f32 | O:sympy derivatives; mpmath.diff S through order two; X:unavailable; no retained X; P:`tests/jet.rs::algebra_and_model_properties, mixed_partials_are_symmetric` |
| `coverage_factor_trapezoidal` | f64, f32 | O:gen_coverage_shapes.py piecewise/sine formulas; X:SciPy trapezoid/arcsine; P:`tests/coverage_shapes.rs::generated_rows_and_route_p_both_types` |
| `coverage_probability_trapezoidal` | f64, f32 | O:gen_coverage_shapes.py piecewise/sine formulas; X:SciPy trapezoid/arcsine; P:`tests/coverage_shapes.rs::generated_rows_and_route_p_both_types` |
| `coverage_factor_arcsine` | f64, f32 | O:gen_coverage_shapes.py piecewise/sine formulas; X:SciPy trapezoid/arcsine; P:`tests/coverage_shapes.rs::generated_rows_and_route_p_both_types` |
| `type_b_rectangular` | f64, f32 | O:gen_type_b.py closed moments; X:SciPy moments/dblquad; P:`tests/type_b.rs::generated (both types)` |
| `type_b_triangular` | f64, f32 | O:gen_type_b.py closed moments; X:SciPy moments/dblquad; P:`tests/type_b.rs::generated (both types)` |
| `type_b_arcsine` | f64, f32 | O:gen_type_b.py closed moments; X:SciPy moments/dblquad; P:`tests/type_b.rs::generated (both types)` |
| `type_b_trapezoidal` | f64, f32 | O:gen_type_b.py closed moments; X:SciPy moments/dblquad; P:`tests/type_b.rs::generated (both types)` |
| `type_b_curvilinear_trapezoidal` | f64, f32 | O:gen_type_b.py closed moments; X:SciPy moments/dblquad; P:`tests/type_b.rs::generated (both types)` |
| `relative_uncertainty_power_model` | f64, f32 | O:gen_contributions.py defining sums, every output; X:NumPy hypot and normalized squares; P:`tests/contributions.rs::generated_f64/f32 (properties)` |
| `type_a_covariance_of_means` | f64, f32 | O:gen_type_a.py Fraction moments/mpmath roots; X:NumPy mean/std/cov/corrcoef; P:`tests/type_a.rs::generated_f64/f32 (properties)` |
| `type_a_correlation` | f64, f32 | O:gen_type_a.py Fraction moments/mpmath roots; X:NumPy mean/std/cov/corrcoef; P:`tests/type_a.rs::generated_f64/f32 (properties)` |
| `coverage_region_probability` | f64, f32 | O:gen_coverage_region.py gammainc/root (SciPy-seeded); X:SciPy chi2; P:`tests/coverage_region.rs::m1_equals_normal_factor, m2_closed_form, factor_and_probability_are_inverse` (f64); `tests/sverif.rs::coverage_region_route_p_f32` (f32) |
| `coverage_region_factor` | f64, f32 | O:gen_coverage_region.py gammainc/root (SciPy-seeded); X:SciPy chi2; P:`tests/coverage_region.rs::m1_equals_normal_factor, m2_closed_form, factor_and_probability_are_inverse` (f64); `tests/sverif.rs::coverage_region_route_p_f32` (f32) |
| `uncertainty_contributions` | f64, f32 | O:gen_contributions.py defining sums, every output; X:NumPy hypot and normalized squares; P:`tests/contributions.rs::generated_f64/f32 (properties)` |
| `contribution_shares` | f64, f32 | O:gen_contributions.py defining sums, every output; X:NumPy hypot and normalized squares; P:`tests/contributions.rs::generated_f64/f32 (properties)` |
| `output_covariance` | f64, f32 | O:gen_multivariate.py Fraction/Decimal products; X:NumPy matrix products/normalization; P:`tests/multivariate.rs::generated_bounds_and_errors (both types; properties)` |
| `output_correlation` | f64, f32 | O:gen_multivariate.py Fraction/Decimal products; X:NumPy matrix products/normalization; P:`tests/multivariate.rs::generated_bounds_and_errors (both types; properties)` |
| `type_a_evaluation` | f64, f32 | O:gen_type_a.py Fraction moments/mpmath roots; X:NumPy mean/std/cov/corrcoef; P:`tests/type_a.rs::generated_f64/f32 (properties)` |
| `gum_validation` | f64, f32 | O:gen_gum_validation.py Decimal rounding/differences; X:NumPy float64 formatting/differences (shared dispatcher); P:`tests/gum_validation.rs::replay_and_properties (both types)` |
| `mc_multivariate_summary` | f64, f32 | O:gen_mc_multivariate.py Fraction moments/mpmath distances; valid grouped rows; X:NumPy/SciPy solve; grouped xref values; P:`tests/mc_multivariate.rs::generated_f64/f32 (properties)` |
| `mc_coverage_region_factor` | f64, f32 | O:gen_mc_multivariate.py Fraction moments/mpmath distances; valid grouped rows; X:NumPy/SciPy solve; grouped xref values; P:`tests/mc_multivariate.rs::generated_f64/f32 (properties)` |
| `second_order_standard_uncertainty` | f64, f32 | O:sympy derivatives/formulas.py variance; numerical derivative S; X:selected product/square/linear exact moments only; P:`tests/second_order.rs::route_p_both_types` |
| `uncertainty_budget` | f64, f32 | O:gen_fixtures.py budget_chain, symbolic derivatives; X:unavailable; no retained X; P:`tests/budget.rs::properties_f64/f32` |
| `monte_carlo_fixed_correlated` | f64, f32 | O:gen_mc_correlated.py analytic linear normal; float64 endpoints; X:NumPy generator-time statistical check only; unavailable retained X values; P:`tests/mc_correlated.rs::diagonal_matches_independent_f64/f32` |

D7.1 is yes for independence from code under test of the inspected numerical expected-value
routes, with the graph and limitations above. It does not certify full O/S/X coverage or
integrity of additional data. D7.3 remains no: f32 coverage-region P is not mapped, several
functions have no independent X, and retained fresh replay is still only eight functions.
The new tests prove accounting and preserve these absences; they do not create missing routes.

## Revision 3 route integrity and mutation map (R3-4)

Changes: `tests/sverif.rs` gains four tests; no fixture, generator, tolerance, production
code or citation locator changed.

- D7.1, additional data: `data_files_name_existing_generators` reads each of the 18 files of
  `tests/data/` and checks that its first line names `gen_<stem>.py`, that this generator exists
  in `tools/oracle/` (nine generators) and that the file has rows.
  D7.1 stays open: no generator-written digest covers tests/data/. `tools/check_fixtures.py`
  checks only the MANIFEST of `tests/fixtures/`, which `gen_fixtures.py` writes. A digest of
  `tests/data/` must come from the nine generators (or their run), and `tools/oracle/` may not
  change in this row; a digest typed by hand would not be generator evidence. F1-ROUTES stays
  open for the digest only.
- D7.3: f32 coverage-region P is now mapped: `coverage_region_route_p_f32` checks the
  one-output identity against `coverage_factor`, the factor/probability inverse and the order
  in p and m, all in f32. The route test checks that each matrix row names X or marks it
  unavailable, and that both coverage-region rows name the f32 P test. X stays unavailable
  (not present) for `uniform_open`, `mc_summary`, `monte_carlo_fixed`, `monte_carlo_adaptive`,
  `mixed_derivatives`, `uncertainty_budget` and `monte_carlo_fixed_correlated` (retained values);
  these absences are recorded, not filled. Fresh replay of more than eight dispatches is not
  added here, so D7.3 stays no for that reason only.
- D7.5: the map below names, for each failure mode of D7.5, the suite and the test that kills it.
  `failure_modes_map_to_killing_tests` checks that each named file holds each named test.
  The mutant suites are `tests/mutants_<n>_*.rs` with their survivor notes in `docs/mutants/`.
  No mutant suite was written for the unscaled sum; the counterexample
  `unscaled_sum_counterexample_both_types` fails for an unscaled sum of squares (overflow at
  3e200 and underflow at 3e-200 in f64, 1e30 and 1e-30 in f32). It is a counterexample, not a
  cargo-mutants run; no mutant of the scaling was run in this session.

| Failure mode | Suite and killing tests |
|---|---|
| wrong formula | `tests/mutants_2_coverage.rs::strict_oracle_neighborhoods`, `tests/mutants_3_student_t_summary.rs::correctly_rounded_quantile_oracles`, `tests/mutants_4_combine_coverage.rs::normal_quantile_orders_neighboring_central_probabilities` |
| missing third-order term | `tests/mutants_6_jet_summary.rs::jet_sqrt_third_order_coefficient_is_exact_at_four`, `tests/mutants_6_jet_summary.rs::jet_sqrt_third_order_coefficient_f32`, `tests/sverif.rs::nonnegative_third_derivative_increases_variance` |
| unstable unscaled sum | `tests/sverif.rs::unscaled_sum_counterexample_both_types`, `tests/mutants_4_combine_coverage.rs::correlation_checks_every_diagonal_and_uses_its_own_scale` |
| wrong interval rank | `tests/mutants_3_student_t_summary.rs::smallest_valid_interval_and_equal_upper_rank`, `tests/mutants_3_student_t_summary.rs::empirical_rank_zero_is_rejected`, `tests/sverif.rs::summary_adjacent_ranks_and_ties` |
| incorrect error mapping | `tests/mutants_4_combine_coverage.rs::budget_reports_probability_before_correlation_degrees_error`, `tests/mutants_1_monte_carlo.rs::invalid_probabilities_fail_before_evaluating_model`, `tests/mutants_5_coverage_student_t.rs::second_order_total_boundaries` |

| ID | Status | Evidence |
|---|---|---|
| D7.1 | no | R3-4: data headers and generators checked by data_files_name_existing_generators; D7.1 stays open for the missing generator-written digest of tests/data/ |
| D7.3 | no | R3-4: f32 coverage-region P mapped (coverage_region_route_p_f32); absent X marked unavailable; retained fresh replay still eight dispatches |
| D7.5 | yes | R3-4: every failure mode maps to a suite and killing test (failure_modes_map_to_killing_tests); the unscaled sum is a counterexample, not a mutant run |

## D1.27 upstream recheck

D1.27 remains SKIPPED. Exact unavailable material: pinned mpmath 1.3.0, sympy 1.14.0,
numpy 2.3.5 and scipy 1.16.3 upstream documentation/API inventories; source text of
JCGM 100:2008 and JCGM 101:2008, Welch (1947), Satterthwaite (1946), Box and Muller
(1958), and Marsaglia and Tsang (2000). PROVENANCE permits the listed documentation/text,
but none of those upstream inventories/texts is supplied in this checkout; this task permits
no network retrieval and forbids reading scipy source. Numerical Recipes, GSL and all
GPL/LGPL code remain prohibited. Importable packages or locally generated Rust API docs
are not upstream method inventories. No unavailable source is marked read.

Repository-only scope reconciliation (not an upstream completeness inventory):
covered: first/second-order independent-normal propagation, correlations/covariances,
dual/jet derivatives, Welch, normal/t coverage, five input distributions, fixed/adaptive
MC, Type A/Type B, multivariate covariance/regions and GUM interval validation (the 43
matrix rows). Excluded/deferred per PLAN later-scope paragraph: exponential/multivariate-t
inputs, complex-step derivative API, uncertainty-scalar adapter, and worked JCGM examples.
Candidate methods from upstream: unavailable, names cannot be certified without the actual
permitted inventories. `docs/sverif/proposed/` are repository proposals, not claims of an
upstream API or approved production work. Citations retain `read: none`, locator `missing`.

## Gate recheck 2

`bash tools/gate.sh` at the recheck-2 tree exits 0 and its last line is `GATE GREEN`. The
Octave stage passes: `matlab/tests/test_pkg.m` installs the package (MATLAB replay 3 and
3,833 lines, 0 differences); the XLL stage under wine reports 1,925 replay lines, 43
registrations and 0 failures. F4 is **closed** for the gate: D7.7 is now yes in substance.
Limit: this session ran the gate with the launcher's temporary folder, which is outside the
checkout. The run with `TMPDIR` and `XDG_CACHE_HOME` under target/ needed an approval that this
session did not have, so the inside-checkout branch of test_pkg.m was not run here; follow-up
row R3-5 repeats that run.

| Statement | Recheck 2 | Evidence |
|---|---|---|
| D7.7 | yes | F4 closed: tools/gate.sh exits 0 with last line GATE GREEN; Octave test_pkg.m passes |

## Recheck 3 (row R3-5): upstream inventory and task-local gate run

Date: 2026-12-07. Base: `e36e2fc2`. Ignored tests this row turns on: none. Code, tests and
gate stages are unchanged; only this report changes.

D1.27 stays SKIPPED. No owner-supplied upstream inventory is in the checkout: a search of the
tracked files for upstream, inventory, JCGM, mpmath and sympy names finds no inventory or
standard text. The exact missing material is the list in "D1.27 upstream recheck" above
(pinned mpmath 1.3.0, sympy 1.14.0, numpy 2.3.5 and scipy 1.16.3 documentation/API
inventories; JCGM 100:2008 and JCGM 101:2008 text; Welch (1947), Satterthwaite (1946), Box and
Muller (1958), Marsaglia and Tsang (2000)). No network retrieval was done, no GPL/LGPL code was
read, and no locator was written. The covered and excluded lists above stay a repository-only
reconciliation; the candidate list stays empty until the inventories are supplied.

F4 task-local gate run: `TMPDIR=$PWD/target/r3-5/tmp XDG_CACHE_HOME=$PWD/target/r3-5/cache
bash tools/gate.sh` exits 0 and its last line is `GATE GREEN`. In the Octave stage
`run_tests()` returns success, so all three `%!test` cases of `matlab/tests/test_pkg.m` pass;
with TMPDIR inside the checkout, the package-install case takes its `tempname('/tmp')` branch,
and `build_pkg` keeps its destination rule. Stage output: MATLAB replay 3 lines and
3,833 lines, 0 differences; Python 106 passed; XLL replay 1,925 lines, 0 differences,
43 registrations, 0 failures. The Excel add-in tests wrote their temporary folders under
`target/r3-5/tmp`, which confirms that the gate used the task-local TMPDIR. F4 is closed for
both temporary-folder settings.

| Statement | Recheck 3 | Evidence |
|---|---|---|
| D1.27 | SKIPPED | Upstream inventories and JCGM text not supplied; exact missing material listed above |
| D7.7 | yes | Gate with TMPDIR and XDG_CACHE_HOME under target/ exits 0, last line GATE GREEN; test_pkg.m 3 of 3 |


## Recheck 4 (row GUM-SVERIF-4-RECHECK-3)

Date: 2026-12-07. Base: `df88088b`, after the merge of R3-1, R3-3, R3-4 and R3-5. Only this
report and docs/sverif/followups.md change; no code, test, fixture or generator changes.

- `cargo test --offline --test sverif`: 33 passed, 0 failed, 0 ignored, 0.29 s. No test of
  tests/sverif.rs carries `#[ignore]`, so no ignore was removed and no open finding has an
  ignored test.
- Oracle retry: `python3 -I -c 'import mpmath'` succeeds (mpmath 1.3.0).
  `python3 -I tools/sverif/fresh_points.py --check-duplicates` prints "fresh arguments differ
  from all spec data in both target types" and exits 0. `--replay-only` regenerates the
  stochastic/multivariate block with every value equal to the stored table; the only changed
  line is the mpmath version label (1.4.1 stored, 1.3.0 here). The stored table was kept.
- D3: the R3-1 conjunct map names a test for each conjunct. Its named S: tests all exist in
  tests/sverif.rs and pass. A D3 statement with no "gap" conjunct is now yes; the four
  statements with a gap stay no.
- D6: the R3-3 changes close the precision-policy and Errors-prose items; the audit still
  lists U1, D1, E1, A1, B1 and B2 as open, so D6.1 to D6.5 stay no.
- D7.1 and D7.3 stay no for the reasons recorded by R3-4. D7.5 and D7.7 stay yes.
- D1.27 stays SKIPPED: this needs owner-supplied upstream material, which no fix row can
  supply; it gets no follow-up row.
- Gate: `bash tools/gate.sh` was run at the head of this row with the launcher's temporary
  folder; the run with `TMPDIR` and `XDG_CACHE_HOME` under target/ needed an approval that this
  session did not have. That run is recorded by R3-5 above, and this row changes no code.

Findings: F1 **open, grade B** (narrowed as listed); F2, F3, F4 closed. Grade: B.

| Statement | Recheck 4 | Evidence |
|---|---|---|
| D3.3, D3.5 to D3.21 (except D3.7, D3.9), D3.23 to D3.26 | yes | Each conjunct maps to a named test in "D3 conjunct map" with no gap; all 10 named S: tests exist in tests/sverif.rs and pass; named module tests pass in the gate |
| D3.1 | no | Gap: no per-signature, per-argument matrix (F1) |
| D3.2 | no | Gap: no executable witness for the u32 length guards (F1) |
| D3.4 | no | Gap: no case with +0 against -0 off the diagonal (F1) |
| D3.22 | no | Gap: no executable witness for the u32 length guard without huge buffers (F1) |
| D4.8 to D4.12, D7.4 | yes | Unchanged from R3-2; identities_both_types and type_b_declared_errors pass |
| D6.1 to D6.5 | no | R3-3 fixed the precision policy, the summary Errors prose and the lib.rs availability text; U1, D1, E1, A1, B1 and B2 stay open (F1) |
| D7.1 | no | No generator-written digest of tests/data/ (F1-ROUTES); data_files_name_existing_generators passes |
| D7.3 | no | Retained fresh replay of the stochastic group is still eight dispatches; X unavailable for seven functions (F1) |
| D7.5 | yes | failure_modes_map_to_killing_tests passes |
| D7.7 | yes | R3-5 task-local gate run (GATE GREEN); this row changes no code or gate stage |
| D1.27 | SKIPPED | Upstream inventories and JCGM text still not in the checkout; no network retrieval; missing material as listed in "D1.27 upstream recheck" |

SVERIF: B 2026-12-07 df88088b3424d7817695ecc4ca8c13a04c083202


## Offline finding repairs

The retained evidence was checked again offline. No page was fetched, no mutation campaign
was run, no numerical fixture value or tolerance was changed, and no new grade is assigned.
The full gate is reserved for the factory by the current work packet.

- D3.2 and D3.22: repaired count-limit witness. All three usize-to-u32 conversions in
  `src/summary.rs` call `checked_count`; the private test
  `summary::count_guard_tests::oversized_count_without_large_buffers` checks u32::MAX and
  its successor and checks each field/reason. It allocates no buffer. On a 32-bit target
  a count greater than u32::MAX cannot be represented; that branch is explicitly absent.
  Input-check precedence is unchanged. This refactor changes no numerical results.
  Both std and no_std runs pass all seven selected summary unit tests.
- D3.4: repaired signed-zero witness. `tests/sverif.rs::correlation_signed_zero_both_types`
  compares mirrored +0/-0 off-diagonal entries to the uncorrelated answer in both types.
- D3.1: `deterministic_argument_matrix_both_types` enumerates each real argument/element
  of the 36 deterministic replay dispatches, injects NaN and both infinities, and checks
  the named field. Allowed infinities are excluded from rejection checks explicitly.
  `stochastic_argument_matrix_both_types` supplies additional multivariate and Monte Carlo
  argument, dimension, probability and buffer witnesses. The existing distribution-field,
  extreme-bit, finite-boundary and validation-order tests remain active. This is stronger
  evidence, but it does not establish a complete cross-product of finite extreme values,
  every buffer capacity and every public signature; that original audit statement remains no.
- D6: the 15 audited records and traits now state units, domain/infinity behavior, effects
  of unchecked construction, and attached executable examples. Float constants and VERSION
  also have examples. `public_type_contract_sections` checks the local type contracts.
  The 43 numerical functions now have explicit validation-order and mutation prose.
  These edits do not change signatures or numerical arithmetic. Binding item-local
  citation/precision/example coverage (B1), binding contract links (B2), and a full member
  audit are still required before D6.1 through D6.5 can be yes. Do not infer that a Rust
  type example repairs a missing binding example.
- D7.1: repaired integrity gap. `python3 -I tools/oracle/data_manifest.py --write` writes
  `tests/data/MANIFEST.sha256` for all 20 retained tables, their 11 header-named generators,
  and the digest writer. `python3 -I tools/oracle/data_manifest.py --check` verifies it;
  `tools/check_fixtures.py` invokes the same check in the existing gate step.
  `additional_data_digest_detects_edits` runs the isolated self-test: an edited byte,
  an unlisted table, and an edited generator source must all be rejected by name.
  The manifest is an integrity snapshot of previously generated tables, not a fresh
  numerical oracle run. `--generate --date DATE` runs all header-named data generators
  and writes the digest after they succeed; this regeneration mode was not run here.
- D7.3: repaired stale fresh-replay accounting. The inherited table already replays all
  43 numerical exports: `fresh_points_f32/f64`, `fresh_stochastic_f32/f64`, and
  `fresh_multivariate_f32/f64`, checked by `fresh_replay_covers_every_numerical_export`.
  It is not eight dispatches. `fresh_points.py --check-duplicates` passes for its current
  deterministic argument inventory. The stochastic block is separately seeded and precision
  tagged; this command does not compare that block against every stochastic fixture trace.
  No fresh independent X values were generated by this repair.
- D1.27 remains SKIPPED: the upstream inventories and source texts listed in the upstream
  recheck are absent, and the task explicitly forbids fetching pages. Importing an oracle
  package does not establish a read of its API inventory or source text.
- Historical XLL runtime SKIPPED observations remain outside this evidence: no Excel runtime
  is exercised by these Rust tests. Existing F2/F3/F4 repair evidence is retained; there is
  no new claim of mutation coverage or of a full-gate result.

### Exact scope of unavailable X evidence

The seven absent routes in the D7.3 matrix remain absent. These are limitations of the
retained evidence, not assertions that no independent calculation can ever be developed:

| Function | Reason no independent X is claimed here |
|---|---|
| `uniform_open` | The specified raw-word mantissa mapping has no retained external API result; an exact integer O reference is stronger than an approximate float mirror. |
| `mc_summary` | The crate's exact interval-rank and tie rules are not a saved external package result; NumPy moments alone would not validate all six fields. |
| `monte_carlo_fixed` | No external run with the same model, raw-word consumption and all interval fields is retained. Analytic bounds and the fresh high-precision trace are O/P evidence. |
| `monte_carlo_adaptive` | No external implementation of the stated batch/stopping/tolerance policy is retained. Repeating the same policy in NumPy alone is not an independent algorithm. |
| `mixed_derivatives` | No retained independent X covers every third-order mixed partial; complex step validates first derivatives only. |
| `uncertainty_budget` | No retained external whole-budget run checks every field and validation rule. Independently checked component functions do not constitute a whole-budget X result. |
| `monte_carlo_fixed_correlated` | Its generator-time NumPy statistical comparison is not a saved per-field X trace, and an external RNG would consume a different sequence. |

### Remaining work within the repository

Keep D3.1 and D6.1 through D6.5 open for the exact gaps above. Finish their matrices and
binding/member prose, examples and links, then repeat the relevant language tests. D7.3
remains no as a full O/X/P claim; either retain the explicit seven limitations or add genuinely
independent retained routes with precision/field coverage. Upstream inventory and any new
mutation campaign require a separately authorized task. The factory must run `tools/gate.sh`
and observe exit 0 and final line `GATE GREEN`; this session does not claim that result.

Focused validation of these repairs:

- `cargo test --offline --locked -j 2 --test sverif`: 40 passed, 0 failed, 0 ignored;
  test execution 0.16 seconds.
- `cargo test --offline --locked -j 2 --lib summary::` and the same command with
  `--no-default-features`: seven tests pass in each mode.
- Integration targets `summary`, `type_a`, `mc_multivariate`, `gum_validation`,
  `monte_carlo`, `mc_correlated`, `mutants_1_monte_carlo`, `mutants_3_student_t_summary`
  and `mutants_6_jet_summary`: 35 tests pass. These are ordinary regression suites,
  not new mutation campaigns.
- `cargo test --offline --locked -j 2 --doc -- --skip comparison::score_class`:
  99 examples pass; the withdrawn function is excluded.
- `cargo clippy --offline --locked -j 2 --lib --tests -- -D warnings` passes.
- `check_fixtures.py`, `data_manifest.py --self-test`, `fresh_points.py --check-duplicates`,
  `lint/check_fn_docs.py`, `check_user_text.py`, `bibliography.py --check`,
  `check_exact_numbers.py`, `check_pages.py`, generator checks for C, keep symbols,
  MATLAB and number forms, changed-Python Ruff, and `cargo fmt --all --check` pass.

The `mw-test tests/sverif.rs` wrapper selected no Rust tests and supplied pytest's
unsupported `--collect-only` to Cargo. The named Cargo tests above are the replacement
focused checks; this wrapper failure is not counted as passing evidence.

## Continuation repair evidence

The current finding ledger also retains every individually named historical no/SKIPPED
statement; `followups_cover_every_reported_statement` fails on the inherited ledger's
omission of D3.3. The historical audit verdicts above are unchanged.

- `finite_argument_matrix_both_types` independently applies the public domain predicates
  to each deterministic replay argument with signed zero, negative one, both signs of
  the smallest subnormal and minimum normal, and both signs of the largest finite value.
  Dependent-argument checks and summary rank restrictions retain their specified field.
- That matrix exposed a numerical defect: reciprocal terms in Welch's denominator can
  overflow for positive subnormal degrees of freedom, yielding zero effective degrees
  and a misleading downstream budget input error. The one-term identity must instead
  return its input degree. `tests/welch.rs::subnormal_degrees_do_not_overflow_reciprocal`
  failed bitwise before the repair. Rust and Go now rescale an overflowing denominator
  by the minimum finite input degree; ordinary denominator evaluation is unchanged.
  `go/welch_test.go::TestSubnormalEffectiveDegrees` also failed before its corresponding
  repair. `capi/tests/sverif.rs::subnormal_degrees_cross_c_boundary` checks both precisions
  through the C ABI, with no fixture or tolerance change.
- `finite_distribution_matrix_both_types` supplies the finite extreme categories separately
  for each active field of all five distributions, checking named validation errors.
- `buffer_capacity_matrix_both_types` tests exact-sized output buffers at zero, required
  length and one longer, and minimum-sized correlated scratch at zero, one short, exact
  and one longer. It covers derivatives, budget, contributions, output matrices, scalar
  Monte Carlo, multivariate summary and empirical coverage. Oversized scratch is accepted
  only where the API says it is; oversized exact outputs are rejected.
- `public_members_link_contracts_and_examples` failed before the member documentation
  repair. Every audited Rust record field, enum variant/field, trait method and constant
  now has a local link to its enclosing units/domain/citation/precision contract and an
  attached compiling access example. These links deliberately preserve existing read
  metadata; no new source or locator is claimed.

Still implementable: the complete finite stochastic/multivariate cross-product and
binding-local documentation/examples (B1/B2). The Rust member repair does not close
those binding findings. No source page or mutation campaign was requested or run.
The factory must execute the full gate; no GATE GREEN result is claimed here.

Focused validation of the continuation repairs:

- Rust workspace library/integration tests and the core no-default-features library/integration
  tests pass (`cargo test --offline --locked -j 2 --workspace --lib --tests` and the core
  `--no-default-features --lib --tests` run; withdrawn score_class is excluded).
- The current focused sverif suite passes 46 tests with no ignored tests, and Welch passes
  seven, in both std and no_std modes. The C-boundary regression passes in both precisions.
- All Go packages pass `go test -p 2 ./... -count=1`.
- Workspace Clippy with all targets and `-D warnings` passes after splitting the buffer
  matrix helpers; no lint exception or baseline increase was added.
- Fixture integrity, number forms, bibliography, exact-number, user-text, member-doc and
  generated C/keep/MATLAB checks pass. The full gate remains reserved for the factory.

The final rustdoc run passes 196 examples (one withdrawn example excluded); duplicate
Float-constant examples were removed while keeping their original attached examples.


## Retained finding continuation: finite MC paths and numerical binding metadata

Historical verdicts above are unchanged; no new grade is assigned.

- `finite_distribution_matrix_both_types` now propagates every retained finite sampling-field
  probe through `sample`, fixed MC and adaptive MC in both precisions. The adaptive probe
  provides exactly one batch, so valid parameters reach sampling before capacity exhaustion.
  It accepts the declared arithmetic/rejection/capacity outcomes and rejects an unexpected
  InvalidInput field. It does not claim an independent numerical value for each extreme draw.
- `finite_stochastic_probabilities_both_types` applies signed zeros, negative and positive
  subnormals, minimum normal and maximum finite values to the probability on fixed, adaptive,
  correlated and multivariate coverage paths. It distinguishes an invalid probability from
  a valid probability whose empirical rank is unavailable. It also checks digit limits in
  both precisions. These tests extend per-argument traversal, not simultaneous-invalid Cartesian
  enumeration. The existing multivariate field and buffer matrices remain active.
- `c_binding_items_link_core_contracts` was run before the generator repair and failed on
  missing local contract metadata. `tools/gen_capi.py` now attaches units/domain/validation/
  mutation links and existing citation/precision prose separately to all 86 audited C numerical
  declarations. Its generated `capi/tests/sverif_contracts.c` gives each a C99 declaration-access
  example; the test compiles it with strict warnings. This is declaration evidence, not an
  assertion of a value-producing runtime example for each item. The MATLAB generator was rerun.
- `tools/sverif/binding_contracts.py` writes per-callable ctypes docstrings and TypeScript
  comments from the same existing core metadata. Wrapper mutation/copy links are separate.
  `binding_metadata_is_generated_and_attached` checks the 43 audited names, attachment in
  the ctypes factory, and generator freshness. Repository-dependent checks return early
  with an explicit message when their folder is absent from the packaged crate.

Still open within this repository: Go item-local metadata, binding utility/constant/member
contracts and dedicated value-producing examples across those surfaces. Follow-up work must
map each audited item in the historical binding inventory to its own contract and executable
example, including callbacks and buffers, and run the corresponding language tests. The new
numerical contract links and access examples do not close those separate D6 requirements.
No source text was fetched, mutation campaign run, new grade assigned or gate result invented.

Focused validation for this continuation:

- `cargo test --offline --locked -j 2 --test sverif` and the same target with
  `--no-default-features`: 49 passed in each mode, none ignored.
- `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings`: passed.
- Direct pytest of `python/tests/test_part1.py`, `python/tests/test_part2.py` and
  `python/tests/test_example.py` against the release C library: 103 passed in 1.05 seconds.
- Strict TypeScript declaration checking (`tsc --noEmit --strict --module nodenext
  --target ES2020 wasm/js/gum.d.ts`) and the C ABI subnormal-degree regression pass.
- C, keep-symbol, MATLAB, number-form and wrapper-metadata generator checks pass.
  Fixture integrity, bibliography, exact-number, user-page/text and lint checks pass;
  changed Python files pass Ruff check/format, and Rust formatting passes.
- `mw-test` dispatched both Rust and Python selections to incompatible Cargo arguments;
  those wrapper failures are not passes. The direct focused commands above replace them.
- The complete gate was not run, as required by the current session instructions.


## Binding contracts and executable examples continuation

No historical verdict or grade is changed. See the D6 continuation in `followups.md`.
The original Go declarations now attach their own core-contract/citation/precision/example
links. General Go math evaluates transcendental operations in float64 before converting
to T; these docs do not substitute Rust libm's bit-identity promise. The C generator now
also documents constants, records/fields, callback typedefs and version/error utilities.
TypeScript helpers/types and ctypes classes have local contracts as well.

Two negative witnesses precede those repairs: `TestSverifItemContracts` failed on the
inherited Go declarations; `binding_helpers_have_local_contracts` failed on `RM_GUM_OK`.
`binding_examples_cover_original_exports` maps all 43 original calls to value-producing
examples in all four languages. C/ctypes examples include callbacks and output buffers;
JS examples check copied input arrays and every original result record. Both precisions
are executed, including fixed, adaptive, correlated and multivariate MC paths. These
examples demonstrate API usage and assertions; they are not independent numerical oracles.
The historical expanded Perl/MATLAB/Excel/XLL inventory still needs its own item audit;
no claim that this continuation closes that separate remainder is made.


Focused validation for the binding-examples continuation:

- `cargo test --offline --locked -j 2 --test sverif`: 51 passed, none failed/ignored;
  the same target with `--no-default-features` also passes 51 tests.
- `cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` passes.
- `go test -p 2 -tags ricemath_capi ./... -count=1`, tagged `go vet`,
  `gofumpt -l` and `goimports -l` pass (formatters print no paths).
- Strict C99 compilation with conversion/shadow/format warnings and GCC analyzer passes;
  `target/sverif-runtime` reports 43 calls in each precision with callbacks and buffers.
- `PYTHONPATH=python python3 python/examples/sverif_examples.py` and
  `node wasm/tests/sverif_examples.mjs` each pass 43 calls per precision.
- TypeScript strict declaration checking, generated C/keep/MATLAB/number-form/binding
  metadata checks, fixture integrity, bibliography, exact-number, user-text/page checks,
  Python lint/format and Rust formatting pass. No fixture was changed.
- `mw-test tests/sverif.rs` still dispatches unsupported pytest options to Cargo;
  direct focused Cargo commands above replace that failed wrapper invocation.
- The full gate is reserved for the factory and is not claimed as passing here.

Continuation still needed: audit the historical expanded Perl/MATLAB/Excel/XLL D6 inventory
one item at a time, attach any missing unit/domain/mutation/error/citation/precision contracts,
provide executable examples for missing public items and fields, and run the corresponding
language tests. Keep upstream-source, independent-X and forbidden mutation/runtime limitations
explicit. This continuation has not fabricated evidence for that remaining repository work.
