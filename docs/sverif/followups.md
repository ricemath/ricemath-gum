KEY_TAIL: SVERIF-FIX-R4-1-D3-GAP-WITNESSES
TITLE: Gum SVERIF revision 4: tests for the four D3 gap conjuncts
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D3.1, D3.2, D3.4 and D3.22 at no. The D3 conjunct map of docs/sverif/report.md marks four gaps: no per-signature, per-argument matrix (D3.1); no executable witness for the u32 length guards (D3.2, D3.22); no +0 against -0 case off the diagonal (D3.4). Add only the missing assertions, with the exact error class and field, for f32 and f64, and map each to its conjunct in the report. A length-guard witness must not allocate a huge buffer. Ignored tests it turns on: none.
Files it may change: tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Do not change a failing implementation or relax a bound. Each new test runs in under 5 seconds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public signature of D3.1, when tests/sverif.rs runs for f32 and f64, then each argument has a case for its invalid class and the error names that argument.
2. Given the u32 length guards of D3.2 and D3.22, when the witness test runs, then each guard returns its declared error without a buffer longer than 2^20 elements.
3. Given a correlation matrix with +0 and -0 at mirrored off-diagonal places, when combine runs for f32 and f64, then the result of D3.4 holds.
4. Given docs/sverif/report.md, when the D3 conjunct map is read, then no conjunct is marked gap.
5. Given the head, when `cargo test --offline --test sverif` runs, then all tests pass with no ignore and each in under 5 seconds.

KEY_TAIL: SVERIF-FIX-R4-2-PUBLIC-ITEM-DOCS
TITLE: Gum SVERIF revision 4: close the open public item documentation codes
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D6.1 to D6.5 at no. The D6 item audit of docs/sverif/report.md lists U1 (units), D1 (domain and infinities), E1 (errors in validation order) and A1 (a compiling example per type, trait and constant) as open for the Rust items, and B1 and B2 for the binding declarations. Change rustdoc and binding comments only; change no behavior. Ignored tests it turns on: none.
Files it may change: src/ (doc comments only), capi/ (header comments only), wasm/ and python/ (doc comments only), docs/sverif/report.md.
Do not write a citation locator that was not read. Keep check_fn_docs and the doctests green.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given each public type, trait and constant, when `cargo test --offline --doc` runs, then it has a compiling example that passes.
2. Given each item marked U1, D1 or E1 in the D6 audit, when its rustdoc is read, then it states units, domain and infinities, and errors in validation order with argument names.
3. Given each binding declaration marked B1 or B2, when its comment is read, then it states the same contract as the Rust item.
4. Given docs/sverif/report.md, when the D6 audit is read, then no code is open and D6.1 to D6.5 are yes with evidence.
5. Given the head, when `git diff` of src/ is read, then only comment lines change.

KEY_TAIL: SVERIF-FIX-R4-3-DATA-DIGEST
TITLE: Gum SVERIF revision 4: generator-written digest for tests/data
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D7.1 at no (F1-ROUTES): no generator-written digest covers the 18 files of tests/data/; tools/check_fixtures.py checks only the MANIFEST of tests/fixtures/. The nine generators of tools/oracle/ (or one runner of them) must write the digest; a digest typed by hand is not evidence. Ignored tests it turns on: none.
Files it may change: tools/oracle/, tools/check_fixtures.py, tests/data/, tests/sverif.rs, docs/sverif/report.md.
Do not change an expected value or a tolerance; a regenerated file must be equal except for its header.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given the nine generators, when they run, then they write a digest file that lists each file of tests/data/ with its SHA-256.
2. Given one byte changed in a file of tests/data/, when the gate integrity check runs, then it fails and names that file.
3. Given the head, when data_files_name_existing_generators and the integrity check run, then both pass.
4. Given docs/sverif/report.md, when D7.1 is read, then it is yes with the digest evidence.

KEY_TAIL: SVERIF-FIX-R4-4-FRESH-STOCHASTIC-REPLAY
TITLE: Gum SVERIF revision 4: fresh replay of the stochastic group
SIZE: m
DEPENDS_ON: none
TEXT: F1 keeps D7.3 at no: the retained fresh replay of the stochastic and multivariate group is still eight dispatches, and X stays unavailable for uniform_open, mc_summary, monte_carlo_fixed, monte_carlo_adaptive, mixed_derivatives, uncertainty_budget and monte_carlo_fixed_correlated. Add fresh points with oracle digits from tools/sverif/fresh_points.py for each function of the group, and an independent X where one can be computed. Ignored tests it turns on: none.
Files it may change: tools/sverif/fresh_points.py, tests/sverif/generated/fresh_points.tsv, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Do not type a fixture value by hand; do not relax a bound. Each new test runs in under 5 seconds.
Pass when: `tools/gate.sh` exits 0 and its last line is `GATE GREEN`.
CRITERIA:
1. Given tools/sverif/fresh_points.py, when it runs with --check-duplicates, then it exits 0 and no fresh argument is a fixture argument.
2. Given the generated table, when tests/sverif.rs replays it for f32 and f64, then each function of the stochastic group has at least one fresh point that passes.
3. Given each of the seven functions with no X, when the D7.3 matrix is read, then it names an independent X or the exact reason that none can be computed.
4. Given docs/sverif/report.md, when D7.3 is read, then it is yes with the replay evidence or no with only a stated, unremovable reason.
