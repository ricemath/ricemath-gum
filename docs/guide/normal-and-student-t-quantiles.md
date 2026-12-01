# Compute normal and Student t probabilities and quantiles

Compute dimensionless standard normal and Student t cumulative probabilities and inverse CDF quantiles, including positive real Student t degrees of freedom.

## Run the calculation

This complete program uses illustrative inputs. Run it with the local dependency described in the [README](../../README.md).

```rust
fn main() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{normal_cdf, normal_quantile, student_t_cdf, student_t_quantile};
    let p = 0.5_f64; // Cumulative probability, dimensionless.
    let nu = 1.0_f64; // Degrees of freedom, dimensionless.
    let z = normal_quantile(p)?;
    let t = student_t_quantile(p, nu)?;
    let normal_probability = normal_cdf(z)?;
    let t_probability = student_t_cdf(t, nu)?;
    println!("normal quantile = {z}; t quantile = {t}; CDFs = {normal_probability}, {t_probability}");
    assert!((normal_probability - p).abs() <= f64::EPSILON);
    assert!((t_probability - p).abs() <= f64::EPSILON);
    Ok(())
}
```

## Inputs

The crate is unit-neutral: Y is the output unit; Xᵢ is input i's unit. Unit 1 means dimensionless.

| Name | Unit | Valid range and outside behavior |
|---|---|---|
| `z`, `t` | 1 | Any non-NaN value; infinities give limiting probabilities; NaN gives `InvalidInput`. |
| `p` | 1 | Finite, strictly between 0 and 1; otherwise `InvalidInput`. |
| `nu` | 1 | Finite and positive, not necessarily integer; otherwise `InvalidInput`. |

## Errors

Correct the named domain for `InvalidInput`. A t quantile that overflows returns `NoValue`. Iterative distribution calculations can return `NoConvergence`; retain that error instead of treating a failed result as a probability. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json) maximum fixture error in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `normal_cdf` | 0.4668 | 0.3826 |
| `normal_quantile` | 0.9919 | 1.463 |
| `student_t_cdf` | 12.30 | 0.4756 |
| `student_t_quantile` | 19.65 | 0.3914 |

These measured maxima are not universal relative-error bounds. Each fixture sets its own bound. See [validation limits](../../PLAN.md).

## Pitfalls

CDF probability is one-sided, not central coverage. Standardize a physical value before passing it as `z` or `t`; these functions take no location or scale. Student t rejects infinite `nu`; use normal functions for that limit. With `f32`, a tail probability can round to an excluded endpoint before the call.

## Related

[Compute central coverage](coverage-factors-and-expanded-uncertainty.md); [effective degrees of freedom](welch-satterthwaite-degrees-of-freedom.md). API and ranges: [normal](../../spec/normal.yaml), [Student t](../../spec/student_t.yaml) specs.
