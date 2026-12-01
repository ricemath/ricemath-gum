# ricemath-gum

Measurement uncertainty in Rust for `f32` and `f64`, by the GUM (JCGM 100) and its Monte Carlo supplement
(JCGM 101): the law of propagation of uncertainty for uncorrelated and correlated inputs and with the
second-order terms; exact sensitivity coefficients of a measurement model by dual numbers; the effective
degrees of freedom by the Welch-Satterthwaite formula; coverage factors from the t distribution and the
expanded uncertainty; a complete uncertainty budget in one call; and the propagation of distributions by
the Monte Carlo method with the adaptive stopping rule and a random source that the caller gives. `no_std`,
no allocation, no unsafe code, results bit-identical on every platform (all transcendental math through
`libm`).

## Status: release 0.1 ready for the owner

All release 0.1 functions are implemented and validated. Nothing is on crates.io yet;
the crate keeps `publish = false`. The owner performs the first publish using
[the release checklist](docs/release-checklist-0.1.md).

Every function is checked against an mpmath oracle at 60 digits (two independent calculations that must
agree), against numpy or scipy in float64, and by properties. Each tolerance is in its fixture row and is
tight enough that the textbook forms fail where they overflow (terms near the square root or the fourth
root of the largest value of the type).

```rust
use ricemath_gum::combined_standard_uncertainty;

// y = x1 x2 at x1 = 2, x2 = 3: the sensitivity coefficients are (3, 2).
let uc = combined_standard_uncertainty(&[3.0_f64, 2.0], &[0.1, 0.2]).unwrap(); // 0.5
```

A measurement model is written once, generic over the trait `Scalar`, and implements `Model`; the crate
evaluates it in plain numbers, in dual numbers (sensitivity coefficients) and in jets (second-order
terms).

A complete budget for the same two-input product model:

```rust
use ricemath_gum::{uncertainty_budget, Dual, Float, Model, Scalar};

struct Product;
impl<T: Float> Model<T> for Product {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        match x {
            [a, b] => *a * *b,
            _ => S::constant(T::NAN),
        }
    }
}

let mut work = [Dual { value: 0.0_f64, derivative: 0.0 }; 2];
let mut c = [0.0_f64; 2];
let budget = uncertainty_budget(
    &Product, &[2.0, 3.0], &[0.1, 0.2], &[f64::INFINITY; 2],
    None, 0.95, &mut work, &mut c,
).unwrap();
assert_eq!(budget.y.to_bits(), 6.0_f64.to_bits());
assert_eq!(c.map(f64::to_bits), [3.0_f64.to_bits(), 2.0_f64.to_bits()]);
assert!((budget.combined_standard_uncertainty - 0.5).abs() <= 4.0 * f64::EPSILON);
assert!((budget.expanded_uncertainty - 0.98).abs() < 0.001);
```

Units: the crate is unit-neutral. An uncertainty has the unit of its quantity, and a sensitivity
coefficient has the unit of the output divided by the unit of the input.

This crate and `ricemath-uncertain` do not depend on each other: `ricemath-uncertain` carries first-order
uncertainty through arithmetic in a scalar type; this crate gives the GUM procedure for a model (budget,
degrees of freedom, coverage, second order, Monte Carlo). `PLAN.md` says more.

## Functions

| Function | What it gives | Stated range (short form) | Largest O error, f64 | Largest O error, f32 |
|---|---|---|---:|---:|
| `combined_standard_uncertainty` | Combined standard uncertainty, independent inputs | Nonempty finite c; finite u >= 0, same length | 3.181e-01 | 2.670e-01 |
| `combined_standard_uncertainty_correlated` | Combined standard uncertainty, correlation matrix | As above; symmetric n × n r, diagonal 1, entries in [-1, 1] | 2.844e-01 | 1.676e-01 |
| `combined_standard_uncertainty_covariance` | Combined standard uncertainty, covariance matrix | Nonempty finite c; symmetric n × n v, diagonal >= 0 | 3.565e-01 | 4.147e-01 |
| `sensitivity_coefficients` | Model value and exact first derivatives by dual numbers | Nonempty finite x; work and c length n; finite outputs | 1.000e+00 | 3.969e-01 |
| `mixed_derivatives` | Partial derivatives through third order in two inputs by jets | Nonempty finite x; i, j < n; work length n; finite outputs | 5.208e-01 | 4.890e-01 |
| `second_order_standard_uncertainty` | Combined standard uncertainty with second-order terms, independent normal inputs | Nonempty finite x; finite u >= 0 and work length n; nonnegative total | 2.525e-01 | 1.915e-01 |
| `effective_degrees_of_freedom` | Welch-Satterthwaite effective degrees of freedom | c, u as above; nu > 0 or +inf; not all contributions zero | 6.235e-01 | 5.947e-01 |
| `type_b_degrees_of_freedom` | Degrees of freedom of a Type B evaluation | Finite relative uncertainty >= 0; 0 gives +inf; overflow errors | 2.963e-01 | 1.300e-01 |
| `normal_cdf` | Standard normal distribution function | z not NaN; -inf gives 0, +inf gives 1 | 4.668e-01 | 3.826e-01 |
| `normal_quantile` | Standard normal quantile | Finite p in (0, 1) | 9.919e-01 | 1.463e+00 |
| `student_t_cdf` | t distribution function, real degrees of freedom | t not NaN; finite nu > 0 | 1.230e+01 | 4.756e-01 |
| `student_t_quantile` | t distribution quantile, real degrees of freedom | Finite p in (0, 1), finite nu > 0; overflow errors | 1.965e+01 | 3.914e-01 |
| `coverage_factor` | t coverage factor, normal for infinite degrees of freedom | Finite p in (0, 1); nu > 0 or +inf | 1.148e+01 | 2.120e+00 |
| `expanded_uncertainty` | Expanded uncertainty | Finite u_c >= 0 and p in (0, 1); nu > 0 or +inf | 1.223e+00 | 1.363e+00 |
| `coverage_probability` | Coverage probability of a factor | k >= 0, not NaN; +inf gives 1; nu > 0 or +inf | 2.589e+00 | 3.755e-01 |
| `uncertainty_budget` | Complete model budget: estimate, sensitivities, combined uncertainty, effective degrees of freedom, coverage factor, expanded uncertainty | Called-function ranges; correlation requires all nu = +inf | 1.452e+00 | 3.715e-01 |
| `uniform_open` | Uniform value in (0, 1) from 64 random bits | Caller supplies 64 random bits | 0.000e+00 | 0.000e+00 |
| `sample` | Normal, rectangular, triangular, arcsine and t samples | Finite parameters; standard deviation, scale >= 0; upper > lower; mode in [lower, upper]; degrees of freedom > 0; gamma limit 1000 rounds | 2.392e+00 | 2.215e+00 |
| `mc_summary` | Estimate, standard uncertainty, symmetric and shortest Monte Carlo coverage intervals | Finite values, enough for p; finite p in (0, 1) | 6.538e-01 | 4.268e-01 |
| `monte_carlo_fixed` | Propagation of distributions with a fixed trial count | Nonempty inputs; x same length; finite p in (0, 1); finite model values | - | - |
| `monte_carlo_adaptive` | Propagation of distributions with adaptive stopping | As fixed; significant digits 1–15; full buffer gives NoConvergence | - | - |

Errors are the largest measured route O errors from [the validation report](docs/validation-report.json),
in units of `eps * scale` for each type and fixture row, not multiples of the permitted bound `k`.
Monte Carlo propagation uses statistical bounds (unit `abs`), so its entries are `-`.
The summaries and range notes come from `spec/`; those specs give the full input and error rules.

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
