Check the retained Monte Carlo implementation and its replay tests against the repository plan.
Confirm the corrected fixture dependency is present without changing protected files.
Run focused tests and the declared gate; resolve any remaining failure within the row file set.
Record evidence for the gate criterion and preserve the existing acceptance criteria.
The fixture correction is already merged: both m10 error rows use p = 0.99; focused Monte Carlo replay and property tests pass (2 tests, 7.36 seconds). No source change is needed so far; run the full gate next.
The gate passes fixture integrity, specs, formatting, clippy, lint checks, and all standard-mode tests; the formerly failing replay passes. The no-default-features tests and documentation checks are next.
Finished: tools/gate.sh exits 0 with final line GATE GREEN, including both Monte Carlo tests in standard and no_std host modes, doctests, documentation, and the microcontroller build. Retained source, tests, spec, and protected paths unchanged; only this required work record was added.
