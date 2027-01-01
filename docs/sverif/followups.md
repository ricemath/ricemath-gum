# Independent-check follow-ups (recheck 5)

Open, grade B:

1. D6 expanded inventory: audit the Perl, MATLAB, Excel and XLL items; attach missing
   contracts and examples; run the language tests for each. Files: perl/, matlab/, excel/,
   excel-xll/, docs/sverif/.
2. D7.7 / F4: the factory must run `tools/gate.sh` on the head and see exit 0 with last line
   `GATE GREEN`. The MATLAB package test temporary-directory rule is part of this gate run.

Limits (not follow-up rows; they need sources that may not be used here):

- D1.27: upstream API inventories and JCGM source texts are absent.
- D7.3: no independent X result for `uniform_open`, `mc_summary`, `monte_carlo_fixed`,
  `monte_carlo_adaptive`, `mixed_derivatives`, `uncertainty_budget`,
  `monte_carlo_fixed_correlated` (reasons in `docs/sverif/report.md`).
- Excel runtime assertions need Excel.

## Disposition by statement

| Id | Disposition | Evidence or requirement |
|---|---|---|
| F1 | remaining | D6 inventory audit for Perl, MATLAB, Excel and XLL: `docs/sverif/report.md` recheck 5 |
| D1.27 | unavailable | upstream inventories and JCGM text absent: `docs/sverif/report.md` |
| D3.1 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.2 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.3 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.4 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.5 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.6 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.8 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.10 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.11 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.12 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.13 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.14 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.15 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.16 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.17 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.18 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.19 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.20 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.21 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.22 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.23 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.24 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.25 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D3.26 | repaired | evidence in recheck 5: `cargo test --offline --locked -j 2 --test sverif` (52 passed) |
| D6.1 | remaining | numerical bindings checked by `python3 -I tools/sverif/binding_contracts.py --check`; Perl, MATLAB, Excel, XLL audit open |
| D6.2 | remaining | numerical bindings checked by `python3 -I tools/sverif/binding_contracts.py --check`; Perl, MATLAB, Excel, XLL audit open |
| D6.3 | remaining | numerical bindings checked by `python3 -I tools/sverif/binding_contracts.py --check`; Perl, MATLAB, Excel, XLL audit open |
| D6.4 | remaining | numerical bindings checked by `python3 -I tools/sverif/binding_contracts.py --check`; Perl, MATLAB, Excel, XLL audit open |
| D6.5 | remaining | numerical bindings checked by `python3 -I tools/sverif/binding_contracts.py --check`; Perl, MATLAB, Excel, XLL audit open |
| D7.1 | repaired | `python3 -I tools/oracle/data_manifest.py --check` matches |
| D7.3 | unavailable | seven functions have no independent X; replay closed by `python3 -I tools/sverif/fresh_points.py --check-duplicates` |
| D7.5 | repaired | `failure_modes_map_to_killing_tests` passes |
| D7.7 | remaining | the factory runs `tools/gate.sh` on the head and needs `GATE GREEN` |
