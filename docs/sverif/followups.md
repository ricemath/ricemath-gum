KEY_TAIL: SVERIF-FIX-1-FRESH-POINTS-REST
TITLE: Gum SVERIF fix 1: fresh oracle points and edge tests for the functions not yet covered
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (grade B, SKIPPED statements D1 to D4). Extend tools/sverif/fresh_points.py and tests/sverif.rs from 8 functions to every public function of the spec files (combine, budget, coverage shapes and region, type_a, type_b, welch, second_order, jet, dual, sample, mc_summary, gum_validation, multivariate), for f64 and f32, with edge, error and identity tests for D3 and D4. No test is ignored: no finding of grade C, D or F exists. Files it may change: tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/sverif/generated/fresh_points.tsv, when it is read, then every public function of spec/ has 3 to 6 rows that are not in tests/fixtures/ after rounding.
2. Given the head, when `cargo test --offline --test sverif` runs, then every test passes in under 5 seconds each, for f64 and f32.
3. Given docs/sverif/report.md, when D1 to D4 are read, then no statement of them is SKIPPED except for a missing tool, named in the row.

KEY_TAIL: SVERIF-FIX-2-BINDING-REPLAY-GAPS
TITLE: Gum SVERIF fix 2: replay of fixture rows in the C, Go and Python binding tests for the uncovered functions
SIZE: m
DEPENDS_ON: none
TEXT: Findings F1 (D5.1 to D5.10 SKIPPED) and F2 (D5.11, grade B). capi/tests/replay.rs and capi/tests/mutants_1_eval.rs replay fixture rows for 17 of 49 C functions; add replay for contribution_shares, the shape and region coverage functions, gum_validation, mc_multivariate_summary, monte_carlo_fixed_correlated, output_covariance, output_correlation, type_a_*, type_b_*, uncertainty_budget, uncertainty_contributions, relative_uncertainty_power_model and the f32 forms of mixed_derivatives, second_order and sensitivity_coefficients; then check the Go, wasm and Python surfaces named in D5.3 to D5.10. Files it may change: capi/tests/replay.rs, capi/tests/mutants_1_eval.rs, tests/sverif.rs, docs/sverif/report.md. Limits: tests only.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each C function of the header, when the replay tests run, then every function and its f32 form is replayed against fixture rows, or the report names the reason.
2. Given a C error kind 1 to 6, when the status is decoded, then the replay test names its kind, argument and reason.
3. Given D5.3 to D5.10 in docs/sverif/report.md, when read, then each is yes or no with evidence, or SKIPPED with a missing tool.
