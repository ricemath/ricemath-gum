Mutants not caught before this row: 21. Killed by this row: 2. Listed as equivalent: 16 (3 more are not killed and not proven equivalent; see "Not resolved").

Production code is unchanged. Tests: `tests/mutants_5_coverage_student_t.rs`. In this session the
`cargo mutants` command needed an approval that was not given, so each mutant below was applied by
hand, the tests were run, and the change was undone (step 1 of the row, second path).

## Killed

| Location | Mutation | Test that kills it |
|---|---|---|
| `second_order.rs:109`, `second_order_standard_uncertainty` | `<` to `<=` | `second_order_total_boundaries`: with `u = 0` the total is exactly 0 and the real code returns `Ok(0)`; the mutant returns an error. |
| `second_order.rs:109`, `second_order_standard_uncertainty` | `<` to `==` | `second_order_total_boundaries`: the zero total gives an error with the mutant; the model `x - x^3` at `x = 0`, `u = 2` has a negative total, and the test checks the reason "the second-order variance is negative" (the mutant gives the non-finite reason). |

## Equivalent mutants

| Location | Mutation | Code fact |
|---|---|---|
| `combine.rs:46`, `check_matrix` | `+` to `*` | `skip(i * 1)` adds only the comparison of the diagonal entry with itself, which is always equal because `check_all_finite` has rejected NaN. |
| `coverage.rs:316`, `region_tail` | `-` to `/` | This branch runs only for odd `m`, and for odd `m` the integer values `(m - 1) / 2` and `(m / 1) / 2` are equal. |
| `coverage.rs:420`, `coverage_region_factor` | `+=` to `*=` | `check_region_m` limits `m` to 1..=100, so the bracket loop stops at `hi <= 64` (see `docs/mutants/2-coverage.md`) and `doublings` never reaches the limit 200. |
| `coverage.rs:421`, `coverage_region_factor` | `>` to `==` | Same fact: at most a few doublings occur, so `doublings` is never 200 or more and `hi` stays finite. |
| `coverage.rs:421`, `coverage_region_factor` | `>` to `>=` | Same fact: `doublings` never reaches 200. |
| `coverage.rs:421`, `coverage_region_factor` | `\|\|` to `&&` | Same fact: both conditions are always false, so `\|\|` and `&&` give the same false. |
| `coverage.rs:444`, `coverage_region_factor` | `-` to `+` | The width test becomes always false, and when the original width test `(hi - lo) <= EPSILON * hi` is true the step test before it is already true (as in `docs/mutants/2-coverage.md`, 444:74). |
| `coverage.rs:444`, `coverage_region_factor` | `-` to `/` | Same fact: `hi / lo <= EPSILON * hi` is false for `0 <= lo < hi`, and the step test covers the width test. |
| `monte_carlo.rs:313`, `tolerance` | `>` to `>=` | If the first loop stops one power lower, the second loop (`10^(e+1) <= u`) raises `e` to the same largest `e` with `10^e <= u`, so the result is equal. |
| `monte_carlo.rs:375`, `monte_carlo_adaptive` | `<` to `<=` | `1 - p` is exact for `p` in `[0.5, 1)`, so `m * (1 - p)` is `N * 2^-53` (f64) or `N * 2^-24` (f32) with `N` a multiple of 10000; `100 * 2^53` and `100 * 2^24` are 800 and 1600 from the nearest multiple of 10000, more than the rounding half-width 64, so the product is never exactly 100 (and for `p < 0.5` it is at least 5000). |
| `normal.rs:113`, `normal_quantile` | `>` to `>=` | `p == 0.5` returns 0 at lines 110-111 before this line runs. |
| `student_t.rs:152`, `log_tail` | `>` to `>=` | When `log_ratio == 0` both branches give `lx = ly = -ln(2)` (the sign of zero in `-log_ratio` does not change the sum). |
| `student_t.rs:219`, `student_t_cdf` | `<` to `<=` | This line runs only for infinite `t`, which is never equal to 0. |
| `student_t.rs:222`, `student_t_cdf` | `>` to `>=` | For `t = 0` (or `-0`) `log_tail` gives `-ln(2)` and `exp(-ln(2))` is exactly 0.5, so `tail` and `1 - tail` are equal; `student_t_cdf_at_zero` checks the 0.5 bits for f64 and f32. |
| `student_t.rs:274`, `student_t_quantile` | `>` to `>=` | `hi` is a power of 4, and neither `f64::MAX` nor `f32::MAX` (as f64) is a power of 4, so `hi == MAX` never occurs. |
| `student_t.rs:301`, `student_t_quantile` | `<` to `<=` (`p < T::HALF`) | `p == 0.5` returns 0 at line 264 before this line runs. |

## Not resolved

These were applied by hand. A sweep of 180 000 calls (`normal_quantile` and `student_t_quantile`
for f64 and f32 on a grid of `p`, also `p * 1e-200`, and `student_t_cdf` on a grid of `t`) gave
the same bits as the real code. No input that shows a difference was found, and no proof of equality
is given.

| Location | Mutation | Why no test was found |
|---|---|---|
| `normal.rs:125`, `normal_quantile` | `<` to `<=` | When `residual == 0` the Newton step is 0 and the function returns before `lo` or `hi` is used, unless `cdf / density` is not finite (extreme tail only). |
| `normal.rs:136`, `normal_quantile` | `<` to `<=` | Needs a Newton point exactly equal to `hi`; none occurred in the sweep. |
| `student_t.rs:103`, `Wide::div` | `+` to `-` | `r.1` is the low word of a remainder that is already about one ulp of the quotient, so the change moves the result by about `2^-106` relative and did not change any rounded result. |

## Mutants with a test run over 120 seconds (7)

| Location | Mutation | Iteration limit? |
|---|---|---|
| `monte_carlo.rs:314`, `tolerance` | `-=` to `+=` | No limit. For `u < 1`, `10^e` only grows, so `while 10^e > u` never ends. |
| `monte_carlo.rs:314`, `tolerance` | `-=` to `/=` | No limit. `e /= 1` keeps `e`, so the loop never ends when `u < 1`. |
| `monte_carlo.rs:316`, `tolerance` | `<=` to `>` | No limit. `while 10^(e+1) > u { e += 1 }` never ends. |
| `monte_carlo.rs:317`, `tolerance` | `+=` to `*=` | No limit. `e *= 1` keeps `e` (and `0 * 1` stays 0), so the loop never ends when `10^(e+1) <= u`. |
| `monte_carlo.rs:317`, `tolerance` | `+=` to `-=` | No limit. `e` falls, so `10^(e+1) <= u` stays true. |
| `student_t.rs:273`, `student_t_quantile` | `*=` to `+=` | The only stop is `hi > T::MAX`; with steps of 4 that needs about `10^308 / 4` iterations, so there is no practical limit. |
| `student_t.rs:273`, `student_t_quantile` | `*=` to `/=` | No limit. `hi` falls to 0, `log_tail(0) = -ln(2)` is above the target `ln(q)` for `q < 0.5`, and `hi > T::MAX` is never true. |

The loops in `tolerance` (`monte_carlo.rs:313` and `:316`) and the bracket loop in
`student_t_quantile` (`student_t.rs:271`) have no iteration count of their own; they stop only
because the powers grow (the bracket loop also stops at `T::MAX`). The code is not changed in this row.
