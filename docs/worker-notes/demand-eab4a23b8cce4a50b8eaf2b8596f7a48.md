Task: complete the missing SVERIF contract, boundary, identity, and mutation evidence.
Read PLAN.md and the audit report, then reuse existing tests wherever they prove a conjunct.
Add assertions only in tests/sverif.rs and update the report; preserve implementation and bounds.
Run focused Rust tests and tools/gate.sh, retaining the numerical replay ignore.
Read the D1/D3/D4/D7 checklist and existing module/mutant tests; identified missing shared-surface, scaling, translation, and boundary evidence.
- 2026-12-07T02:56:59Z launcher: no commit for 60 s; 123 s elapsed. Files changed so far: docs/worker-notes/demand-eab4a23b8cce4a50b8eaf2b8596f7a48.md.
Added shared Float/Scalar API contracts, foreign-seal compilation rejection, covariance scaling, reflected/translated intervals, and cubic third-order evidence; compiling focused tests now.
Focused compilation exposed incorrect new-test assumptions (field spelling, tail identity, custom executable location); corrected them without changing production code or bounds. Added named domain/order and target-rounding assertions.
Added derivative index/work/model failures, a negative second-order variance, adaptive digit endpoints and adjacent coverage batch transitions, and summary rank/tie assertions. Running focused tests before report mapping.
Seal rejection now passes against the public compiled library. Split new helpers to meet lint complexity limits; corrected independent summary rank expectations. Started the project gate.
Focused SVERIF now passes 17 tests with the two finding-linked ignores retained (0.29 s total). Gate rerun started after resolving helper-length lint.
