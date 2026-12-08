Previously missed: 8; killed by this row: 0; equivalent: 8; timeout: 1 (not counted in the 8).

All eight missed mutants are equivalent: no input can make the changed code give a result, an error
or a step count that differs from the real code. `tests/mutants_7_coverage_monte_carlo.rs` checks the
reachability facts that the bracket entries depend on. `src/monte_carlo.rs` `mutant_tests::tolerance_at_exact_decimal_orders`
already tests `tolerance` at exact powers of ten.

| Location | Function | Mutation | Reason |
|---|---|---|---|
| src/coverage.rs:355:26 | `region_tail` | `-` to `/` | The odd branch runs only for odd `m`, and for odd `m` the integer value `(m / 1) / 2` equals `(m - 1) / 2`. |
| src/coverage.rs:471:19 | `coverage_region_factor` | `+=` to `*=` | The bracket stops by `hi = 64` (six doublings) for every valid `p` and `m` because the tail at `k = 64` is below the smallest `q = 1 - p` (test `region_probability_at_radius_64_rounds_to_one`), so the limit of 200 doublings is never reached. |
| src/coverage.rs:472:22 | `coverage_region_factor` | `>` to `==` | Same fact: `doublings` never exceeds 6, so `doublings > 200`, `== 200` and `>= 200` are all false. |
| src/coverage.rs:472:22 | `coverage_region_factor` | `>` to `>=` | Same fact: `doublings` never exceeds 6, so the comparison is false in both forms. |
| src/coverage.rs:472:28 | `coverage_region_factor` | `\|\|` to `&&` | Same fact: `hi <= 64` stays finite and `doublings <= 6`, so both operands are false and `\|\|` and `&&` both give false. |
| src/coverage.rs:495:74 | `coverage_region_factor` | `-` to `+` | The second stop clause is implied by the first: after the bracket update `x` and `next` both lie in `[lo, hi]`, so `hi - lo <= eps * hi` gives `\|next - x\| <= eps * hi <= 2 * eps * next` (the multiplications by powers of two and the Sterbenz subtraction are exact), so removing the clause changes no result. |
| src/coverage.rs:495:74 | `coverage_region_factor` | `-` to `/` | Same fact: the second clause never decides the stop alone, so replacing it with the always-false `hi / lo <= eps * hi` (for `hi < 1 / eps`) changes no result. |
| src/monte_carlo.rs:329:31 | `tolerance` | `>` to `>=` | When `u` is exactly `10^e` the first loop decrements `e` once more and the second loop (`10^(e+1) <= u`) increments it back, so the final exponent is the same. |

## Timeout

| Location | Function | Mutation | Iteration limit |
|---|---|---|---|
| src/monte_carlo.rs:330:11 | `tolerance` | `-=` to `/=` | No. The loop `while 10^e > u { e -= 1 }` has no iteration limit; with `e /= 1` the exponent stays 0, so for any `u < 1` the loop never ends. The real code ends because `u` is finite and positive, so `10^e` falls below `u` after at most about 330 steps. |
