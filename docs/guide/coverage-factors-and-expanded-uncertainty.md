# Compute coverage factors and expanded uncertainty

Compute a dimensionless GUM (JCGM 100) coverage factor and expanded measurement uncertainty in the measured quantity unit using symmetric Student t or normal coverage.

## Run the calculation

This complete program uses illustrative inputs. Run it with the local dependency described in the [README](../../README.md).

```rust
fn main() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{coverage_factor, coverage_probability, expanded_uncertainty};
    let uc = 0.1_f64; // Chosen combined standard uncertainty in m.
    let p = 0.95_f64; // Chosen central coverage probability, dimensionless.
    let nu = f64::INFINITY; // Normal coverage; finite positive nu selects Student t.
    let k = coverage_factor(p, nu)?;
    let expanded = expanded_uncertainty(uc, p, nu)?;
    let probability = coverage_probability(k, nu)?;
    println!("k = {k}; expanded uncertainty = {expanded} m; coverage = {probability}");
    assert!((expanded - k * uc).abs() <= f64::EPSILON);
    assert!((probability - p).abs() <= f64::EPSILON);
    Ok(())
}
```

## Inputs

The crate is unit-neutral: Y is the output unit; Xᵢ is input i's unit. Unit 1 means dimensionless.

| Name | Unit | Valid range and outside behavior |
|---|---|---|
| `p` | 1 | Finite, strictly between 0 and 1; otherwise `InvalidInput`. |
| `nu` | 1 | Positive finite value or +∞ (normal); otherwise `InvalidInput`. |
| `u_c` | Y | Finite and nonnegative; otherwise `InvalidInput`. |
| `k` | 1 | Nonnegative, not NaN; +∞ gives probability 1; otherwise `InvalidInput`. |

## Errors

Correct the named input for `InvalidInput`. `NoValue` means no representable finite result, including overflow in U = k u_c. Quantile iterations can return `NoConvergence`; propagate it rather than assigning a default factor. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json) maximum fixture error in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `coverage_factor` | 11.48 | 2.120 |
| `expanded_uncertainty` | 1.223 | 1.363 |
| `coverage_probability` | 2.589 | 0.3755 |

These measured maxima are not universal relative-error bounds. Each fixture sets its own bound. See [validation limits](../../PLAN.md).

## Pitfalls

Pass central coverage probability, not a one-sided CDF probability. Expanded uncertainty has the same unit as `u_c`; `k` has no unit. Do not expand an already expanded uncertainty. In `f32`, probabilities near an endpoint can round outside the permitted open interval. Coverage uses a symmetric distribution assumption, not an arbitrary model output interval.

## Related

[Compute quantiles](normal-and-student-t-quantiles.md); [effective degrees of freedom](welch-satterthwaite-degrees-of-freedom.md); [combine uncertainties](combine-standard-uncertainties.md). API and ranges: [coverage spec](../../spec/coverage.yaml).
