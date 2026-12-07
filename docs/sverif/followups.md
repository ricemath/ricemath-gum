KEY_TAIL: SVERIF-FIX-R3-1-BOUNDARY-CASE-MAP
TITLE: Gum SVERIF revision 3: map every boundary conjunct to a test
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D3.1 to D3.26 at no (except D3.7 and D3.9). The R2-3 tests pass (edges_f32/f64, boundaries_both_types, distribution_parameter_order_both_types, target_rounding_changes_contract_boundary, derivative_and_mc_boundaries, mc_digit_and_model_boundaries, adaptive_adjacent_probability_batches, summary_adjacent_ranks_and_ties) but the report has no conjunct-by-conjunct map. Map each conjunct of each D3 statement to a named test; add only the missing assertions, including exact error class and field. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Do not change a failing implementation or relax a bound. Each new test runs in under 5 seconds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each D3 statement, when docs/sverif/report.md is read, then each conjunct names the test in tests/sverif.rs or a module test that proves it.
2. Given a conjunct with no test, when tests/sverif.rs runs for f32 and f64, then a new assertion proves the result or the exact error class and field.
3. Given the PLAN batch-multiple rule and the spec shorthand of D3.17, when adaptive_adjacent_probability_batches runs, then each case states which rule it proves.
4. Given the head, when `cargo test --offline --test sverif` runs, then all tests pass with no ignore and each in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R3-2-IDENTITY-AND-ERROR-FIELDS
TITLE: Gum SVERIF revision 3: complete identities and declared error fields
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D4.8 (normal-limit identity), D4.9 to D4.12 (not every named identity mapped) and D7.4 (Type B negative input checked with is_err only) at no. Add one assertion per missing identity and match the declared error class and field. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Do not change production code or widen a bound. If an identity fails, add it as an ignored test that names a new finding.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given D4.8 to D4.12, when tests/sverif.rs identities_both_types runs, then each named identity has its own assertion for f32 and f64.
2. Given a negative Type B input, when tests/sverif.rs runs, then the error matches the declared class and field, not only is_err.
3. Given docs/sverif/report.md, when D4.8 to D4.12 and D7.4 are read, then each row names the test and assertion that prove it.

KEY_TAIL: SVERIF-FIX-R3-3-PUBLIC-ITEM-DOCS
TITLE: Gum SVERIF revision 3: fix public item documentation defects
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D6.1 to D6.5 at no. The D6 item audit of docs/sverif/report.md lists concrete defects: no source/locator/read triple (C1), no precision calculation policy (F1-D45), incomplete Errors prose of mc_coverage_region_factor, and the lib.rs statements on return values and root availability. Fix the rustdoc only. Ignored tests it turns on: none. Files it may change: src/ (rustdoc comments only), docs/sverif/report.md.
Citations keep `read: none` and locator `missing` unless the source was read; never invent a locator. No change to code behavior.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each defect of the D6 item audit, when the rustdoc of the named item is read, then the defect is fixed or the report keeps it open with its reason.
2. Given the head, when `cargo test --offline --doc` and check_fn_docs run, then all doctests and section checks pass.
3. Given src/, when it is compared with the base, then only documentation comments changed.

KEY_TAIL: SVERIF-FIX-R3-4-ROUTES-AND-MUTATION-MAP
TITLE: Gum SVERIF revision 3: complete route integrity and mutation map
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D7.1, D7.3 and D7.5 at no. tools/check_fixtures.py does not check tests/data/ and its nine generators (F1-ROUTES); the f32 coverage-region P route is not mapped; several functions have no independent X; no map links each named failure mode to a mutant suite. Ignored tests it turns on: none. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Do not type a fixture value or edit tools/oracle/; record a missing X route as unavailable, not as present.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tests/data/ and its generators, when tests/sverif.rs runs, then each data file is checked against its generator header and a recorded digest, or the report keeps D7.1 open with the reason.
2. Given each function and precision, when independent_routes_account_for_every_function_and_precision runs, then O, P and X are each present or marked unavailable, including f32 coverage-region P.
3. Given each failure mode of D7.5, when docs/sverif/report.md is read, then it names the mutant suite and test that kills it.

KEY_TAIL: SVERIF-FIX-R3-5-UPSTREAM-AND-LOCAL-TMP-GATE
TITLE: Gum SVERIF revision 3: upstream inventory and task-local gate run
SIZE: m
DEPENDS_ON: none
TEXT: D1.27 stays SKIPPED: the upstream documentation inventories and JCGM text are not in the checkout. F4 is closed by a gate run with a temporary folder outside the checkout; the run with TMPDIR and XDG_CACHE_HOME under target/ was not done in recheck 2. Ignored tests it turns on: none. Files it may change: docs/sverif/report.md.
Limits: tests only.
Use only owner-supplied permitted material; no network retrieval, no GPL/LGPL code, no invented locator. Do not weaken a gate stage.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given owner-supplied upstream inventories, when D1.27 is rechecked, then the report lists covered, excluded and candidate methods; without them D1.27 stays SKIPPED with the exact missing material.
2. Given TMPDIR and XDG_CACHE_HOME under target/, when tools/gate.sh runs, then it exits 0, its last line is GATE GREEN, and test_pkg.m passes all three cases.
