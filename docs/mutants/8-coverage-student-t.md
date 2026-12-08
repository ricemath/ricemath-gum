Mutants not caught before this row: 20. Killed by this row: 0. Listed as equivalent: 17 (3 more are not killed and not proven equivalent; see "Not resolved").

Production code is unchanged. Test: `tests/mutants_8_coverage_student_t.rs`. Most of these mutants were
already analysed by `docs/mutants/3-student-t-summary.md`, `4-combine-coverage.md`, `5-coverage-student-t.md`,
`6-jet-summary.md` and `7-coverage-monte-carlo.md` (older line numbers there). This row checks those reasons
against the current code. The full cargo-mutants run (1254 mutants, 33 s test timeout) did not fit the
session, so this row ran cargo-mutants on the 20 listed lines only and applied the open mutants by hand.

## Equivalent mutants (17)

| Location | Mutation | Why the mutant gives the same result |
|---|---|---|
| `combine.rs:46:55`, `check_matrix` | `+` to `*` | `skip(i * 1)` only adds the comparison of the diagonal entry with itself, which is always equal because `check_all_finite` has already rejected NaN. |
| `coverage.rs:355:26`, `region_tail` | `-` to `/` | This branch runs only for odd `m`, and for odd `m` the integer values `(m - 1) / 2` and `(m / 1) / 2` are equal. |
| `coverage.rs:471:19`, `coverage_region_factor` | `+=` to `*=` | `check_region_m` limits `m` to 1..=100, so the bracket loop stops at `hi <= 64` after at most six doublings and the counter never decides anything (test in `tests/mutants_7_coverage_monte_carlo.rs`). |
| `coverage.rs:472:22`, `coverage_region_factor` | `>` to `==` | Same fact: `doublings` never exceeds 6, so `> 200` and `== 200` are both false. |
| `coverage.rs:472:22`, `coverage_region_factor` | `>` to `>=` | Same fact: `doublings` never reaches 200. |
| `coverage.rs:472:28`, `coverage_region_factor` | `\|\|` to `&&` | Same fact: `hi <= 64` is finite and `doublings <= 6`, so both operands are false and `\|\|` and `&&` both give false. |
| `coverage.rs:495:74`, `coverage_region_factor` | `-` to `+` | After the bracket update `x` and `next` both lie in `[lo, hi]`, so when `hi - lo <= EPSILON * hi` is true the step test `\|next - x\| <= 2 EPSILON next` before it is already true; the always-false `hi + lo <= EPSILON * hi` changes nothing. |
| `coverage.rs:495:74`, `coverage_region_factor` | `-` to `/` | Same fact: the width clause never decides the stop alone, and `hi / lo <= EPSILON * hi` is false for `0 <= lo < hi <= 64`. |
| `monte_carlo.rs:329:31`, `tolerance` | `>` to `>=` | At `u == 10^e` the first loop decrements `e` once more and the second loop (`10^(e+1) <= u`) increments it back, so the final exponent is the same (unit test `tolerance_at_exact_decimal_orders`). |
| `monte_carlo.rs:397:41`, `monte_carlo_adaptive` | `<` to `<=` | No multiple of 10 000 and representable `p` in either float type makes the rounded `m * (1 - p)` exactly 100 (unit test `batch_tail_equality_is_unreachable`). |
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
| `normal.rs:137:21`, `normal_quantile` | `<` to `<=` | No input found: 3 000 000 random `p` (one third scaled down to `2^-1023`) in `f64` and `f32` gave the same result bits. At `residual == 0` the step is 0 and the function returns before `lo` or `hi` is used, unless `cdf / density` is not finite. |
| `student_t.rs:103:36`, `Wide::div` | `+` to `-` | No input found: 20 000 000 random exact quotients `(b0 * Q) / b0` gave the same two words. In `f64`, `r.0 ± r.1` rounds to `r.0` because the residual is normalized; only a power-of-two `r.0` with a half-ulp `r.1` can differ, and none was produced. |
| `normal.rs:148:67`, `normal_quantile` | `<` to `<=` | Can be told apart, but only where the real code is less accurate: at `f32` `p = 8.392791e-42` and `8.308665e-42` (subnormal) the real result is 4 ulps from the `f64` quantile rounded to `f32` and the mutant result is 0 ulps from it. A test that kills the mutant would require the less accurate bits, so none is written. `tests/mutants_8_coverage_student_t.rs` checks that these two results stay within 4.5 `f32` ulps of the `f64` reference. |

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
