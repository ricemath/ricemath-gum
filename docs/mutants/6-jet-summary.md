Previously missed: 3; killed: 1; equivalent: 2.

Production code is unchanged. The new tests are in `tests/mutants_6_jet_summary.rs`.

## Killed

| Location | Mutation | Test |
|---|---|---|
| `jet.rs:131`, `<impl Scalar<T> for Jet<T>>::sqrt` | `*` to `+` | `jet_sqrt_third_order_coefficient_*`: the `s^3` coefficient of `sqrt(a + s)` is `1 / (16 a^(5/2))`, exactly `1/512` at `a = 4` and `2` at `a = 1/4`; the mutant divides by `2 + a` and gives other bits. |

Check done by hand: with `T::TWO * a` changed to `T::TWO + a`, all three tests fail, and with the real code they pass.

## Equivalent mutants

| Location | Mutation | Code fact |
|---|---|---|
| `summary.rs:356`, `coverage_counts` | `>` to `>=` | The only new case is `q == m`, and for it `gap = 0` gives `r = 0`, so the later `r < 1` check returns the same `invalid("values", "too few values for p")` error. |
| `welch.rs:112`, `effective_degrees_of_freedom` | `+` to `-` | `s` is used only as `s * s`, and `s - q` from zero gives exactly `-(sum of q)` (negation is exact in floating point), so `(s * s) / d` has the same bits. |

## Timeout audit

The loop in `u32_floor` (`summary.rs:341` to `349`) is `while lo < hi` and has no iteration counter.
The real code stops because each step makes the interval `[lo, hi]` strictly smaller (at most 32 steps).

| Location | Mutation | Iteration limit |
|---|---|---|
| `summary.rs:341`, `u32_floor` | `<` to `<=` | None: at `lo == hi` the value `mid = hi` satisfies `f64(mid) <= v`, so `lo = mid` changes nothing and the loop never ends. |
| `summary.rs:342`, `u32_floor` | `-` to `/` (col 22) | None: for `v >= 2` the first step gives `lo = 2`, and then `mid = hi / ((hi - lo) / 2)` stays `2`, so the state does not change; for `v < 2` it divides by zero. |
| `summary.rs:342`, `u32_floor` | `-` to `+` (col 28) | None: `mid = hi - (hi + lo) / 2` can be lower than `lo`, so `lo` can move back and the interval does not always become smaller (or `hi + lo` overflows). |
| `summary.rs:342`, `u32_floor` | `/` to `%` | Finite but slow: `mid` is `hi` or `hi - 1`, so each step makes the interval smaller by one or two, up to about `2^32` steps. |
| `summary.rs:346`, `u32_floor` | `-` to `+` | None: with `hi = lo + 2` and `f64(lo + 1) > v`, `mid = lo + 1` sets `hi = lo + 2` again, so the state does not change. |
| `summary.rs:346`, `u32_floor` | `-` to `/` | None: with `hi = lo + 1` and `f64(hi) > v`, `mid = hi` sets `hi = mid / 1 = hi`, so the state does not change. |

Five of the six changed lines can make the loop run with no limit; the real code has no such fault,
so no code change is made in this row.

## Validation

The full `cargo mutants` command of the row was not run in this session (the command was not
permitted in the work environment); the killed mutant was checked by hand as written above.
`cargo test --offline -p ricemath-gum --test mutants_6_jet_summary`: 3 passed in 0.00 s.
