Mutants not caught before this row: 20. Killed by this row: 1. Listed as equivalent: 18. One accuracy defect remains observable and is reported below.

Production code is unchanged. The integration checks are in
`tests/mutants_13_coverage_student_t.rs`; the division regression is in the
`student_t::mutant_tests` unit module. Locations refer to the supplied original list.

## Killed mutant

| Location | Mutation | Test and independent reference |
|---|---|---|
| `student_t.rs:103:36`, `Wide::div` | `+` to `-` | `division_rounds_a_power_of_two_residual_upward` checks both quotient words against exact rational arithmetic, with one low-word ulp allowed. |

For normalized inputs `(7, 2^-51)` and `(5, -2^-104)`, the exact quotient is
`((7 * 2^51 + 1) * 2^53) / (5 * 2^104 - 1)`.
Rounding gives high word `0x3ff6666666666667`; subtracting that high word from the
exact rational and rounding gives low word `0xbc89999999999997`.
The original division gives low word ending `998` (one ulp error), while the mutant
gives `99c` (five ulps error). The bound is `2^-107`, one ulp at that magnitude.
These are derived dyadic values, not hand-entered fixture data.

## Equivalent mutants (18)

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

| `normal.rs:137:21`, `normal_quantile` | `<` to `<=` | Only a zero residual changes the bracket choice, and the finite zero Newton step immediately returns the same x before either bracket endpoint is used. |

The normal residual comparison changes only at zero. In the solver's negative
bracket, a nonzero rounded CDF at that root has a positive density and a finite
CDF/density ratio; the zero step satisfies the stopping test. The midpoint early
return also prevents a zero root reaching this code. Boundary checks cover the
median and adjacent probabilities, Cauchy unit radii, clamped t tails, and invalid
summary ranks. Existing tests cover the bracket and decimal tolerance facts.

## Observable accuracy defect (not equivalent)

| Location | Mutation | Finding |
|---|---|---|
| `normal.rs:148:67`, `normal_quantile` | `<` to `<=` | For subnormal f32 probabilities with bits 5989 and 5929 the existing regression records four ulps of error in the original and zero in the mutant, so requiring the less accurate bits would enshrine a defect. |

`tests/mutants_8_coverage_student_t.rs` exercises those inputs against the f64
quantile; this row leaves the production solver unchanged as required.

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
| `student_t.rs:283:12`, `student_t_quantile` | `*=` to `+=` | No iteration limit; adding 4 eventually rounds to the unchanged endpoint long before MAX, so the loop can stall. |
| `student_t.rs:283:12`, `student_t_quantile` | `*=` to `/=` | No limit. `hi` falls to 0, `log_tail(0) = -ln(2)` is above the target `ln(q)` for `q < 0.5`, and `hi > T::MAX` is never true. |
| `summary.rs:388:14`, `u32_floor` | `<` to `<=` | No limit. At `lo == hi`, `mid = hi` and `f64(mid) <= v`, so `lo = mid` changes nothing. |
| `summary.rs:389:22`, `u32_floor` | `-` to `/` | No limit. For `v >= 2` the state stops changing at `lo = 2`; for `v < 2` it divides by zero. |
| `summary.rs:389:28`, `u32_floor` | `-` to `+` | No limit. `mid = hi - (hi + lo) / 2` can fall below `lo`, so the interval does not always shrink (or `hi + lo` overflows). |
| `summary.rs:389:34`, `u32_floor` | `/` to `%` | Finite but slow: `mid` is `hi` or `hi - 1`, so the interval shrinks by one or two per step, up to about `2^32` steps. |
| `summary.rs:393:22`, `u32_floor` | `-` to `+` | No limit. With `hi = lo + 2` and `f64(lo + 1) > v`, `mid = lo + 1` sets `hi = lo + 2` again. |
| `summary.rs:393:22`, `u32_floor` | `-` to `/` | No limit. With `hi = lo + 1` and `f64(hi) > v`, `mid = hi` sets `hi = hi / 1 = hi`. |


There is no explicit iteration counter in the loops at `monte_carlo.rs:329-334`,
`student_t.rs:281-293`, or `summary.rs:388-395`. Normal code terminates by monotone
exponent, bracket or integer-interval progress; the mutations can destroy that
progress. Integer overflow can panic in checked builds rather than terminate
successfully. In particular, adding four to a sufficiently large f64 bracket
endpoint eventually rounds back to the same endpoint, so even the t `*=` to `+=`
mutant can stall forever; its MAX check is not an iteration bound.

## Validation

Focused unit and integration tests passed (22 unit tests in 0.58 s, four integration
tests in 0.05 s); the final normalized division test also passed in 0.00 s.
Formatting, clippy and Rust lint checks passed on the first gate attempt, which
then failed at C compilation because /tmp was full. A retry uses TMPDIR under
target on the checkout disk. The full mutation command was attempted repeatedly;
after the TMPDIR retry its unmutated baseline passed in 444 s build + 184 s test.
The complete 1254-mutant run exceeds the session budget and is requested in
NEEDS_INPUT.json. No completed full-run survivor list is claimed here.
The targeted mutation baseline passed (878 s build + 1 s test), but its mutation
verdicts did not finish before the session limit. The killed division case was
verified separately by applying the operator change to the repository arithmetic
in a disposable harness; the real regression passed. The gate retry and full
Rust suite also did not complete before the session limit; no GATE GREEN result
is claimed. All long-running checks were interrupted before handing back.
