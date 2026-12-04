Previously missed: 36; killed: 23; equivalent: 12. One normal-quantile mutant remains unresolved.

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

The two displacement-stop mutations are caught by an independent Gaussian-tail bound
at a subnormal f64 probability. Integration by parts gives an alternating expansion of
the Mills ratio; scaling by the probability avoids underflow and retaining the exact
square residual avoids cancellation. No production result is stored as a reference.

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
23 caught, 13 missed, and zero timeouts with `--lib --test mutants_4_combine_coverage`.
Every remaining MISSED mutation appears above, including the unresolved upper-bracket comparison.
The initial unrestricted six-file run was interrupted after its 882-candidate discovery
and baseline (23 seconds build, 42 seconds test); no complete unrestricted scan is claimed.
Runs used `nice -n 10`, two workers, and a two-task jobserver per the repository CPU rule.

The focused tests use validation order, exact zero covariances and correlations,
negative-variance rounding boundaries, deterministic sampling draw counts, a triangular
join, inverse-CDF probability error, and quantile monotonicity. No generated fixture,
production expression, dependency, or lint exception was changed.

`tools/gate.sh` exited zero with final line `GATE GREEN`. The rerun set
`XDG_CACHE_HOME`, `STATICCHECK_CACHE`, and `GOLANGCI_LINT_CACHE` to directories
under `target/` because the default staticcheck cache is read-only.
Latest focused clippy and std/no_std tests also pass; the nine integration tests
complete in under one second.

The upper-bracket mutant also remained MISSED under the complete Rust suite
(26 seconds build, 41 seconds test); it remains explicitly unresolved.

Review follow-up: the negative-variance unit test now puts the equal-index branch
first, preserving its values while satisfying `clippy::if_not_else`. The 15 unit
tests and nine focused integration tests pass in 0.06 and 0.03 seconds respectively.
Two gate runs passed all preceding checks but stopped at the final XLL Wine harness:
`wineserver` cannot create `/run/user/1000/wine` on the read-only filesystem.
Setting `XDG_RUNTIME_DIR` to a writable directory under `target/` did not resolve it;
neither run reached `GATE GREEN`.
