# Compute sensitivity coefficients and second-order uncertainty

Compute sensitivity coefficients by dual-number automatic differentiation and second-order GUM standard uncertainty for independent normal inputs, in the output quantity unit.

## Run the calculation

This complete program uses illustrative inputs. Run it with the local dependency described in the [README](../../README.md).

```rust
fn main() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{Dual, Jet, Model, Scalar, mixed_derivatives,
        second_order_standard_uncertainty, sensitivity_coefficients};
    struct Product;
    impl Model<f64> for Product {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S { x[0] * x[1] }
    }
    let x = [0.0_f64, 0.0]; // Two length estimates in m.
    let u = [0.1, 0.2]; // Chosen standard uncertainties in m.
    let mut dual = [Dual::constant(0.0); 2];
    let mut jet = [Jet::constant(0.0); 2];
    let mut c = [0.0; 2];
    let y = sensitivity_coefficients(&Product, &x, &mut dual, &mut c)?;
    let derivatives = mixed_derivatives(&Product, &x, 0, 1, &mut jet)?;
    let uc = second_order_standard_uncertainty(&Product, &x, &u, &mut jet)?;
    println!("area = {y} m²; c = {c:?} m; mixed derivative = {}; u_c = {uc} m²", derivatives.d_ij);
    assert!((uc - u[0] * u[1]).abs() <= f64::EPSILON);
    Ok(())
}
```

## Inputs

The crate is unit-neutral: Y is the output unit; Xᵢ is input i's unit. Unit 1 means dimensionless.

| Name | Unit | Valid range and outside behavior |
|---|---|---|
| `model` | Y | Implement `Model<T>` with `Scalar<T>` operations; nonfinite evaluations give `NoValue`. |
| `x` | Xᵢ | Nonempty, finite; otherwise `InvalidInput`. |
| `u` | Xᵢ | Length n, finite and nonnegative; otherwise `InvalidInput`. |
| `work`, `c` | Work; Y/Xᵢ for `c` | Length n; otherwise `InvalidInput`. |
| `i`, `j` | 1 | Each less than n; otherwise `InvalidInput`. |

## Errors

Correct named inputs or buffer lengths for `InvalidInput`. For `NoValue`, check model domains, nonfinite derivatives and negative total variance. Propagate errors with `?`, as above. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json) maximum fixture error in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `sensitivity_coefficients` | 1.000 | 0.3969 |
| `mixed_derivatives` | 0.5208 | 0.4890 |
| `second_order_standard_uncertainty` | 0.2525 | 0.1915 |

These measured maxima are not universal relative-error bounds. Each fixture sets its own bound. See [validation limits](../../PLAN.md).

## Pitfalls

The product example has zero first derivatives at the origin but nonzero second-order uncertainty. Jets provide derivatives through order three in two directions. Second-order propagation here assumes independent normal inputs. Dual derivatives use no finite-difference step; rounding still applies, especially with `f32`. Derivative units depend on the differentiated inputs.

## Related

[First-order propagation](combine-standard-uncertainties.md). API and ranges: [dual](../../spec/dual.yaml), [jets](../../spec/jet.yaml), [second-order](../../spec/second_order.yaml) specs.
