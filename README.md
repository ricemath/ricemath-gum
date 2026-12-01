# ricemath-gum

Measurement uncertainty in Rust for `f32` and `f64`, by the GUM (JCGM 100) and its Monte Carlo supplement
(JCGM 101): the law of propagation of uncertainty for uncorrelated and correlated inputs and with the
second-order terms; exact sensitivity coefficients of a measurement model by dual numbers; the effective
degrees of freedom by the Welch-Satterthwaite formula; coverage factors from the t distribution and the
expanded uncertainty; a complete uncertainty budget in one call; and the propagation of distributions by
the Monte Carlo method with the adaptive stopping rule and a random source that the caller gives. `no_std`,
no allocation, no unsafe code, results bit-identical on every platform (all transcendental math through
`libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the law of propagation of first order, the oracle fixtures of
every planned function and the gate. The SkyBuild factory writes the other functions row by row
(`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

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

Units: the crate is unit-neutral. An uncertainty has the unit of its quantity, and a sensitivity
coefficient has the unit of the output divided by the unit of the input.

This crate and `ricemath-uncertain` do not depend on each other: `ricemath-uncertain` carries first-order
uncertainty through arithmetic in a scalar type; this crate gives the GUM procedure for a model (budget,
degrees of freedom, coverage, second order, Monte Carlo). `PLAN.md` says more.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
