Previously missed: 36; killed: 21; equivalent: 12. Three normal-quantile mutants remain unresolved.

Production code is unchanged. Tests use exact arithmetic, documented sampling draw order,
validation error order, and existing independent oracle rows. The worker notes record
validation commands and execution limits.

## Equivalent mutants

| Location | Mutation | Code fact |
|---|---|---|
| `combine.rs:46`, `check_matrix` | `+` to `*` | Skipping `i * 1` instead of `i + 1` includes only the additional diagonal self-comparison, which is always equal after the finite-entry check. |
| `coverage.rs:316`, `region_tail` | `-` to `/` | This branch has odd `m`, for which integer `(m - 1) / 2` and `(m / 1) / 2` are identical. |
| `coverage.rs:420`, `coverage_region_factor` | `+=` to `*=` | For valid `m <= 100` and representable `0 < p < 1`, the chi-square upper bracket is reached before the doubling counter can approach 200, so a counter stuck at zero changes no result. |
| `coverage.rs:421`, `coverage_region_factor` | `>` to `==` | The bracket is reached long before doubling 200, so this guard is never reached with either predicate true. |
| `coverage.rs:421`, `coverage_region_factor` | `>` to `>=` | The bracket is reached long before doubling 200, so equality at 200 is unreachable. |
| `coverage.rs:421`, `coverage_region_factor` | `||` to `&&` | Both the doubling-limit predicate and nonfinite-upper-bound predicate remain false before the valid-input bracket is found. |
| `coverage.rs:444`, `coverage_region_factor` | `-` to `+` | When `hi - lo <= eps * hi`, both x and next lie in that bracket so the first stopping condition already holds, while the nonnegative sum cannot introduce an earlier stop. |
| `coverage.rs:444`, `coverage_region_factor` | `-` to `/` | The width condition is redundant with the first stopping condition, and the quotient condition cannot hold for positive bracket endpoints bounded by 32. |
| `monte_carlo.rs:313`, `tolerance` | `>` to `>=` | At an exact power of ten the first loop takes one extra decrement and the second loop immediately restores it, yielding the same exponent. |
| `monte_carlo.rs:375`, `monte_carlo_adaptive` | `<` to `<=` | No reachable multiple of 10,000 and representable f32/f64 probability makes the rounded product exactly 100, as the existing exhaustive nearest-neighbor unit test verifies. |
| `normal.rs:113`, `normal_quantile` | `>` to `>=` | The only changed case is `p = 1/2`, which returns zero before this comparison. |
| `normal.rs:125`, `normal_quantile` | `<` to `<=` | Zero residual makes the Newton step zero and the following convergence check returns the current value before the bracket difference can be used. |

## Remaining non-equivalent or unproved cases

| Location | Mutation | Finding |
|---|---|---|
| `normal.rs:136:67`, `normal_quantile` | `<` to `<=` | This accepts a Newton candidate equal to the upper bracket; no distinguishing input or proof covering floating-point rounding has been established, so it is not classified as equivalent. |
| `normal.rs:141:18`, `normal_quantile` | `-` to `+` | The displacement stop changes subnormal f32 results (for example input bits 11079), but the changed result in the examined cases is closer to the f64 inverse, so no inferior baseline bits are asserted as a reference. |
| `normal.rs:141:18`, `normal_quantile` | `-` to `/` | As with addition, replacing the displacement stop changes the subnormal result at input bits 11079 and requires a justified regression or a separate numerical-behavior decision. |

At input `f32::from_bits(11079)`, the baseline result is two representable values
below the nearest f32 rounding of the f64 inverse; both displacement-stop mutants
return that nearest rounding. This is an observed accuracy limitation, not a claimed
violation of the existing fixture tolerances. Production code is unchanged.

## Timeout audit

| Location | Mutation | Iteration limit |
|---|---|---|
| `monte_carlo.rs:314`, `tolerance` | `-=` to `+=` | None: for uncertainty below one the exponent increases instead of approaching the target, eventually overflowing the integer exponent. |
| `monte_carlo.rs:314`, `tolerance` | `-=` to `/=` | None: exponent zero divided by one stays zero, so an uncertainty below one leaves the predicate permanently true. |
| `monte_carlo.rs:316`, `tolerance` | `<=` to `>` | None: an uncertainty below the next power causes the exponent to increase away from the target, eventually overflowing the integer exponent. |
| `monte_carlo.rs:317`, `tolerance` | `+=` to `*=` | None: zero multiplied by one remains zero, so an uncertainty at least ten leaves the predicate permanently true. |
| `monte_carlo.rs:317`, `tolerance` | `+=` to `-=` | None: for uncertainty at least ten the exponent decreases away from the target, eventually overflowing the integer exponent. |

These timeout mutations are not executed without an external timeout. The unchanged
production loops have no explicit iteration cap; the correct operations move monotonically
toward the decimal order for finite positive uncertainty. No production fix is included.

## Validation

Cargo-mutants 27.1.0, filtered to the exact original 36 mutation names, reports
21 caught, 15 missed, and zero timeouts with `--lib --test mutants_4_combine_coverage`.
Every remaining MISSED mutation appears above, including the three unresolved cases.
The initial unrestricted six-file run was interrupted after its 882-candidate discovery
and baseline (23 seconds build, 42 seconds test); no complete unrestricted scan is claimed.
Runs used `nice -n 10`, two workers, and a two-task jobserver per the repository CPU rule.

The focused tests use validation order, exact zero covariances and correlations,
negative-variance rounding boundaries, deterministic sampling draw counts, a triangular
join, inverse-CDF probability error, and quantile monotonicity. No generated fixture,
production expression, dependency, or lint exception was changed.
