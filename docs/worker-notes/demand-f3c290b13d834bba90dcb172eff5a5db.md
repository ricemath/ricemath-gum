I will inspect the plan and the two mutation targets, then add focused boundary tests.
I will keep production code, fixtures, shared helpers, and the task plan unchanged.
I will check representative mutations, document equivalence and loop bounds, and run the gate.
Added summary rank/domain tests and public error, exponent, interval, and Cauchy boundary tests; baseline mutation run continues.
Focused tests pass. Replaced the broad exploratory run with a time-bounded run of the listed mutation locations; added exact beta and compensated-division checks.
Exact beta boundary and compensated arithmetic tests pass; focused clippy passes. Checking mutation outcomes before choosing tighter Student t oracle bounds.
Added finite-type overflow assertions and an oracle accuracy probe; mutation sweep is building and evaluating the listed locations.
Overflow tests are written; oracle probe identified correctly rounded quantile rows for stricter regression assertions. No production changes were needed.
Strict oracle cases and maximum-bracket equality tests are written; restarting mutation verification against the current tests, selecting the packet mutations exactly to fit the session.
Drafted equivalence explanations and audited all eight timeout loops: neither bracketing nor integer binary search has an independent iteration cap; production code remains unchanged.
All 18 library tests and eight new integration tests pass; gate started. Cauchy switch and beta boundary references are correctly rounded, so their checks can compare exact bits.
The mutation baseline exceeded a deliberately short test timeout, not a correctness failure; increased its timeout and restricted both compilation and execution to the relevant Rust targets.
The gate has passed formatting, clippy, fixture/spec checks, and lint standard v1; it is continuing through language bindings and tests.
Mutation verification confirms the normalized Wide residual and zero-log-ratio mutations survive; adding a more sensitive exact integer-beta half-point case for the fraction switch.
Verified sweep catches the polynomial terms, overflow comparisons, initial midpoint, and stopping-scale arithmetic. Remaining Student t survivors are boundary comparisons; checking exact Cauchy identities next.
The 49-mutation sweep finished: 28 caught, 13 survived, eight timed out. Strengthened the rank-zero test to check caller scratch preservation, and corrected a normalized-beta prefactor in the new private test.
Corrected private beta test now passes; strengthened scratch preservation and exact CDF switch tests are under a five-mutation boundary rerun. Full workspace tests have passed in the gate.
Gate reached wasm doctests but rustdoc could not load the C API crate despite the artifact existing; checking that target separately before rerunning the gate. Boundary diagnosis continues without production edits.
Investigating three remaining boundary operators with closed-form t distributions and a temporary bracket diagnostic; the diagnostic will not be retained as an accuracy requirement.
Wasm doctests pass on isolated retry. A temporary diagnostic proved the bracket >= mutation changes quartile bits, so it must not be mislabeled equivalent; seeking an independent accuracy test for it.
- 2026-12-04T13:22:32Z launcher: no commit for 60 s; 1010 s elapsed. Files changed so far: docs/mutants/3-student-t-summary.md, docs/worker-notes/demand-f3c290b13d834bba90dcb172eff5a5db.md, src/student_t.rs, src/summary.rs, tests/mutants_3_student_t_summary.rs.
Expanded strict quantile checks to all 39 nonzero fixture cases observed to be correctly rounded, removed temporary diagnostics, and restarted the three-comparison check.
Started a complete 579-mutation scan with all relevant summary/Student t test targets; the second gate has passed workspace doctests and reached no_std tests.
Found a distinguishing overflow edge for the parity mutation: m=u32::MAX and q=1 makes the replacement gap+2 overflow in checked arithmetic. Added a constant-space private regression.
Added accurate closed-form CDF checks immediately around the beta switching surface; the parity overflow regression is being verified independently of the long sweep.
- 2026-12-04T13:26:07Z launcher: no commit for 61 s; 1224 s elapsed. Files changed so far: docs/mutants/3-student-t-summary.md, docs/worker-notes/demand-f3c290b13d834bba90dcb172eff5a5db.md, src/student_t.rs, src/summary.rs, tests/mutants_3_student_t_summary.rs.
Verified two more kills: the parity-overflow edge and the beta-switch neighbor test. Only the quantile bracket and Newton lower-bound >= mutations remain unresolved among the packet survivors.
Gate passed no_std tests, docs, C smoke checks, and C examples, and is checking language bindings. The independent full mutation scan continues.
Large-degree probing exposed cancellation in the real code at p=0.0001, nu=3e17 (normal-limit discrepancy about 2e-12); no production fix is made. Added an independently referenced normal-limit case to investigate the Newton boundary.
Normal fixture probabilities differ from the exploratory grid; checking the existing dyadic tail rows so all retained accuracy references stay in the repository fixtures.
The report now records 29 packet mutants killed, seven proven equivalents, and two unresolved comparisons; it explicitly avoids claiming equivalence for changed quartile bits.
Second gate stopped at staticcheck because its default cache is read-only. Retrying with XDG_CACHE_HOME, GOCACHE and GOLANGCI_LINT_CACHE under target; no repository configuration changes.
Testing further Cauchy power-of-four brackets against the independent cotangent inverse; these inputs exercise exact logarithmic bracket equality without pinning an inaccurate quartile result.
The extra normal-limit test did not distinguish Newton >=. The broad scan has checked 169 mutations so far; its beta-switch survivor is already caught by the later focused neighbor test.
Selected three Cauchy power brackets whose independent cotangent references agree within two ulps, and am checking whether that valid accuracy bound catches the changed bracket.
Investigating Newton equality with normal-tail inputs at degrees where the Student correction is below one ulp, using erfc as an independent closed-form input source.
Cauchy cotangent accuracy at power-of-four brackets killed quantile >= at line 271. The report now records 30 kills, seven equivalents, and only the Newton lower-endpoint comparison unresolved.
The Gaussian probe found 26 independently accurate large-degree points; testing them as one-ulp Newton regressions. All exploratory print-only tests have been removed.
The Newton lower-endpoint mutant still survives independently accurate Gaussian checks; removed those non-distinguishing exploratory tests and retained the proven mutation regressions.
Final focused clippy is running after removing probes; checking the reported large-nu defect with optional independent high-precision density quadrature when mpmath is available.
One final dense normal-limit probe is checking whether a correctly rounded reference distinguishes the Newton comparator; the proven regressions and report remain intact.
- 2026-12-04T13:36:24Z launcher: no commit for 60 s; 1841 s elapsed. Files changed so far: docs/mutants/3-student-t-summary.md, docs/worker-notes/demand-f3c290b13d834bba90dcb172eff5a5db.md, src/student_t.rs, src/summary.rs, tests/mutants_3_student_t_summary.rs.
Checking correctly rounded Gaussian-limit cases with an independent standard-library decimal Taylor calculation, so a final bit regression can use a mathematically certified reference rather than observed output.
Independent 85-digit decimal normal-density integration certified 35 large-degree roots round to exact dyadic t values; these now provide exact-bit tests for the last Newton mutant.
- 2026-12-04T13:38:29Z launcher: no commit for 62 s; 1966 s elapsed. Files changed so far: docs/mutants/3-student-t-summary.md, docs/worker-notes/demand-f3c290b13d834bba90dcb172eff5a5db.md, src/student_t.rs, src/summary.rs, tests/mutants_3_student_t_summary.rs.
The certified exact-bit test killed Newton >=: all 38 packet survivors are resolved (31 killed, seven equivalent). Stopped the broader sweep to reserve time for final packet verification and the gate.
About five minutes remain. Final packet sweep is running, all packet mutations have individual evidence, and the gate is in Go race tests with writable caches; checking final test files and line limits.
Final focused clippy passed; the packet rerun has so far reproduced only documented equivalent survivors. Waiting for Go race/build checks and the remaining mutation outcomes.
Five-minute boundary: final Rust tests pass (18 library tests and 10 integration tests; integration suite 0.31 s). The gate remains in Go race tests; production-prefix verification is being checked.
Final 49-mutation sweep completed exactly as expected: 34 caught (31 packet mutants plus three extras), seven documented equivalent survivors, eight reproduced timeouts. Go root race tests have passed.
Go root and cgo race tests and benchmarks passed; the gate is cross-compiling Go. Packet mutation coverage is complete; the broader 579-mutation scan was intentionally stopped before its end.
Production diff verification confirms only appended cfg(test) modules; byte comparisons through git show were invalid because its output was truncated by the tool wrapper. Go cross builds passed; gate is in Perl checks.
Verified every final MISSED mutation has a report entry. Final diff is within 400 added lines; all code and test work is complete, awaiting the gate final line.
Perl tests passed (277 tests); wasm runtime checks were skipped because its target is absent. Python checks and package tests are finishing; final report records the exact mutation invocation limits.
- 2026-12-04T13:45:07Z launcher: about 60 s to the time limit of 40 minutes; 2364 s elapsed. Files changed so far: docs/mutants/3-student-t-summary.md, docs/worker-notes/demand-f3c290b13d834bba90dcb172eff5a5db.md, src/student_t.rs, src/summary.rs, tests/mutants_3_student_t_summary.rs.
- 2026-12-04T13:46:08Z launcher: no commit for 61 s; 2426 s elapsed. Files changed so far: docs/mutants/3-student-t-summary.md, docs/worker-notes/demand-f3c290b13d834bba90dcb172eff5a5db.md, src/student_t.rs, src/summary.rs, tests/mutants_3_student_t_summary.rs.
