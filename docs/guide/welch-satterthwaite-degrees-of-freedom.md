# Compute Welch-Satterthwaite effective degrees of freedom

Compute dimensionless effective degrees of freedom with the Welch-Satterthwaite formula for independent uncertainty contributions, or estimate Type B degrees of freedom from relative uncertainty.

## Run the calculation

This complete program uses illustrative inputs. Run it with the local dependency described in the [README](../../README.md).

```rust
fn main() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{effective_degrees_of_freedom, type_b_degrees_of_freedom};
    let c = [1.0_f64]; // Sensitivity in m/m.
    let u = [0.1]; // Chosen standard uncertainty in m.
    let nu = [10.0]; // Chosen input degrees of freedom, dimensionless.
    let effective = effective_degrees_of_freedom(&c, &u, &nu)?;
    let type_b = type_b_degrees_of_freedom(0.5_f64)?; // Relative uncertainty, not percent.
    let known = type_b_degrees_of_freedom(0.0_f64)?;
    println!("effective degrees of freedom = {effective}; Type B = {type_b}; known = {known}");
    assert!((effective - nu[0]).abs() <= f64::EPSILON * effective);
    assert!(known.is_infinite());
    Ok(())
}
```

## Inputs

The crate is unit-neutral: Y is the output unit; Xᵢ is input i's unit. Unit 1 means dimensionless.

| Name | Unit | Valid range and outside behavior |
|---|---|---|
| `c` | Y/Xᵢ | Nonempty, finite; otherwise `InvalidInput`. |
| `u` | Xᵢ | Length n, finite and nonnegative; otherwise `InvalidInput`. |
| `nu` | 1 | Length n, positive finite values or +∞; otherwise `InvalidInput`. |
| `relative_uncertainty` | 1 | Finite and nonnegative; otherwise `InvalidInput`; zero returns +∞. |

## Errors

For `InvalidInput`, correct the named argument. `NoValue` occurs when all contributions vanish, or the Type B result overflows. An all-zero budget has no effective degrees of freedom; do not substitute zero. `Error` is non-exhaustive; include a fallback arm when matching it.

## Accuracy

[Validation report](../validation-report.json) maximum fixture error in units of each row's `eps * scale`:

| Function | f64 worst | f32 worst |
|---|---|---|
| `effective_degrees_of_freedom` | 0.6235 | 0.5947 |
| `type_b_degrees_of_freedom` | 0.2963 | 0.1300 |

These measured maxima are not universal relative-error bounds. Each fixture sets its own bound. See [validation limits](../../PLAN.md).

## Pitfalls

Use independent contributions only. Type B takes the relative uncertainty of the standard uncertainty, not the measured quantity. Its formula is 1/(2r²). Infinite input degrees of freedom contribute no denominator term; all infinite gives +∞ when uncertainty is nonzero. Tiny nonzero `r` can overflow, sooner with `f32`.

## Related

[Compute coverage factors](coverage-factors-and-expanded-uncertainty.md); [combine uncertainties](combine-standard-uncertainties.md). API and ranges: [Welch spec](../../spec/welch.yaml).
