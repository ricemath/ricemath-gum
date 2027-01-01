//! The standard normal distribution: the distribution function and the quantile.
//!
//! Implemented for `f32` and `f64`; validation is in `tests/normal.rs` and
//! `spec/normal.yaml`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn normal_cdf<T: Float>(z: T) -> Result<T, Error>
//! pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; one argument, variant `-`
//! or a case name.
//!
//! `normal_cdf(z)`: `Phi(z) = erfc(-z / sqrt(2)) / 2`. `z` must not be NaN (name `"z"`);
//! `-inf` gives 0 and `+inf` gives 1. Method: `HALF * erfc(-z * FRAC_1_SQRT_2)` with
//! `FRAC_1_SQRT_2` the value of the type nearest to `1 / sqrt(2)` (one rounding of the
//! argument; the scale of each fixture row holds the rounding of the argument). Do not use
//! `1 - Phi(-z)` or `(1 + erf(z / sqrt(2))) / 2` for `z < 0`: they cancel in the lower tail.
//!
//! `normal_quantile(p)`: the `x` with `Phi(x) = p`. `p` must be finite and in `(0, 1)` (name
//! `"p"`). Method: work in the smaller tail. `q = p` when `p <= 1/2`, else `q = 1 - p` (exact
//! for `p >= 1/2`); find `x <= 0` with `Phi(x) = q`, and return `x` (`p <= 1/2`) or `-x`.
//! `p = 1/2` gives 0. Start from `x0 = -sqrt(-2 ln q)` (or a better start of your own) and
//! make Newton steps on `g(x) = ln(Phi(x)) - ln(q)` with `g'(x) = phi(x) / Phi(x)` (`phi` the
//! density `exp(-x^2 / 2) / sqrt(2 pi)`), with a bracket `[lo, 0]` that each step keeps (a
//! step outside the bracket is a bisection step). Stop when a step is at most
//! `4 EPSILON |x|`, at most 100 steps (`Error::NoConvergence` after that). Use
//! `crate::Float::erfc` for `Phi` (no other crate). The tolerance of each row is
//! `256 eps scale` with `scale = |x| + p / phi(x)` (the condition of the root).

use crate::error::{invalid, value};
use crate::{Error, Float};

/// Tells you how likely it is that a normal value is at or below `z` standard deviations from the mean.
///
/// The standard normal distribution function, `Phi(z) = erfc(-z / sqrt(2)) / 2`.
///
/// Accepts every real value and both infinities, giving 0 at negative infinity and
/// 1 at positive infinity. The complementary error function preserves the lower tail.
///
/// # Usage
///
/// Use for `P(Z <= z)` of a standard normal; for finite `nu` use `student_t_cdf`.
/// `z` is dimensionless, any value but NaN. `f32` and `f64` are supported.
/// Standardize first: `z = (value - mean) / standard_deviation`.
/// For an upper tail call `normal_cdf(-z)`; `1 - normal_cdf(z)` loses accuracy.
///
/// # Validation order
/// Checks `z` for NaN; both infinities are accepted. No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `z` when `z` is NaN.
///
/// # Examples
///
/// ```
/// use ricemath_gum::normal_cdf;
/// let p = normal_cdf(1.0_f64)?;
/// assert!((p - 0.841_344_746_068_542_9).abs() < 1e-15);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: the normal distribution, as the statistics textbooks give it; locator: missing; read:
/// none. The citations of the spec are in `spec/normal.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// [`normal_quantile`] is the inverse, and [`student_t_cdf`](crate::student_t_cdf) is the same idea for little data. [`coverage_probability`](crate::coverage_probability) gives the two-sided probability. See the [normal distribution](https://en.wikipedia.org/wiki/Normal_distribution).
///
/// # See also
///
/// - [`normal_quantile`]: the inverse.
/// - [`student_t_cdf`](crate::student_t_cdf): t distribution.
/// - [`coverage_probability`](crate::coverage_probability): two-sided probability of `k`.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/normal.md#normal_cdf`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn normal_cdf<T: Float>(z: T) -> Result<T, Error> {
    if z.is_nan() {
        return Err(invalid("z", "must not be NaN"));
    }
    value(T::HALF * (-z * T::from_f64(core::f64::consts::FRAC_1_SQRT_2)).erfc())
}

/// Gives the value, in standard deviations, that has the probability `p` of the normal values below it.
///
/// The standard normal quantile, the root `x` of `Phi(x) = p`.
///
/// Requires finite `0 < p < 1`; `p = 1/2` gives 0. Solves in the smaller tail
/// by Newton iteration on `ln(Phi(x)) - ln(min(p, 1 - p))`, keeping a bracket
/// and using bisection whenever a Newton step leaves it.
///
/// # Usage
///
/// Use for `z` with `P(Z <= z) = p`; for a two-sided `k` use `coverage_factor`.
/// `p` is finite in `(0, 1)`; the result is dimensionless. `f32` and `f64` are supported.
/// For 95 % two-sided, `p` is 0.975, not 0.95.
/// In `f32`, a `p` very near 1 can round to 1 and fail; use the lower tail and negate.
///
/// # Validation order
/// Checks finite `p` strictly inside `(0, 1)` before iteration. No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `p` outside the open unit interval
/// or for nonfinite input, and [`Error::NoConvergence`] after 100 steps.
///
/// # Examples
///
/// ```
/// use ricemath_gum::normal_quantile;
/// let z = normal_quantile(0.975_f64)?;
/// assert!((z - 1.959_963_984_540_054).abs() < 1e-13);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: the normal distribution, as the statistics textbooks give it; locator: missing; read:
/// none. The citations of the spec are in `spec/normal.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// [`normal_cdf`] is the inverse, and [`student_t_quantile`](crate::student_t_quantile) is the version for little data. [`coverage_factor`](crate::coverage_factor) handles the two-sided case. The method is [Newton's method](https://en.wikipedia.org/wiki/Newton%27s_method) with a bracket.
///
/// # See also
///
/// - [`normal_cdf`]: the inverse.
/// - [`student_t_quantile`](crate::student_t_quantile): t distribution.
/// - [`coverage_factor`](crate::coverage_factor): two-sided factor from a coverage probability.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/normal.md#normal_quantile`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and strictly between 0 and 1"));
    }
    if p.to_f64().to_bits() == 0.5_f64.to_bits() {
        return value(T::ZERO);
    }
    let upper = p > T::HALF;
    let q = if upper { T::ONE - p } else { p };
    let log_q = q.ln();
    // Phi(-a) < exp(-a^2/2) for a > 0, so this brackets the root.
    let mut lo = -(-T::TWO * log_q).sqrt();
    let mut hi = T::ZERO;
    let mut x = lo * T::HALF;
    let inverse_sqrt_two_pi = T::ONE / (T::TWO * T::PI).sqrt();
    let tolerance = T::from_u32(4) * T::EPSILON;
    for _ in 0..100 {
        let cdf = normal_cdf(x)?;
        let residual = cdf.ln() - log_q;
        if residual < T::ZERO {
            lo = x;
        } else {
            hi = x;
        }
        let density = (-T::HALF * x * x).exp() * inverse_sqrt_two_pi;
        let step = residual * (cdf / density);
        if step.is_finite() && step.abs() <= tolerance * x.abs() {
            return value(if upper { -x } else { x });
        }
        let newton = x - step;
        let next = if newton.is_finite() && newton > lo && newton < hi {
            newton
        } else {
            lo + (hi - lo) * T::HALF
        };
        if (next - x).abs() <= tolerance * x.abs() {
            return value(if upper { -next } else { next });
        }
        x = next;
    }
    Err(Error::NoConvergence {
        reason: "normal quantile did not converge in 100 steps",
    })
}

#[rustfmt::skip]
#[path = "generated/normal.rs"]
mod forms;
pub use forms::*;
