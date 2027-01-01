# Independent-check finding dispositions

This ledger supersedes the old four proposed work packets. It does not change the audit's
acceptance statements or assign a grade. `repaired` names the exact gap closed; a partial
repair leaves the stated remainder open. Tests are in `tests/sverif.rs` unless qualified.
No source page was fetched and no mutation campaign was run.

| Finding | Disposition and proof or remaining requirement |
|---|---|
| F1 | repaired in part: the numerical defect, deterministic/distribution/multivariate finite witnesses, capacities and Rust member links/examples are covered by the named tests below. The finite MC paths are now covered; the remaining D6 helper/Go/example gaps are implementable repository work and remain open; see `docs/sverif/report.md`, Continuation repair evidence. |
| D1.27 | unavailable: pinned upstream API inventories, JCGM source texts and the papers named in `docs/sverif/report.md` are not supplied. The task forbids fetching pages. A package import is not a source read; no locator is invented. |
| D3.1 | repaired in part: `finite_argument_matrix_both_types` covers every deterministic replay argument with signed zeros, negatives, subnormals, minimum normal and maximum finite values; `finite_distribution_matrix_both_types` covers every active sampling field; `finite_multivariate_matrix_both_types` covers trials, centers and covariance entries; `buffer_capacity_matrix_both_types` covers adjacent capacities. `check_distribution_mc_paths` now sends each finite sampling-field probe through fixed and adaptive Monte Carlo (one bounded batch). `finite_stochastic_probabilities_both_types` checks finite probability categories on fixed, adaptive, correlated and multivariate region paths and both digit boundaries. This repairs the retained finite per-argument traversal gap; no Cartesian product of simultaneous invalid arguments is claimed. |
| D3.2 | repaired: `summary::count_guard_tests::oversized_count_without_large_buffers` checks the shared conversion limit without allocating a large buffer; `buffer_capacity_matrix_both_types` checks zero, exact and adjacent output/scratch lengths, with exact-size versus minimum-size behavior kept distinct. |
| D3.4 | repaired: `correlation_signed_zero_both_types` accepts mirrored +0/-0 off-diagonal entries and matches the independent-input answer in f32/f64. The test is active. |
| D3.22 | repaired count-limit gap: `cargo test --offline --locked -j 2 --lib oversized_count_without_large_buffers` exercises the same private checked conversion used by Type A observations, scalar summaries and multivariate trial counts. No numerical formula changed. |
| D6.1 | repaired Rust member links in part: `public_members_link_contracts_and_examples` requires each audited member to link its enclosing units/domain contract. repaired numerical C/ctypes/TypeScript links: `c_binding_items_link_core_contracts` and `binding_metadata_is_generated_and_attached` cover all 43 audited numerical names. Remaining: Go and binding helper/constant/member unit contracts (`B2`). |
| D6.2 | repaired Rust member contract links in part: `public_members_link_contracts_and_examples` checks attached links, and function validation/mutation contracts remain explicit. repaired numerical C/ctypes/TypeScript core links and wrapper mutation links, checked by the two binding metadata tests. Remaining: Go and utility/member domain and mutation contracts (`B2`). |
| D6.3 | repaired Rust member citation links in part: each audited member links its enclosing source/locator/read metadata, tested by `public_members_link_contracts_and_examples`. repaired numerical C/ctypes/TypeScript metadata through `tools/gen_capi.py` and `tools/sverif/binding_contracts.py --check`. Remaining: Go and binding utilities/members (`B1`). Metadata is copied from existing core docs; no new source was read or locator invented. |
| D6.4 | repaired Rust member precision links in part: `public_members_link_contracts_and_examples` checks the local contract blocks, which link the enclosing calculation policy. repaired numerical C/ctypes/TypeScript calculation-policy text copied from core docs; wrapper links state copying behavior. Remaining: Go calculation policy and utility/member coverage (`B1`). |
| D6.5 | repaired Rust member examples in part: `public_members_link_contracts_and_examples` checks attached examples and `cargo test --offline --locked -j 2 --doc -- --skip comparison::score_class` compiles them. repaired C declaration-access examples: `capi/tests/sverif_contracts.c` compiles all 86 audited numerical declarations inside `c_binding_items_link_core_contracts`. Callable-access examples are attached to ctypes/TypeScript items. Remaining: dedicated value-producing binding examples and callback/buffer/utility/member examples (`B1`); declaration access alone does not prove these runtime contracts. |
| D7.1 | repaired integrity gap: `python3 -I tools/oracle/data_manifest.py --check` covers 20 existing generated data files, 11 generator sources and the digest writer. `tools/check_fixtures.py` enforces it in the existing gate step. `additional_data_digest_detects_edits` proves edited bytes, unlisted tables and changed generator sources are rejected. No expected value or tolerance changed. |
| D7.3 | repaired stale count: `fresh_replay_covers_every_numerical_export`, `fresh_points_f32/f64`, `fresh_stochastic_f32/f64` and `fresh_multivariate_f32/f64` establish all 43 original exports. `python3 -I tools/sverif/fresh_points.py --check-duplicates` passes for its deterministic inventory. remaining: seven independent X absences, each explained in the final table of `docs/sverif/report.md`; stochastic duplicate-trace coverage is not claimed. |
| D7.4 | repaired on the inherited base: no sverif test is ignored. `nonfinite_reference_is_rejected` remains active; the new tests assert error fields and count-guard reasons. |
| D7.5 | repaired accounting on the inherited base: `failure_modes_map_to_killing_tests` retains the named counterexamples and historical mutant evidence. A new mutation run is forbidden by this task; none is claimed. |
| D7.7 | remaining current-head validation: the factory must run `tools/gate.sh` and observe exit 0 with final line `GATE GREEN`. The current packet explicitly forbids the whole gate in this session; focused checks are recorded in the worker note. This is not evidence that the gate has passed on this head. |
| Historical XLL runtime SKIPPED | unavailable in this verification: Rust replay cannot establish Excel runtime assertions. The old runtime restriction is recorded in `docs/sverif/report.md`; no runtime evidence is invented. |
| F2, F3, F4 | repaired on the inherited base, as recorded in `docs/sverif/report.md`. No new production regression was demonstrated. `nonfinite_reference_is_rejected` and the active replay tests preserve their available local evidence; historical gate results are not current-head results. |

| D3.3 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: missing_conjuncts_both_types (combine c and u NaN gives c; welch c/u/nu gives c then u; trapezoidal p before beta; gum_validation gives y); dual: errors_and_validation_order; multivariate: boundaries_and_validation_order; welch: input_checks_precede_arithmetic; mutants_4_combine_coverage: budget_reports_probability_before_correlation_degrees_error; S: distribution_parameter_order_both_types (mean, standard_deviation, lower, upper, mode, scale, degrees_of_freedom, two invalid fields at once); S: missing_conjuncts_both_types (type_b_trapezoidal(0, 2) named beta; type_b_curvilinear_trapezoidal(0, 1) named d). Historical verdict retained for the independent recheck. |
| D3.5 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: boundaries_both_types (covariance with 1 + EPSILON gives exactly 0); S: boundaries_both_types (covariance off-diagonal 2 gives NoValue); S: boundaries_both_types (two MAX terms give NoValue). Historical verdict retained for the independent recheck. |
| D3.6 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: boundaries_both_types (u = MIN_POSITIVE gives MIN_POSITIVE); S: target_rounding_changes_contract_boundary (subnormal); combine: no_overflow_and_f32_agrees; welch: scaled_form_avoids_fourth_power_overflow; S: boundaries_both_types (welch with u = MIN_POSITIVE gives nu). Historical verdict retained for the independent recheck. |
| D3.8 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: edges_f32/f64 (0, -1, NaN, inf named nu for cdf and quantile); S: boundaries_both_types (student_t_cdf(+-inf, 1) gives 1 and 0 bit for bit); S: edges_f32/f64; S: boundaries_both_types (t before nu); S: edges_f32/f64 (0, 1, NaN named p); mutants_3_student_t_summary: quantile_overflow_reports_no_value. Historical verdict retained for the independent recheck. |
| D3.10 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: boundaries_both_types (0, -0, -1, NaN, -inf named nu); S: missing_conjuncts_both_types (NaN c named c; NaN u named u); S: boundaries_both_types (c = 0 gives NoValue); S: boundaries_both_types (nu = inf gives inf); S: edges_f32/f64; S: boundaries_both_types (relative uncertainty MIN_POSITIVE gives NoValue). Historical verdict retained for the independent recheck. |
| D3.11 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: derivative_and_mc_boundaries (empty, NaN, +-inf named x; f64); S: derivative_and_mc_boundaries (work named work; f64); dual: errors_and_validation_order; S: derivative_and_mc_boundaries (i, j; f64); S: derivative_and_mc_boundaries (x = MAX gives NoValue; f64); S: derivative_and_mc_boundaries (exact reason text; f64). Historical verdict retained for the independent recheck. |
| D3.12 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: mutants_4_combine_coverage: budget_reports_probability_before_correlation_degrees_error; budget: properties_f64/f32. Historical verdict retained for the independent recheck. |
| D3.13 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: distribution_parameter_order_both_types; S: distribution_parameter_order_both_types (degenerate_distributions, nu 0.5, 1, 2); S: distribution_parameter_order_both_types; mutants_4_combine_coverage: triangular_upper_mode_is_valid_and_consumes_one_word; S: distribution_parameter_order_both_types (named upper); sampling: invalid_bounds; sampling: gamma_rejection_limit. Historical verdict retained for the independent recheck. |
| D3.14 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: boundaries_both_types; sampling: uniform_endpoints_exact; S: boundaries_both_types (step - 1, step, step + 1 for each mantissa size). Historical verdict retained for the independent recheck. |
| D3.15 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: summary: route_p_f64/f32; S: missing_conjuncts_both_types (one value named values); mutants_3_student_t_summary: empirical_rank_zero_is_rejected; S: missing_conjuncts_both_types (0, 1, NaN named p); S: summary_adjacent_ranks_and_ties (shortest_low = 0; f64); S: summary_adjacent_ranks_and_ties (p = 0.3125, 0.4375 and their neighbors; f64). Historical verdict retained for the independent recheck. |
| D3.16 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: mc_digit_and_model_boundaries (x of length 0 named x; f64); mutants_1_monte_carlo: invalid_probabilities_fail_before_evaluating_model; S: mc_digit_and_model_boundaries (0, 16 named significant_digits; 1, 15 accepted; f64); S: mc_digit_and_model_boundaries (mean MAX gives NoValue; f64); S: missing_conjuncts_both_types (20000-value buffer, 15 digits); mutants_1_monte_carlo: adaptive_batch_size_and_capacity_boundaries. Historical verdict retained for the independent recheck. |
| D3.17 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: adaptive_adjacent_probability_batches (p = 0.99, 0.995 and one representable value on each side; f64); S: adaptive_adjacent_probability_batches: each case states "both" (PLAN c*10000 equals ceil(max(10000, 100/(1-p)))) or "PLAN" (only the PLAN rule gives the batch). Below and at 0.99 and 0.995: both; one step above each: PLAN (20000 and 30000 against shorthand 10001 and 20001); mutants_3_student_t_summary: decimal_exponents_with_multiple_digits; mutants_1_monte_carlo: adaptive_accepts_exactly_reached_tolerance. Historical verdict retained for the independent recheck. |
| D3.18 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: missing_conjuncts_both_types (length 0, 1 named values; 2 accepted); S: missing_conjuncts_both_types (NaN named values); type_a: generated_f64/f32; S: missing_conjuncts_both_types (lengths 2 and 1 named y); S: missing_conjuncts_both_types (covariance of means 0; correlation NoValue); mutants_3_student_t_summary: exactly_one_constant_observation_series; S: missing_conjuncts_both_types (beta 0, 1, -EPSILON, 1 + EPSILON, NaN; d 0, a, outside; zero width with invalid beta/d). Historical verdict retained for the independent recheck. |
| D3.19 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: missing_conjuncts_both_types (unequal c/u lengths named u; short out named out); contributions: generated_f64/f32; S: missing_conjuncts_both_types (named x); S: missing_conjuncts_both_types; contributions: generated_f64/f32. Historical verdict retained for the independent recheck. |
| D3.20 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: missing_conjuncts_both_types (0, 1 accepted; -EPSILON, 1 + EPSILON named beta); S: missing_conjuncts_both_types (0, 1, NaN named p); S: missing_conjuncts_both_types (-1 named k; inf gives 1); coverage_shapes: generated_rows_and_route_p_both_types. Historical verdict retained for the independent recheck. |
| D3.21 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: missing_conjuncts_both_types (0, 101 named m; 1, 100 accepted); coverage_region: boundaries; S: missing_conjuncts_both_types (p 0, 1, NaN; k -1); S: missing_conjuncts_both_types (m = 1 and 100); coverage_region: boundaries, m1_equals_normal_factor, m2_closed_form. Historical verdict retained for the independent recheck. |
| D3.23 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: mutants_1_monte_carlo: correlated_zero_variance_and_work_boundary; mc_correlated: rows_f64/f32. Historical verdict retained for the independent recheck. |
| D3.24 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: missing_conjuncts_both_types (low = inf named low; high < low named high); S: missing_conjuncts_both_types (-0.5 named u_expanded); S: missing_conjuncts_both_types (0 named u_mc); S: missing_conjuncts_both_types (0, 7 named; 1, 6 accepted); gum_validation: replay_and_properties. Historical verdict retained for the independent recheck. |
| D3.25 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: target_rounding_changes_contract_boundary (normal_quantile p, Type B width, subnormal combine). Historical verdict retained for the independent recheck. |
| D3.26 | repaired evidence mapping: `docs/sverif/report.md`, D3 conjunct map: S: missing_conjuncts_both_types (normal_quantile(0) displays "invalid input p: "); S: missing_conjuncts_both_types (two MAX terms display "no value: "); S: missing_conjuncts_both_types (exhausted adaptive buffer displays "no convergence: "); S: missing_conjuncts_both_types (as_error takes &dyn core::error::Error). Historical verdict retained for the independent recheck. |

## D6 binding continuation proof

repaired: the original audited Go surface now has item-local generated contract,
citation, precision and executable-example links. `go/sverif_contracts_test.go::TestSverifItemContracts`
failed on the missing metadata before the repair. `Example_sverifNumerical` executes all
43 numerical functions in both precisions; `Example_sverifHelpers` exercises Scalar through
Plain, Dual and Jet, constructors/tags, models, random sources, version and error types.
The cgo declarations link their core contracts and existing `TestFixtureAgreementF64/F32`
and `TestCallbackPanics`, which cover their 17-function surface and callback failures.
Go's precision text explicitly describes Go math rather than promising Rust libm identity.

repaired: each C status/tag/mask/capacity constant, record (including nested fields),
callback typedef and version/error utility has an attached unit/domain/mutation/error,
citation and precision contract. Each original TypeScript helper/type has its own attached
contract covering nested fields. ctypes distributions, enum and exception/detail classes
have local docstrings describing units, ranges, lifetimes and precision.
`tests/sverif.rs::binding_helpers_have_local_contracts` failed on `RM_GUM_OK` before the
repair and now passes. `binding_examples_cover_original_exports` rejects a missing
value-producing example on any original numerical call in C, Go, ctypes or JavaScript.

repaired: declaration-access examples are supplemented by `capi/tests/sverif_runtime.c`,
`python/examples/sverif_examples.py` and `wasm/tests/sverif_examples.mjs`. Each executes all
43 original numerical calls in both precisions, including adaptive MC and output buffers.
C and ctypes demonstrate caller-provided model/Taylor/random callbacks; JavaScript uses
its declared built-in models and checks copied inputs and all original result records.
These are contract/examples, not a new independent oracle route. The new gate part
`tools/gate.d/19-sverif-examples.sh` executes them; ordinary Go tests execute Go examples.

D6.1 through D6.5 have the preceding repair proof for the retained C/Go/ctypes/TypeScript
surfaces. The historical report's expanded Perl/MATLAB/Excel/XLL inventory is not certified
by these tests: item-local contracts and executable examples for every additional surface
remain to be audited. This remainder is implementable repository work, not unavailable
external input; it remains open rather than receiving an invented blanket pass.
D1.27, independent X limitations, forbidden mutation campaigns and Excel-runtime limits
retain their stated reasons. The full gate must run on this head in the factory;
no current-head gate pass is asserted.

## Author post-check repairs

repaired: the contract generator checks that parsed docstrings have AST end positions
before computing replacement offsets. `pyright tools/sverif/binding_contracts.py`
reproduced both optional-operand errors before the change and now reports zero errors.
`python3 -I tools/sverif/binding_contracts.py --check` confirms unchanged generated bytes.

repaired: the three scalar Monte Carlo callbacks in `python/examples/sverif_examples.py`
use `operator.itemgetter(0)`. `refurb python/examples/sverif_examples.py` reproduced
three FURB118 findings before the change and now passes. Running
`PYTHONPATH=python python3 python/examples/sverif_examples.py` still executes all
43 original calls in both precisions, including callbacks, output buffers and error detail.

repaired: the binding-contract generator checks each AST end position with a separate
assertion. Ruff PT018 rejected the compound assertion before this repair.
`ruff check --config tools/lint/ruff-baseline.toml tools tests` and
`python3 -I tools/lint/check_lints.py` check the repair without a lint exception;
`python3 -I tools/sverif/binding_contracts.py --check` checks generated bytes.

## Binding-example gate dependency repair

repaired: the binding-example gate part used the native static/shared libraries and a
staged WebAssembly module before the later language gate steps built them. On a clean
build this stopped at the C link with a missing static library. The part now builds both
library packages offline with the gate's two-job limit before running any example.
ctypes receives the freshly built shared-library path explicitly; Node reads the module
from Cargo's build output, without depending on the later staging copy.
`tests/sverif.rs::binding_example_gate_builds_dependencies_before_use` failed before the
repair and checks the dependency order and artifact paths. The focused command
`bash -euo pipefail -c 'J="-j 2"; step() { printf "\n== %s\n" "$*"; }; . tools/gate.d/19-sverif-examples.sh'`
builds and runs the C, ctypes and JavaScript examples. The full gate remains reserved for
the factory; this repair does not assert a current-head full-gate pass or a grade.

Focused repair validation: the isolated gate part exited 0 after building initially absent
native and WebAssembly artifacts; C, ctypes and JavaScript each reported 43 calls per
precision. `cargo test --offline --locked -j 2 --test sverif` passed all 52 tests, none
ignored, including both finding-ledger completeness checks and the new ordering test.
`cargo clippy --offline --locked -j 2 --test sverif -- -D warnings` passed. Generated
C/keep-symbol/MATLAB/binding-contract checks, fixture integrity, bibliography, parts,
page/text rules, exact-number checks and the lint baseline check passed unchanged.
The same focused target with `--no-default-features` also passed all 52 tests, none
ignored. Rust formatting and whitespace checks passed.
