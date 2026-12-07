KEY_TAIL: SVERIF-FIX-R2-1-DETERMINISTIC-REPLAY
TITLE: Gum SVERIF revision 2: replay the missing deterministic fresh points
SIZE: m
DEPENDS_ON: none
TEXT: F1 remains open. Extend fresh replay for deterministic propagation, contributions, derivatives, budgets, Type A/B, scalar summaries, shape/region coverage and validation. Check every returned scalar and output buffer field, not just a norm. Preserve the eight existing dispatches and bounds. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Do not turn on fresh_replay_covers_every_numerical_export until the Monte Carlo group is covered as well; document the remaining names. No production or protected fixture changes.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given independent 60-digit generated points, when tests/sverif.rs fresh_points_f64 and fresh_points_f32 run, then each deterministic function group of D2 is replayed with every result field under the declared bound.
2. Given generated arguments rounded to each target type, when generator duplicate checks run, then none matches either the main fixtures or any additional spec-named data table.
3. Given the report, when D2 is read, then it names remaining stochastic coverage and available routes without claiming fixture replay is fresh evidence; tests/sverif.rs proves the replay.

KEY_TAIL: SVERIF-FIX-R2-2-MONTE-CARLO-REPLAY
TITLE: Gum SVERIF revision 2: fresh sampling and multivariate replay
SIZE: m
DEPENDS_ON: none
TEXT: F1 covers missing fresh uniform_open, sample, fixed/adaptive and correlated Monte Carlo, output covariance/correlation, and multivariate summary/region functions (D2.10, D2.12, D2.18 to D2.20). Use exact word/rank checks and independently derived statistical bounds. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Turn on fresh_replay_covers_every_numerical_export only when its full 43-name inventory passes; otherwise retain its F1 ignore with explicit remaining names. Never construct an oracle from the crate.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given fresh seeded inputs for both precisions, when tests/sverif.rs runs the sampling and Monte Carlo replay, then every named D2 stochastic function agrees with independent exact/statistical expectations in under 5 seconds per test.
2. Given fresh multivariate inputs, when tests/sverif.rs replays them, then all covariance/summary fields and empirical region ranks agree with independently generated expectations.
3. Given all fresh dispatches, when tests/sverif.rs fresh_replay_covers_every_numerical_export runs, then all 43 numerical names are covered or its ignore still names F1 and the report identifies the remaining group.

KEY_TAIL: SVERIF-FIX-R2-3-CONTRACT-EDGE-IDENTITIES
TITLE: Gum SVERIF revision 2: complete core contract and boundary evidence
SIZE: m
DEPENDS_ON: none
TEXT: F1 includes D1.22 to D1.24, the remaining no rows of D3/D4, and D7.4 to D7.5. Reuse existing module/mutant tests and add only missing assertions. Map each conjunct to a test instead of duplicating existing suites. Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
No ignored numerical failure is associated solely with this audit subgroup; keep fresh_replay_covers_every_numerical_export ignored while its F1 dispatch gap remains. Do not change a failing implementation or relax a bound.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given shared types and scalar operations, when tests/sverif.rs contract tests compile for both types, then the D1 shared surface and every named operation are exercised and unsupported Float implementation rejection has explicit evidence.
2. Given each remaining D3 boundary, when the named test runs, then it proves the result or exact error class/field including simultaneous invalid arguments and f32 rounding distinctions; the report maps every conjunct.
3. Given each remaining D4 identity and D7 mutation/error condition, when tests/sverif.rs and existing named module tests run, then the report maps all assertions including covariance scaling, validation translation/swap and adaptive batch transitions, with no test over 5 seconds.

KEY_TAIL: SVERIF-FIX-R2-4-DOCUMENT-ROUTE-AUDIT
TITLE: Gum SVERIF revision 2: audit documentation and independent routes
SIZE: m
DEPENDS_ON: none
TEXT: F1 includes incomplete D6 and D7.1/D7.3 evidence, plus unavailable upstream inventory D1.27. Audit every public item and independent route. Existing 43-function section checks and 46 doctests do not prove every type/constant/binding item. Files it may change: docs/sverif/report.md, tests/sverif.rs.
Limits: tests only.
No ignored test is turned on by documentation review alone. Record concrete documentation defects for a later authorized row; do not edit production docs, provenance or invented source locators.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the full public inventory, when the D6 audit is recorded, then every units/domain/mutation/error/citation/precision/example requirement has an item-level source or a concrete open finding; tests/sverif.rs and existing doctests prove executable claims.
2. Given oracle and fixture generation, when D7.1 and D7.3 are audited, then each expected value route is independent and every function/precision has identified O/P and available X evidence, with missing X marked unavailable.
3. Given permitted upstream material, when D1.27 is rechecked, then the report inventories covered/excluded/candidate methods or keeps SKIPPED with the exact unavailable source and retrieval restriction; no source is falsely marked read.

KEY_TAIL: SVERIF-FIX-R2-5-NONFINITE-REPLAY
TITLE: Gum SVERIF revision 2: reject invalid reference values and scales
SIZE: m
DEPENDS_ON: none
TEXT: F3 is a verification defect. The comparator silently accepts NaN or an invalid bound; the generator emits an infinite effective_degrees_of_freedom oracle with nan scale. Preserve mathematical infinite expectations with explicit exact semantics. Files it may change: tests/sverif.rs, tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md.
Limits: tests only.
Turn on nonfinite_reference_is_rejected after it passes. Keep F1's fresh_replay_covers_every_numerical_export ignore unless its separate inventory gap is closed. Never widen a tolerance or alter core arithmetic.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given a retained valid row, when tests/sverif.rs nonfinite_reference_is_rejected supplies NaN in the oracle or scale, then replay rejects each corrupt column; include nonfinite actual values and negative or infinite bounds as separate edge cases.
2. Given all infinite degrees of freedom, when the generator and tests/sverif.rs replay the row, then positive infinity is checked explicitly and no NaN conditioning scale is used.
3. Given valid finite rows, when tests/sverif.rs runs both precisions, then all prior finite bounds remain unchanged and the F3 regression runs without ignore in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R2-6-PACKAGE-TEMP-POLICY
TITLE: Gum SVERIF revision 2: reconcile gate and package temporary paths
SIZE: m
DEPENDS_ON: none
TEXT: F4 blocks the prescribed gate: local TMPDIR makes test_pkg.m stage its package inside the checkout and build_pkg rejects it. Keep the existing destination safety rule; make the test/gate temporary policy compatible with package validation. Files it may change: tools/gate.sh, matlab/tests/test_pkg.m, docs/sverif/report.md.
Limits: tests only.
The native regression matlab/tests/test_pkg.m is already enabled; no Rust ignore is turned on by this row. Preserve F1 and F3 ignores until their own regressions pass. Do not change numerical implementations or disable any gate stage.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given task-local TMPDIR and cache directories, when matlab/tests/test_pkg.m runs, then all three BIST cases pass, including package installation and source-path rejection.
2. Given the revised temporary-path policy, when tools/gate.sh runs, then the package check completes and the gate reaches every following stage without ignoring or weakening a test.
3. Given protected source destinations, when matlab/tests/test_pkg.m exercises the rejection cases, then package staging creates no source directory and empty destinations still fail before staging.
