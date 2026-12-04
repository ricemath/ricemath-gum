Previously not caught: 38; killed by this row: 31; equivalent: 7.

The tests use exact integer/rank cases, closed beta and Cauchy identities, and
independently generated quantile values in `tests/fixtures/values.tsv`.
Production code and fixture data are unchanged. Locations below use the packet's
line numbers, which still match the production functions.

## Equivalent mutations

| Location | Mutation | Code fact |
|---|---|---|
| `student_t.rs:103:36`, `Wide::div` | `+` to `-` | The normalized residual has a low component of at most half an ulp of its high component, so adding or subtracting it rounds to the same high component (including an even tie). |
| `student_t.rs:152:33`, `log_tail` | `>` to `>=` | At `log_ratio = 0`, both branches return the same pair `(-ln(2), -ln(2))`. |
| `student_t.rs:219:27`, `student_t_cdf` | `<` to `<=` | This comparison runs only for infinities, which cannot equal zero. |
| `student_t.rs:222:28`, `student_t_cdf` | `>` to `>=` | At either signed zero the tail is exactly one half and subtracting it from one preserves those bits. |
| `student_t.rs:274:15`, `student_t_quantile` | `>` to `>=` | Before clamping, `hi` is a power of four, and neither type's finite maximum is a power of four. |
| `student_t.rs:301:43`, `student_t_quantile` | `<` to `<=` | Probability one half returns zero before the final sign comparison. |
| `summary.rs:356:19`, `coverage_counts` | `>` to `>=` | When `q == m`, the later `r < 1` check rejects the zero gap anyway. |

## Timeout loop audit

| Location | Mutation | Iteration limit and termination |
|---|---|---|
| `student_t.rs:273:12` | `*=` to `+=` | The bracket loop has no iteration counter; adding four eventually rounds back to the same `hi`, so the loop can stall forever before reaching the type maximum. |
| `student_t.rs:273:12` | `*=` to `/=` | The bracket loop has no iteration counter; `hi` shrinks to zero and can remain there forever. |
| `summary.rs:341:14` | `<` to `<=` | The binary search has no iteration counter; at `lo == hi` its midpoint can repeat forever. |
| `summary.rs:342:22` | `-` to `/` | The binary search has no iteration counter; this mutation can divide by zero or lose interval shrinkage. |
| `summary.rs:342:28` | `-` to `+` | The binary search has no iteration counter; addition can overflow or move the midpoint outside the interval. |
| `summary.rs:342:34` | `/` to `%` | The binary search has no iteration counter; a midpoint of `hi` can leave the interval unchanged. |
| `summary.rs:346:22` | `-` to `+` | The binary search has no iteration counter; `hi` can increase, overflow, or repeat rather than shrink. |
| `summary.rs:346:22` | `-` to `/` | The binary search has no iteration counter; `hi = mid / 1` can repeat when the lower endpoint does not advance. |

The original binary search terminates because each update strictly shrinks its
integer interval, requiring at most 32 iterations; the mutated loops lack an
independent safety cap. The fraction and Newton loops have explicit limits of
1000 and 200 iterations respectively. No loop implementation was changed.

## Verification

The final cargo-mutants 27.1.0 packet-location sweep tested 49 mutations:
**34 caught** (31 listed survivors plus three neighboring operators), **seven
MISSED** (the equivalent mutations above), and **eight TIMEOUT**. It used two
workers, an eight-second timeout, and the library plus the new integration test.
The broader 579-mutation sweep was started and stopped for the session limit;
its additional survivors at `166:25`, `271:29`, and `295:30` were caught in
subsequent focused runs. Every reported MISSED location is accounted for here.

An accuracy issue was also observed at `student_t_quantile(0.0001, 3e17)`:
`log_tail` near lines 162–172 rounds `x` to one, selects the complementary
calculation, and loses tail precision; the quantile differs from its normal-limit
reference by about `2e-12`, while the finite-degree correction is below one ulp.
Production code is unchanged; this requires a separate implementation row.

The large-degree exact-bit references were independently checked at 85 decimal
digits: integrate the normal density by its alternating power series, use Machin's
arctangent identity for pi, and add `(t^3+t)/(4 nu)` to the normal inverse.
Each root lies within 0.45 ulp of its dyadic reference; remaining corrections are
below `1e-30`. The tests require neither decimal arithmetic nor a new fixture.

Final focused Rust tests and clippy pass; the 10 integration tests finish together
in 0.31 seconds. The project gate is completing its language-binding checks.
