# Compute a complete measurement uncertainty budget

Compute a GUM (JCGM 100) measurement uncertainty budget: estimate, sensitivities, combined standard uncertainty and expanded uncertainty in the output quantity unit.
```rust
fn main() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{Dual, Model, Scalar, uncertainty_budget};
    struct Product;
    impl Model<f64> for Product {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0] * x[1]
        }
    }
    let x = [2.0_f64, 3.0]; // Chosen length estimates in m; output area in m².
    let u = [0.1, 0.2]; // Chosen standard uncertainties in m.
    let nu = [f64::INFINITY; 2]; // Exactly known standard uncertainties.
    let mut work = [Dual::constant(0.0); 2];
    let mut c = [0.0; 2]; // Sensitivities will have units m²/m.
    let b = uncertainty_budget(&Product, &x, &u, &nu, None, 0.95, &mut work, &mut c)?;
    println!(
        "area = {} m²; u_c = {} m²; U = {} m²; c = {c:?} m",
        b.y, b.combined_standard_uncertainty, b.expanded_uncertainty
    );
    assert!((b.y - x[0] * x[1]).abs() <= f64::EPSILON);
    assert!((c[0] - x[1]).abs() <= f64::EPSILON);
    assert!((c[1] - x[0]).abs() <= f64::EPSILON);
    assert!(
        (b.expanded_uncertainty - b.coverage_factor * b.combined_standard_uncertainty).abs()
            <= f64::EPSILON
    );
    Ok(())
}
```

## Inputs

Y is the output unit; Xᵢ is input i's unit; n is the number of inputs. Both float types are supported.
| Name | Unit | Valid range and outside behavior |
|---|---|---|
| `model`, `x` | Y; Xᵢ | `Model<T>` using `Scalar<T>`; `x` nonempty and finite, else `InvalidInput`. Nonfinite model results give `NoValue`. |
| `u` | Xᵢ | Length n, finite and nonnegative; otherwise `InvalidInput`. |
| `nu` | 1 | Length n, positive finite or +∞; otherwise `InvalidInput`. |
| `r` | 1 | `None` for independent inputs; otherwise a finite row-major n×n symmetric correlation matrix, diagonal 1 and entries in [-1, 1]. Invalid matrices give `InvalidInput`. |
| `p` | 1 | Finite, strictly between 0 and 1; otherwise `InvalidInput`. |
| `work`, `c` | Work; Y/Xᵢ for `c` | Length n each; otherwise `InvalidInput`. Coefficients remain in `c`. |

## Errors

Correlation requires every `nu` to be +∞; a finite entry gives `InvalidInput` named `nu`. Correct named arguments before retrying. `NoValue` covers nonfinite results, negative propagated variance, or all-zero contributions with some finite degrees of freedom. Coverage iterations can return `NoConvergence`. `Error` is non-exhaustive; retain a fallback arm when matching it.

## Accuracy

The [validation report](../validation-report.json) records worst fixture errors of 1.452 (`f64`) and 0.3715 (`f32`) in each row's `eps * scale` units. These are measured maxima, not universal relative-error bounds. Each fixture sets its own bound. The [budget spec](../../spec/budget.yaml) uses an oracle chain with symbolic derivatives; it has no independent route X budget fixtures. See [validation limits](../../PLAN.md).

## Pitfalls

This is a first-order budget. A nonlinear model can need [second-order propagation](sensitivity-coefficients-and-second-order-uncertainty.md) or [Monte Carlo](monte-carlo-uncertainty-propagation.md). Supply standard uncertainties, not variances or expanded uncertainties. Finite `nu` selects Welch-Satterthwaite and Student t coverage; all-infinite `nu` selects normal coverage. `b.y` is the model at the input estimates, not a Monte Carlo mean.

## Related

[Guide index](index.md); [combine uncertainties](combine-standard-uncertainties.md); [effective degrees of freedom](welch-satterthwaite-degrees-of-freedom.md); [coverage factors](coverage-factors-and-expanded-uncertainty.md). API and ranges: [budget spec](../../spec/budget.yaml). Dependency setup: [README](../../README.md).
