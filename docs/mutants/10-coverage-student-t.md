Mutants not caught before this row: 20. Killed by this row: 0. Listed as equivalent: 17 (3 more are not killed and not proven equivalent; see "Not resolved").

Production code is unchanged. Test: `tests/mutants_10_coverage_student_t.rs`. The six source files have
not changed since `docs/mutants/8-coverage-student-t.md` was written, so the line and column numbers of the
list are still correct; this row read each location again against the current code. The new tests put an
input exactly at the boundary that each equivalent mutant moves (`t = ±0`, `t = ±inf`, `p = 1/2`, the
symmetric pair `p = 1/4` and `3/4`, `m = 1` and `m = 100`, a quantile above `f32::MAX`) and check the result
bits or the error value. They pass with the real code and they also pass with each equivalent mutant,
because the mutant does not change those results; they guard the facts named in the table.

The cargo-mutants command of the task could not be run in this session (the command needed an approval
that the session cannot get), so no new MISSED list was made. The list of the task is used.

## Equivalent mutants (17)

| Location | Mutation | Why the mutant gives the same result |
|---|---|---|
| `combine.rs:46:55`, `check_matrix` | `+` to `*` | `skip(i * 1)` only adds the comparison of the diagonal entry with itself, which is always equal because `check_all_finite` has already rejected NaN. |
| `coverage.rs:355:26`, `region_tail` | `-` to `/` | This branch runs only for odd `m`, and for odd `m` the integer values `(m - 1) / 2` and `(m / 1) / 2` are equal. |
| `coverage.rs:471:19`, `coverage_region_factor` | `+=` to `*=` | `check_region_m` limits `m` to 1..=100, so the bracket loop stops at `hi <= 64` after at most six doublings and the counter never decides anything. |
| `coverage.rs:472:22`, `coverage_region_factor` | `>` to `==` | Same fact: `doublings` never exceeds 6, so `> 200` and `== 200` are both false. |
| `coverage.rs:472:22`, `coverage_region_factor` | `>` to `>=` | Same fact: `doublings` never reaches 200. |
| `coverage.rs:472:28`, `coverage_region_factor` | `\|\|` to `&&` | Same fact: `hi <= 64` is finite and `doublings <= 6`, so both operands are false and `\|\|` and `&&` both give false. |
| `coverage.rs:495:74`, `coverage_region_factor` | `-` to `+` | After the bracket update `x` and `next` both lie in `[lo, hi]`, so when `hi - lo <= EPSILON * hi` is true the step test before it is already true; the always-false `hi + lo <= EPSILON * hi` changes nothing. |
| `coverage.rs:495:74`, `coverage_region_factor` | `-` to `/` | Same fact: the width clause never decides the stop alone, and `hi / lo <= EPSILON * hi` is false for `0 <= lo < hi <= 64`. |
| `monte_carlo.rs:329:31`, `tolerance` | `>` to `>=` | At `u == 10^e` the first loop decrements `e` once more and the second loop (`10^(e+1) <= u`) increments it back, so the final exponent is the same. |
| `monte_carlo.rs:397:41`, `monte_carlo_adaptive` | `<` to `<=` | No multiple of 10 000 and representable `p` in either float type makes the rounded `m * (1 - p)` exactly 100. |
| `normal.rs:125:19`, `normal_quantile` | `>` to `>=` | The only new case is `p == 0.5`, which returns 0 at line 122 before this line runs. |
| `student_t.rs:152:33`, `log_tail` | `>` to `>=` | At `log_ratio == 0` both branches give `lx = ly = -ln(2)`. |
| `student_t.rs:224:27`, `student_t_cdf` | `<` to `<=` | This line runs only for infinite `t`, which is never equal to 0. |
| `student_t.rs:227:28`, `student_t_cdf` | `>` to `>=` | At `t = ±0` the tail is exactly 0.5 (`exp(-ln 2)`), so `tail` and `1 - tail` have the same bits. |
| `student_t.rs:284:15`, `student_t_quantile` | `>` to `>=` | Before the clamp `hi` is a power of 4, and neither `f64::MAX` nor `f32::MAX` is a power of 4, so `hi == MAX` never occurs. |
| `student_t.rs:311:43`, `student_t_quantile` | `<` to `<=` | `p == 0.5` returns 0 at line 273 before this line runs. |
| `summary.rs:403:19`, `coverage_counts` | `>` to `>=` | The only new case is `q == m`, and then `gap = 0` gives `r = 0`, so the later `r < 1` check returns the same `invalid("values", "too few values for p")` error. |

## Not resolved (3)

| Location | Mutation | Finding |
|---|---|---|
| `normal.rs:137:21`, `normal_quantile` | `<` to `<=` | At `residual == 0` the step is `0 * (cdf / density)`; when that is finite it is 0, the stop test `0 <= tolerance * \|x\|` is true and the function returns before `lo` or `hi` is used. The step is not finite only when `density` rounds to 0, and there the Mills bound `cdf < density / \|x\|` makes an accurate `cdf` 0 too, so `residual` is `-inf`, not 0. This depends on the accuracy of `normal_cdf` in the far tail, not on one line of code, so it is not listed as equivalent. |
| `student_t.rs:103:36`, `Wide::div` | `+` to `-` | `r` is normalized, so `\|r.1\| <= ulp(r.0) / 2` and `r.0 ± r.1` rounds to `r.0` except when `r.0` is a power of two; then the change of the quotient is near `2^-104` of `q`, below the accuracy of the double-word sums, and the result of `fraction` is rounded to one `f64`. A test that kills it would pin the bits of a private helper, which copies the formula. |
| `normal.rs:148:67`, `normal_quantile` | `<` to `<=` | Can be told apart, but only where the real code is less accurate: at `f32` `p = 8.392791e-42` and `8.308665e-42` (subnormal) the real result is 4 ulps from the `f64` quantile rounded to `f32` and the mutant is 0 ulps from it. A killing test would require the less accurate bits; `tests/mutants_8_coverage_student_t.rs` keeps both within 4.5 `f32` ulps. |

## Mutants with a test run over 120 seconds (13)

None of these loops has an iteration counter. Each mutant can make its loop run with no practical limit.
The code is not changed in this row.

| Location | Mutation | Iteration limit? |
|---|---|---|
| `monte_carlo.rs:330:11`, `tolerance` | `-=` to `+=` | No limit. For `u < 1`, `10^e` only grows, so `while 10^e > u` never ends. |
| `monte_carlo.rs:330:11`, `tolerance` | `-=` to `/=` | No limit. `e /= 1` keeps `e`, so the loop never ends when `u < 1`. |
| `monte_carlo.rs:332:35`, `tolerance` | `<=` to `>` | No limit. `while 10^(e+1) > u { e += 1 }` never ends while `10^(e+1)` stays above `u`. |
| `monte_carlo.rs:333:11`, `tolerance` | `+=` to `*=` | No limit. `e *= 1` keeps `e`, so the loop never ends when `10^(e+1) <= u`. |
| `monte_carlo.rs:333:11`, `tolerance` | `+=` to `-=` | No limit. `e` falls, so `10^(e+1) <= u` stays true. |
| `student_t.rs:283:12`, `student_t_quantile` | `*=` to `+=` | The only stop is `hi > T::MAX`; with steps of 4 that needs about `10^308 / 4` iterations, so there is no practical limit. |
| `student_t.rs:283:12`, `student_t_quantile` | `*=` to `/=` | No limit. `hi` falls to 0, `log_tail(0) = -ln(2)` is above the target `ln(q)` for `q < 0.5`, and `hi > T::MAX` is never true. |
| `summary.rs:388:14`, `u32_floor` | `<` to `<=` | No limit. At `lo == hi`, `mid = hi` and `f64(mid) <= v`, so `lo = mid` changes nothing. |
| `summary.rs:389:22`, `u32_floor` | `-` to `/` | No limit. For `v >= 2` the state stops changing at `lo = 2`; for `v < 2` it divides by zero. |
| `summary.rs:389:28`, `u32_floor` | `-` to `+` | No limit. `mid = hi - (hi + lo) / 2` can fall below `lo`, so the interval does not always shrink (or `hi + lo` overflows). |
| `summary.rs:389:34`, `u32_floor` | `/` to `%` | Finite but slow: `mid` is `hi` or `hi - 1`, so the interval shrinks by one or two per step, up to about `2^32` steps. |
| `summary.rs:393:22`, `u32_floor` | `-` to `+` | No limit. With `hi = lo + 2` and `f64(lo + 1) > v`, `mid = lo + 1` sets `hi = lo + 2` again. |
| `summary.rs:393:22`, `u32_floor` | `-` to `/` | No limit. With `hi = lo + 1` and `f64(hi) > v`, `mid = hi` sets `hi = hi / 1 = hi`. |

Locations with a loop that can run with no limit under a mutant: `monte_carlo.rs:328-334` (`tolerance`),
`student_t.rs:281-293` (`student_t_quantile` bracket loop) and `summary.rs:387-395` (`u32_floor`).
