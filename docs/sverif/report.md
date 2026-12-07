# SVERIF revision 2 recheck

Date: 2026-12-06. Base: `392a32dd900a24a0b667eb611149f16cf854ae99`.
This supersedes the earlier report. `yes` means the named evidence establishes the statement;
`no` means its full acceptance condition is not established, not necessarily a production defect.
`SKIPPED` means a required source or tool remains unavailable. No numerical production defect
was demonstrated. The overall grade remains B because verification findings remain open.

<<<<<<< HEAD
## Fresh stochastic and multivariate replay follow-up

The retained `tests/sverif.rs` dispatch now covers 17 of the 43 numerical exports.
`fresh_stochastic_f32/f64` checks exact raw-word uniform mappings (endpoints, discarded-bit
boundaries and seeded words), all four direct distribution transforms, and Student-t empirical
CDF ranks at four thresholds for nu=0.75, 1.5 and 7.5. The Student-t bound is seven binomial
standard deviations plus one count, derived from Var(1[X<=x])=p(1-p), not fitted to outputs.
Fixed independent and correlated Monte Carlo replay compares all six summary fields to 60-digit
mpmath expectations from fresh seeds. Correlated cases include positive and negative covariance,
a zero-variance input and a constant model output. Adaptive replay uses a 10,000-word cycle:
identical batches establish the exact earliest stop, trial/batch counts, tolerance, final summary,
and untouched buffer tail. A separate seeded adaptive run checks analytic moments, DKW interval bounds
and nonconvergence at 15 digits. Every new comparison rejects nonfinite actual/reference values.

`fresh_multivariate_f32/f64` checks every output covariance/correlation entry, every empirical
estimate/covariance entry, and first, central and last empirical region ranks in dimensions 1–3.
Region oracles use an inverse quadratic form, independently of the crate's Cholesky algorithm.
New TSV rows hold vectors of expected fields and their per-field scales; zero scale requests exact bits.
All new values are generated with `tools/sverif/fresh_points.py --replay-only` (mpmath 1.4.1,
60 digits); this mode preserves the existing scalar rows and does not import derivative packages.
No crate output is used to construct expectations. Original fixtures and production code are unchanged.

F1 remains open. The inventory regression remains ignored and explicitly names these 26 remaining
exports: `combined_standard_uncertainty`, `combined_standard_uncertainty_correlated`, `combined_standard_uncertainty_covariance`, `effective_degrees_of_freedom`, `mc_summary`, `sensitivity_coefficients`, `mixed_derivatives`, `coverage_factor_trapezoidal`, `coverage_probability_trapezoidal`, `coverage_factor_arcsine`, `type_b_rectangular`, `type_b_triangular`, `type_b_arcsine`, `type_b_trapezoidal`, `type_b_curvilinear_trapezoidal`, `relative_uncertainty_power_model`, `type_a_covariance_of_means`, `type_a_correlation`, `coverage_region_probability`, `coverage_region_factor`, `uncertainty_contributions`, `contribution_shares`, `type_a_evaluation`, `gum_validation`, `second_order_standard_uncertainty`, `uncertainty_budget`. The pre-existing unused general-generator rows do not count as retained replay.
F3 remains open for the older scalar comparator; the new checks do not silently accept nonfinite values.

## Earlier recheck commands and evidence
=======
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

Remaining fresh names (7): `uniform_open`, `sample`, `monte_carlo_fixed`,
`monte_carlo_adaptive`, `monte_carlo_fixed_correlated`, `mc_multivariate_summary`,
`mc_coverage_region_factor`. D2.10, D2.12, D2.19 and D2.20 therefore remain open.
F1 remains open for these and the other outstanding audit/boundary findings.

Validation of this update is recorded below after the final gate run.
Earlier command observations below describe the preceding recheck, not this update.

## Commands and evidence
>>>>>>> origin/dev-001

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
| D1.22 | no | F1: module callers compile, but a complete shared-type/constant inventory and foreign Float implementation rejection proof are still absent |
| D1.23 | no | F1: module callers compile, but a complete shared-type/constant inventory and foreign Float implementation rejection proof are still absent |
| D1.24 | no | F1: module callers compile, but a complete shared-type/constant inventory and foreign Float implementation rejection proof are still absent |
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
<<<<<<< HEAD
| D2.9 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.10 | yes | tests/sverif.rs fresh_stochastic_f32/f64: exact word mappings, direct transforms and independent Student-t CDF rank bounds |
| D2.11 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.12 | yes | tests/sverif.rs fresh_stochastic_f32/f64: all fixed/adaptive summary fields, exact adaptive stop/count/tolerance and untouched tail |
| D2.13 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.14 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.15 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.16 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.17 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.18 | yes | tests/sverif.rs fresh_stochastic_f32/f64: seeded correlated MC with positive/negative covariance and singular/constant cases |
| D2.19 | yes | tests/sverif.rs fresh_multivariate_f32/f64: every output covariance and correlation entry for dimensions 1–3 |
| D2.20 | yes | tests/sverif.rs fresh_multivariate_f32/f64: every empirical mean/covariance field and inverse-quadratic first/central/last region ranks |
| D2.21 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
=======
| D2.9 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all five budget scalars and every sensitivity output; complete field sets checked |
| D2.10 | no | F1: fresh replay still missing for uniform_open and sample; existing fixture/statistical routes are not fresh evidence |
| D2.11 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all six scalar-summary fields and the sorted output buffer; complete field sets checked |
| D2.12 | no | F1: fresh replay still missing for monte_carlo_fixed and monte_carlo_adaptive; existing fixture/statistical routes are not fresh evidence |
| D2.13 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of returned norms and every contribution/share entry, and relative power-model uncertainty; complete field sets checked |
| D2.14 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all four Type A fields, covariance of means and correlation; complete field sets checked |
| D2.15 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of all five Type B bound functions; complete field sets checked |
| D2.16 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of both trapezoidal functions and the arcsine factor; complete field sets checked |
| D2.17 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of chi-square region factor and probability; complete field sets checked |
| D2.18 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of every entry of output covariance and correlation matrices; complete field sets checked |
| D2.19 | no | F1: fresh replay still missing for monte_carlo_fixed_correlated; existing fixture/statistical routes are not fresh evidence |
| D2.20 | no | F1: fresh replay still missing for mc_multivariate_summary and mc_coverage_region_factor; existing fixture/statistical routes are not fresh evidence |
| D2.21 | yes | tests/sverif.rs fresh_points_f64/f32: independent 60-digit fresh replay of both endpoint differences, delta and inclusive pass boolean; complete field sets checked |
>>>>>>> origin/dev-001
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
| D4.4 | no | F1: tests/second_order.rs route_p_both_types checks linear/product reduction; the general nonnegative third-derivative condition lacks a mapped assertion |
| D4.5 | yes | tests/welch.rs properties_f64/f32: scale, one term, infinite nu and bounds |
| D4.6 | yes | tests/normal.rs properties_f64/f32 and monotonic_both_types: centers, reflection and round trips |
| D4.7 | yes | tests/student_t.rs properties_f64/f32: reflection, Cauchy, nu=2, round trips and normal limit |
| D4.8 | no | F1: coverage properties prove nu monotonicity, inverse and U scaling; explicit p monotonicity/normal identity mapping remains |
| D4.9 | no | F1: relevant module tests pass, but not every identity named in this statement has a mapped assertion |
| D4.10 | no | F1: relevant module tests pass, but not every identity named in this statement has a mapped assertion |
| D4.11 | no | F1: relevant module tests pass, but not every identity named in this statement has a mapped assertion |
| D4.12 | no | F1: relevant module tests pass, but not every identity named in this statement has a mapped assertion |
| D4.13 | yes | tests/contributions.rs generated_f64/f32: shares sum, contribution norm and product/quotient sensitivities |
| D4.14 | yes | tests/type_a.rs generated_f64/f32: input bits, constant data, self/negated correlations and range |
| D4.15 | yes | tests/type_b.rs generated: endpoint identities and beta/d monotonicity for both types |
| D4.16 | yes | tests/coverage_shapes.rs generated_rows_and_route_p_both_types: monotonicity, support, rectangular limit and inverse |
| D4.17 | yes | tests/coverage_region.rs m1_equals_normal_factor, m2_closed_form, factor_and_probability_are_inverse, factor_rises_with_m_and_p (f64) |
| D4.18 | no | F1: tests/multivariate.rs proves symmetry, scalar reduction and unit diagonal; positive-scale correlation invariance lacks an assertion |
| D4.19 | yes | tests/mc_correlated.rs diagonal/seed property checks: equal-seed diagonal reduction; fixture replay covers singular handling |
| D4.20 | yes | tests/mc_multivariate.rs generated_f64/f32: scalar reduction, empirical monotonicity and q containment |
| D4.21 | no | F1: tests/gum_validation.rs proves flags and exact endpoints; common translation and endpoint-swap properties lack assertions |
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
| D7.2 | no | F3: nonfinite_reference_is_rejected fails because err > bound accepts NaN; new generator also emits an infinite oracle with nan scale; no tolerance changed |
| D7.3 | no | F1: fixture O/X/P module tests pass, but fresh replay now covers 36 functions; seven Monte Carlo-group exports remain without fresh replay |
| D7.4 | no | F1/F3: ignored regression reasons name open findings; SVERIF Type B negative-input check uses is_err rather than matching the declared class/field |
| D7.5 | no | F1: existing mutants_1 through mutants_4 suites pass; complete mutation-to-criterion map for every named failure mode remains absent |
| D7.6 | yes | SVERIF tests execute in 0.12 s (no_std 0.07 s); new regressions use one header or one retained row; diff contains no Petri or production change |
| D7.7 | no | F4: prescribed gate exits 1 at Octave test_pkg.m (2/3 passed): local TMPDIR puts the package output inside the checkout, which build_pkg rejects; GATE GREEN not reached |

SVERIF: B 2026-12-06 392a32dd900a24a0b667eb611149f16cf854ae99
