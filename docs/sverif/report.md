# SVERIF revision 2 recheck

Date: 2026-12-06. Base: `392a32dd900a24a0b667eb611149f16cf854ae99`.
This supersedes the earlier report. `yes` means the named evidence establishes the statement;
`no` means its full acceptance condition is not established, not necessarily a production defect.
`SKIPPED` means a required source or tool remains unavailable. No numerical production defect
was demonstrated. The overall grade remains B because verification findings remain open.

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

- F1 **open, grade B**: fresh-point coverage, remaining boundary/identity assertions,
  shared API contracts, documentation and validation audits are incomplete. The merged
  generator expands to 34 functions, while the retained Rust dispatcher/table cover eight.
  `fresh_replay_covers_every_numerical_export` is the ignored failing regression: it
  inventories 43 numerical C names and reports the 35 without a fresh dispatcher.
  Every earlier SKIPPED statement was reconsidered below. Available signatures, normal/t
  fresh checks and existing identities now have evidence; incomplete audits are `no`.
- F2 **closed**: the binding fix retains header-derived C replay of all 43 numerical
  exports in both precisions; version/error utilities have separate contract tests.
  `capi/tests/replay.rs` replays original and additional model/data cases. Workspace replay
  and error-contract tests pass. The D5 table retains the explicit wasm/Python budget-model
  limitation and the 17-function cgo surface; those limits are not hidden omissions.
- F3 **open, grade B**: the verification comparator can silently accept nonfinite reference
  values or scales because it only rejects `err > bound`. The ignored regression
  `nonfinite_reference_is_rejected` injects NaN into an existing row and fails with
  `F3: nonfinite reference column 2 was accepted`. A generator retry also emits a nan scale
  for a mathematically infinite result. This is a verification weakness, not evidence of
  a wrong core numerical value. Neither generator mathematics nor replay acceptance was fixed.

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
| D2.1 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.2 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.3 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.4 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.5 | no | F1: fresh Type B degrees-of-freedom passes; effective_degrees_of_freedom has no fresh dispatch and generates +inf with nan scale (F3) |
| D2.6 | yes | fresh_points_f64/f32 pass for the named normal/t/coverage functions; retained rows regenerated by the 60-digit oracle |
| D2.7 | yes | fresh_points_f64/f32 pass for the named normal/t/coverage functions; retained rows regenerated by the 60-digit oracle |
| D2.8 | yes | fresh_points_f64/f32 pass for the named normal/t/coverage functions; retained rows regenerated by the 60-digit oracle |
| D2.9 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.10 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.11 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.12 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.13 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.14 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.15 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.16 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.17 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.18 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.19 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.20 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
| D2.21 | no | F1: generator retry succeeds, but no retained fresh replay for this complete function group; existing fixtures alone do not prove fresh points |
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
| D7.3 | no | F1: fixture O/X/P module tests pass, but fresh replay covers eight functions; scipy is unavailable for fresh X, not replaced by core results |
| D7.4 | no | F1/F3: ignored regression reasons name open findings; SVERIF Type B negative-input check uses is_err rather than matching the declared class/field |
| D7.5 | no | F1: existing mutants_1 through mutants_4 suites pass; complete mutation-to-criterion map for every named failure mode remains absent |
| D7.6 | yes | SVERIF tests execute in 0.12 s (no_std 0.07 s); new regressions use one header or one retained row; diff contains no Petri or production change |
| D7.7 | no | F4: prescribed gate exits 1 at Octave test_pkg.m (2/3 passed): local TMPDIR puts the package output inside the checkout, which build_pkg rejects; GATE GREEN not reached |

SVERIF: B 2026-12-06 392a32dd900a24a0b667eb611149f16cf854ae99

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
| `src/budget.rs::Budget` | rustdoc `src/budget.rs:49`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/budget.rs::uncertainty_budget` | rustdoc `src/budget.rs:111`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/budget.rs::uncertainty_contributions` | rustdoc `src/budget.rs:174`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/budget.rs::contribution_shares` | rustdoc `src/budget.rs:196`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/budget.rs::relative_uncertainty_power_model` | rustdoc `src/budget.rs:242`; U:open U1; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::combined_standard_uncertainty` | rustdoc `src/combine.rs:126`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::combined_standard_uncertainty_correlated` | rustdoc `src/combine.rs:181`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::combined_standard_uncertainty_covariance` | rustdoc `src/combine.rs:253`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::output_covariance` | rustdoc `src/combine.rs:314`; U:open U1; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/combine.rs::output_correlation` | rustdoc `src/combine.rs:381`; U:open U1; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_factor_trapezoidal` | rustdoc `src/coverage.rs:73`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_probability_trapezoidal` | rustdoc `src/coverage.rs:114`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_factor_arcsine` | rustdoc `src/coverage.rs:152`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_factor` | rustdoc `src/coverage.rs:202`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::expanded_uncertainty` | rustdoc `src/coverage.rs:247`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_probability` | rustdoc `src/coverage.rs:286`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_region_probability` | rustdoc `src/coverage.rs:361`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/coverage.rs::coverage_region_factor` | rustdoc `src/coverage.rs:405`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/dual.rs::Dual` | rustdoc `src/dual.rs:45`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/dual.rs::sensitivity_coefficients` | rustdoc `src/dual.rs:209`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/error.rs::Error` | rustdoc `src/error.rs:14`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/float.rs::Float` | rustdoc `src/float.rs:21`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/jet.rs::Jet` | rustdoc `src/jet.rs:29`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/jet.rs::Derivatives` | rustdoc `src/jet.rs:183`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/jet.rs::mixed_derivatives` | rustdoc `src/jet.rs:237`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/lib.rs::VERSION` | rustdoc `src/lib.rs:83`; U:N/A version text; D:Cargo package version; M:N/A constant; E:N/A constant; C:open C1; F:open F1-D45; A:open A1 |
| `src/monte_carlo.rs::McResult` | rustdoc `src/monte_carlo.rs:67`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/monte_carlo.rs::monte_carlo_fixed` | rustdoc `src/monte_carlo.rs:139`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/monte_carlo.rs::monte_carlo_fixed_correlated` | rustdoc `src/monte_carlo.rs:226`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/monte_carlo.rs::monte_carlo_adaptive` | rustdoc `src/monte_carlo.rs:361`; U:open U1; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/normal.rs::normal_cdf` | rustdoc `src/normal.rs:67`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/normal.rs::normal_quantile` | rustdoc `src/normal.rs:106`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/sampling.rs::RandomSource` | rustdoc `src/sampling.rs:76`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/sampling.rs::Distribution` | rustdoc `src/sampling.rs:84`; U:rustdoc; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/sampling.rs::uniform_open` | rustdoc `src/sampling.rs:148`; U:open U1; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:N/A infallible; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/sampling.rs::sample` | rustdoc `src/sampling.rs:237`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/scalar.rs::Scalar` | rustdoc `src/scalar.rs:40`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/scalar.rs::Model` | rustdoc `src/scalar.rs:116`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/second_order.rs::second_order_standard_uncertainty` | rustdoc `src/second_order.rs:81`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/student_t.rs::student_t_cdf` | rustdoc `src/student_t.rs:213`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/student_t.rs::student_t_quantile` | rustdoc `src/student_t.rs:255`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::TypeA` | rustdoc `src/summary.rs:29`; U:rustdoc; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/summary.rs::type_a_evaluation` | rustdoc `src/summary.rs:53`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::type_a_covariance_of_means` | rustdoc `src/summary.rs:71`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::type_a_correlation` | rustdoc `src/summary.rs:91`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::McSummary` | rustdoc `src/summary.rs:142`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/summary.rs::mc_summary` | rustdoc `src/summary.rs:195`; U:rustdoc; D:rustdoc Usage/Errors; M:rustdoc writes/sorts buffers; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::GumValidation` | rustdoc `src/summary.rs:229`; U:open U1; D:open D1; M:public fields / trait signature; E:N/A record; open D1 for operations; C:open C1; F:open F1-D45; A:open A1 |
| `src/summary.rs::gum_validation` | rustdoc `src/summary.rs:259`; U:open U1; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::mc_multivariate_summary` | rustdoc `src/summary.rs:450`; U:open U1; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/summary.rs::mc_coverage_region_factor` | rustdoc `src/summary.rs:487`; U:rustdoc; D:rustdoc Usage/Errors; M:open B2 (buffer effects); E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::effective_degrees_of_freedom` | rustdoc `src/welch.rs:84`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_degrees_of_freedom` | rustdoc `src/welch.rs:154`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_rectangular` | rustdoc `src/welch.rs:175`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_triangular` | rustdoc `src/welch.rs:193`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_arcsine` | rustdoc `src/welch.rs:211`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_trapezoidal` | rustdoc `src/welch.rs:231`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |
| `src/welch.rs::type_b_curvilinear_trapezoidal` | rustdoc `src/welch.rs:256`; U:rustdoc; D:rustdoc Usage/Errors; M:signature; shared inputs only; E:rustdoc Errors; open E1; C:open C1; F:open F1-D45; A:rustdoc fenced example; cargo doctests |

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
| `src/float.rs::Float` members | `ZERO`, `ONE`, `TWO`, `HALF`, `PI`, `NAN`, `INFINITY`, `EPSILON`, `MAX`, `MIN_POSITIVE`, `MANTISSA_DIGITS`, `from_f64`, `to_f64`, `from_u32`, `abs`, `min`, `max`, `floor`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `sin`, `cos`, `powi`, `powf`, `erf`, `erfc`, `ln_gamma`, `is_nan`, `is_finite` |
| `src/jet.rs::Jet` members | `coefficients` |
| `src/jet.rs::Derivatives` members | `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`, `d_iii`, `d_iij`, `d_ijj`, `d_jjj` |
| `src/monte_carlo.rs::McResult` members | `summary`, `trials`, `batches`, `numerical_tolerance` |
| `src/sampling.rs::RandomSource` members | `next_u64` |
| `src/sampling.rs::Distribution` members | `Normal`, `mean`, `standard_deviation`, `Rectangular`, `lower`, `upper`, `Triangular`, `mode`, `Arcsine`, `StudentT`, `scale`, `degrees_of_freedom` |
| `src/scalar.rs::Scalar` members | `constant`, `value`, `sqrt`, `exp`, `ln`, `sin`, `cos`, `powi` |
| `src/scalar.rs::Model` members | `eval` |
| `src/summary.rs::TypeA` members | `mean`, `standard_deviation`, `standard_uncertainty`, `degrees_of_freedom` |
| `src/summary.rs::McSummary` members | `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high` |
| `src/summary.rs::GumValidation` members | `d_low`, `d_high`, `delta`, `passed` |
