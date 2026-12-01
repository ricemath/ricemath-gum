# Combine standard uncertainties with correlation or covariance

Compute combined standard uncertainty by first-order GUM (JCGM 100) propagation, in the output quantity unit, from sensitivities and standard uncertainties.

## Run the calculation

This complete program uses illustrative inputs. Run it with the local dependency described in the [README](../../README.md).

```rust
fn main() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{combined_standard_uncertainty, combined_standard_uncertainty_correlated,
        combined_standard_uncertainty_covariance};
    let c = [1.0_f64, 1.0]; // Add two lengths: sensitivities in m/m.
    let u = [0.1, 0.2]; // Chosen standard uncertainties in m.
    let r = [1.0, 0.0, 0.0, 1.0]; // Independent inputs, row-major.
    let v = [u[0] * u[0], 0.0, 0.0, u[1] * u[1]]; // m².
    let uc = combined_standard_uncertainty(&c, &u)?;
    let correlated = combined_standard_uncertainty_correlated(&c, &u, &r)?;
    let covariance = combined_standard_uncertainty_covariance(&c, &v)?;
    println!("u_c = {uc} m; identity correlation = {correlated} m; covariance = {covariance} m");
    assert!((uc - correlated).abs() <= f64::EPSILON);
    assert!((uc - covariance).abs() <= f64::EPSILON);
    Ok(())
}
```

## Inputs

The crate is unit-neutral: Y is the output unit; Xᵢ is input i's unit. Unit 1 means dimensionless.

| Name | Unit | Valid range and outside behavior |
|---|---|---|
| `c` | Y/Xᵢ | Nonempty, finite; otherwise `InvalidInput`. |
| `u` | Xᵢ | Same length as `c`, finite and nonnegative; otherwise `InvalidInput`. |
| `r` | 1 | Finite row-major n×n, symmetric, diagonal 1, entries in [-1, 1]; otherwise `InvalidInput`. |
| `v` | Xᵢ Xⱼ | Finite row-major n×n, symmetric, nonnegative diagonal; otherwise `InvalidInput`. |

## Errors

Check `InvalidInput { name, reason }` and correct the named slice or matrix. `NoValue` means negative propagated variance or overflow: review the matrix and quantity scale before retrying. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json) maximum fixture error in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `combined_standard_uncertainty` | 0.3181 | 0.2670 |
| `combined_standard_uncertainty_correlated` | 0.2844 | 0.1676 |
| `combined_standard_uncertainty_covariance` | 0.3565 | 0.4147 |

These measured maxima are not universal relative-error bounds. Each fixture sets its own bound. See [validation limits](../../PLAN.md).

## Pitfalls

Use standard uncertainties, not expanded uncertainties. Sensitivities carry Y/Xᵢ; all terms must produce the same Y. Matrix checks do not certify positive semidefiniteness. Full negative correlation can cancel to zero. `f32` has less representable range; scaled sums cannot prevent every overflow.

## Related

[Compute sensitivities](sensitivity-coefficients-and-second-order-uncertainty.md); [compute coverage](coverage-factors-and-expanded-uncertainty.md). API and ranges: [combine spec](../../spec/combine.yaml).
