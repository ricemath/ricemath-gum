Read the repository plan and existing C boundary before editing.
Complete the authorized summary, sampling and Monte Carlo C APIs and tests in capi/src/lib.rs.
Preserve caller-owned error details, stack-only adapters, and the existing core API.
Run focused C crate tests and tools/gate.sh; record findings and final validation here.
The current C layer has the part 7 Fault/finish boundary but no summary or Monte Carlo exports; tests will compare directly with core results and check error details.
- 2026-12-02T10:07:06Z launcher: no commit for 60 s; 185 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-4f66ff281cdb4a2ca7cf01d882a4f8b3.md.
Added the tests first and observed compilation fail for missing API symbols. Added C layouts, callbacks and all eight precision-specific exports; running the focused tests now.
Focused C crate tests pass (41 tests, 0.21 s); both precisions match core sampling and Monte Carlo results. Resolving strict clippy findings before the full gate.
Strict workspace clippy passes without exceptions. The full gate is running; compact record declarations keep the row within its code line budget.
The gate has passed fixtures, specs and lint checks and is running the workspace tests. The boundary now uses compact generated C records; correcting its doc lint before final gate verification.
The first full gate ended GATE GREEN. Added checks for the first bad input kind and null output positions on every new shape; rerunning the final gate and C crate no_std tests.
C crate no-default-features tests pass (39 tests, 0.26 s). Confirmed 37 shared-library C symbols, including all four new precision pairs; final gate is progressing through the core suite.
Final boundary checks pass in both precisions, including null outputs and an invalid second input kind. No dependency, fixture, core, or lint-baseline changes were needed; awaiting the final gate completion.
Complete: the final tools/gate.sh exited 0 and ended GATE GREEN. C crate tests pass (41 with std, 39 without); all 37 C exports verified and git diff --check is clean.
