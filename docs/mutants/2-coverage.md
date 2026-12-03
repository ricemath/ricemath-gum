Previously missed: 32; killed by this row: 25; equivalent: 7; unresolved: 0.

Only the seven entries explicitly marked equivalent have an equivalence argument. Other survivors are unresolved, not equivalent. Counts are limited to the original 32 mutations.

| Location in src/coverage.rs | Mutation | Result and reason |
|---|---|---|
| 316:26 | - with / | Equivalent: the odd branch has odd m, so integer (m - 1) / 2 equals (m / 1) / 2. |
| 413:23 | * with + | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 413:55 | * with + | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 413:55 | * with / | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 417:45 | > with >= | Killed by exponential_probability_bounds_the_radius: the changed result exceeds a radius that already covers the requested exponential probability. |
| 419:17 | * with + | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 420:19 | += with *= | Equivalent: the bracket reaches a zero tail by hi=64 for m<=100, so neither 200 doublings nor a nonfinite hi is reached. |
| 421:28 | || with && | Equivalent: the bracket reaches a zero tail by hi=64 for m<=100, so neither 200 doublings nor a nonfinite hi is reached. |
| 421:22 | > with == | Equivalent: the bracket reaches a zero tail by hi=64 for m<=100, so neither 200 doublings nor a nonfinite hi is reached. |
| 421:22 | > with >= | Equivalent: the bracket reaches a zero tail by hi=64 for m<=100, so neither 200 doublings nor a nonfinite hi is reached. |
| 427:27 | * with + | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 427:27 | * with / | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 431:14 | > with >= | Killed by exponential_probability_bounds_the_radius: the changed result exceeds a radius that already covers the requested exponential probability. |
| 437:38 | + with - | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 437:54 | * with + | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 437:44 | - with / | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 438:24 | + with - | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 438:24 | + with * | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 439:32 | == with != | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 439:28 | % with / | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 439:49 | > with == | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 439:49 | > with >= | Killed by one_output_normal_identity_preserves_bits using the independent normal inverse at p=32898/65536. |
| 439:64 | < with == | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 439:64 | < with > | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 439:64 | < with <= | Killed by one_output_normal_identity_preserves_bits using the independent normal inverse at p=36/1024. |
| 444:67 | || with && | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 444:26 | - with + | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 444:26 | - with / | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 444:60 | * with / | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |
| 444:74 | - with + | Equivalent: this makes the width check always false, and the original width check already implies the preceding step-size check. |
| 444:74 | - with / | Equivalent: this makes the width check always false, and the original width check already implies the preceding step-size check. |
| 444:94 | * with / | Killed by tests/mutants_2_coverage.rs using independent oracle values, exact rounded bits, or the m=1/m=2 identities. |

For the two width-check equivalents, x is an updated endpoint and next lies inside [lo, hi]. If hi-lo <= eps*hi, then next >= lo > hi/2, so abs(next-x) <= hi-lo <= eps*hi <= 2*eps*next: the step-size check is already true. Replacing hi-lo by hi+lo makes the check false; replacing it by hi/lo also makes it false because hi <= 64, hi/lo >= 1 (or infinity), and eps*hi < 1.

The bracketing argument uses h=64^2/2=2048: every gamma-series term for m<=100 and the erfc term underflow to zero in both supported float types, while q=1-p is strictly positive. The original guard is therefore false throughout the bracket search; multiplying the counter instead of incrementing it also leaves it false.

Validation

- tests/mutants_2_coverage.rs: strict_oracle_neighborhoods and single_precision_oracle_neighborhoods compare against existing generated O references; the former also replays O/X coverage fixtures through tests/common/.
- two_output_extreme_probabilities uses the exact exponential identity for two outputs, and single_output_extreme_probabilities checks the one-output normal identity.
- correctly_rounded_twenty_output_reference and correctly_rounded_single_precision_references require the nearest-representable O result for six selected fixture cases.
- exponential_probability_bounds_the_radius checks independent exponential upper bounds at radii 1 and 1/2, catching overshoot without requiring the existing underestimation defect to be fixed.
- one_output_normal_identity_preserves_bits checks exact agreement with the independent normal inverse on two dyadic probabilities; its reference algorithm is separately validated by O/X replay.
- Each new test completed below five seconds; the final eight-test focused runs completed in 0.29 seconds (std) and 0.28 seconds (no_std).
- Mutation verification uses cargo-mutants 27.1.0, two CPU-limited workers, and all 76 mutations on the listed lines, building the new test target and the existing coverage-region tests. The six-test run caught 64, missed 11, and found one unviable, with no timeouts. A subsequent seventh test killed the two bracketing/residual equality variants in a targeted rerun (2 tested, 2 caught); the eighth test killed both endpoint-admission equality variants in separate targeted reruns (1 tested and 1 caught each). Full-file runs were started but interrupted because rebuilding unrelated test binaries was too slow for this session.

All original survivors are now either killed by a verified new test or covered by an equivalence argument. Full-file mutation verification remains incomplete; the completed checks cover all 76 variants on the listed lines and subsequent targeted reruns of the four initially surviving non-equivalent equality variants.

Isolated scratch-copy comparisons establish that the endpoint-admission variants change output bits: at m=1, p=0.501, changing >lo to >=lo gives 0.676064018891723 instead of 0.6760640188917232; at m=1, p=0.3829249225480262, changing <hi to <=hi gives 0.5 instead of 0.25. The latter repairs this particular exact-root example, so the baseline defect must not be made an expected value in a regression test.

Existing production defects (not changed)

- src/coverage.rs:444-447 returns next after f is exactly zero; next can already have been replaced by a midpoint. For m=1 and p=0.3829249225480262, the result is 0.25 instead of radius 0.5 (the corresponding probability is obtained from coverage_region_probability(0.5, 1)).
- At m=2 and p=f64::EPSILON, the returned radius is about 1.88226e-8, versus about 2.10734e-8 from the independent exact exponential identity; subtraction and tail rounding lose accuracy at very small p.
- src/coverage.rs:437 doubles the density: at m=2 the implemented density is 2*k*exp(-k*k/2), while differentiating the exact exponential probability gives k*exp(-k*k/2). This slows Newton convergence.
- Additional exact-identity sweep failures: f64 p=0.009 gives about 0.13446742841396164 versus 0.1344674284140889; f32 p=0.012 gives about 0.15530668199 versus 0.15538713808.

These failing exploratory checks are documented rather than committed as failing tests; repairing the solver is outside this tests-only task.
