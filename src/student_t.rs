//! The t distribution (Student): the distribution function and the quantile, for any finite
//! number of degrees of freedom `nu > 0` (not only integers).
//!
//! The specification is in `spec/student_t.yaml` and the tests are in `tests/student_t.rs`.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn student_t_cdf<T: Float>(t: T, nu: T) -> Result<T, Error>
//! pub fn student_t_quantile<T: Float>(p: T, nu: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; arguments `(t, nu)` and
//! `(p, nu)`; variant `-` or a case name. `nu` runs from 0.5 to `1e7`, `t` from `-1e8` to
//! `1e3`, `p` from `1e-10` to `0.9999`.
//!
//! Inputs: `t` not NaN (name `"t"`; `-inf` gives 0, `+inf` gives 1); `p` finite in `(0, 1)`
//! (`"p"`); `nu` finite and greater than 0 (`"nu"`; an infinite `nu` is the normal
//! distribution, which `crate::coverage` handles, so it is an error here).
//!
//! Method of the distribution function (write each private helper in this module):
//!
//! 1. `t = 0`: 1/2. For `t != 0` the lower tail of `|t|` is `F(-|t|) = I_x(a, 1/2) / 2` with
//!    `a = nu / 2` and `x = nu / (nu + t^2)`; `F(t) = 1 - F(-t)` for `t > 0`.
//! 2. The regularized incomplete beta `I_x(a, b)`: when `x < (a + 1) / (a + b + 2)` use the
//!    continued fraction of `I_x(a, b)` directly, else `1 - I_(1-x)(b, a)` with
//!    `1 - x = t^2 / (nu + t^2)` computed directly (not as `1 - x`). The continued fraction
//!    (the usual one of the incomplete beta, evaluated by the modified Lentz method, at most
//!    1000 terms, stop when a factor is within `EPSILON` of 1; `Error::NoConvergence` after
//!    that) is multiplied by `exp(a ln x + b ln(1 - x) - ln B(a, b)) / a`. Write `ln x` and
//!    `ln(1 - x)` with `ln_1p` where the argument is near 1: `ln x = -ln_1p(t^2 / nu)` and
//!    `ln(1 - x) = -ln_1p(nu / t^2)`.
//! 3. `ln B(a, 1/2) = ln_gamma(a) + ln_gamma(1/2) - ln_gamma(a + 1/2)` cancels for a large
//!    `a`. For `a >= 16` use `ln B(a, 1/2) = ln(sqrt(pi)) - (ln(a) / 2 + L(a))` with the
//!    asymptotic series below, summed from the smallest term. These six terms were checked
//!    against mpmath at 60 digits in the seed session: the rest is below `1e-16` of `L` for
//!    `a >= 16`. For `a < 16` use `ln_gamma`. The fixture rows at `nu = 1e3, 1e5, 1e7` fail
//!    without the series.
//!
//! ```text
//! L(a) = ln(Gamma(a + 1/2) / Gamma(a)) - ln(a) / 2
//!      = -1/(8 a) + 1/(192 a^3) - 1/(640 a^5) + 17/(14336 a^7) - 31/(18432 a^9)
//!        + 691/(180224 a^11)
//! ```
//!
//! Method of the quantile: `p = 1/2` gives 0. Work in the smaller tail `q = min(p, 1 - p)`:
//! find `t < 0` with `F(t) = q`, return `t` or `-t`. Bracket: start at `t = -1` and multiply
//! by 4 until `F(t) <= q` (a bracket end above the largest value of the type gives
//! `Error::NoValue`: the quantile overflows, for example `nu = 0.5`, `p = 1e-10` in f32). Then
//! safeguarded Newton steps on `ln F(t) - ln q` (derivative `f(t) / F(t)`, `f` the density
//! `exp(-ln B(a, 1/2) - ln(nu) / 2 - (nu + 1) / 2 ln_1p(t^2 / nu))`), a bisection step when a
//! Newton step leaves the bracket; stop when a step is at most `4 EPSILON |t|`; at most 200
//! steps (`Error::NoConvergence`).
//!
//! Tolerances (fixture header): `256 eps scale` with `scale = |F| + |t f(t)| + |nu dF/dnu|`
//! for the distribution function and `|t| + p / f(t) + |nu dt/dnu|` for the quantile (the
//! rounding of the arguments).

use crate::error::{invalid, value};
use crate::{Error, Float};

fn log_beta(a: f64) -> f64 {
    if a < 16.0 {
        return Float::ln_gamma(a) + Float::ln_gamma(0.5_f64) - Float::ln_gamma(a + 0.5);
    }
    let r = 1.0 / a;
    let s = r * r;
    let l = r
        * (-0.125
            + s * (1.0 / 192.0
                + s * (-1.0 / 640.0
                    + s * (17.0 / 14_336.0 + s * (-31.0 / 18_432.0 + s * 691.0 / 180_224.0)))));
    0.5 * Float::ln(core::f64::consts::PI) - (0.5 * Float::ln(a) + l)
}

// Compensated arithmetic keeps 1-x accurate in the large-shape fraction.
#[derive(Clone, Copy)]
struct Wide(f64, f64);
impl Wide {
    fn add(self, b: Self) -> Self {
        let s = self.0 + b.0;
        let v = s - self.0;
        let e = (self.0 - (s - v)) + (b.0 - v) + self.1 + b.1;
        Self(s + e, e - ((s + e) - s))
    }
    fn neg(self) -> Self {
        Self(-self.0, -self.1)
    }
    fn sub(self, b: Self) -> Self {
        self.add(b.neg())
    }
    fn mul(self, b: Self) -> Self {
        let p = self.0 * b.0;
        let e = libm::fma(self.0, b.0, -p) + self.0 * b.1 + self.1 * b.0;
        Self(p + e, e - ((p + e) - p))
    }
    fn div(self, b: Self) -> Self {
        let q = self.0 / b.0;
        let r = self.sub(b.mul(Self(q, 0.0)));
        Self(q, 0.0).add(Self((r.0 + r.1) / b.0, 0.0))
    }
}
fn fraction(a: f64, b: f64, x: f64, y: f64) -> Result<f64, Error> {
    let one = Wide(1.0, 0.0);
    let a = Wide(a, 0.0);
    let b = Wide(b, 0.0);
    let x = if x > 0.5 {
        one.sub(Wide(y, 0.0))
    } else {
        Wide(x, 0.0)
    };
    let mut c = one;
    let mut d = one.div(one.sub(a.add(b).mul(x).div(a.add(one))));
    let mut h = d;
    for m in 1..=1000_u32 {
        let m = Wide(f64::from(m), 0.0);
        let twice = m.add(m);
        let first = m
            .mul(b.sub(m))
            .mul(x)
            .div(a.add(twice).sub(one).mul(a.add(twice)));
        let second = a
            .add(m)
            .mul(a.add(b).add(m))
            .mul(x)
            .neg()
            .div(a.add(twice).mul(a.add(twice).add(one)));
        for coefficient in [first, second] {
            d = one.div(one.add(coefficient.mul(d)));
            c = one.add(coefficient.div(c));
            h = h.mul(d.mul(c));
        }
        if Float::abs(d.mul(c).sub(one).0) <= f64::EPSILON {
            return Ok(h.0);
        }
    }
    Err(Error::NoConvergence {
        reason: "incomplete beta fraction",
    })
}

// Return the logarithm so quantile iteration also works below normal tail values.
fn log_tail(t: f64, nu: f64) -> Result<f64, Error> {
    if t <= 0.0 {
        return Ok(-Float::ln(2.0));
    }
    let a = nu * 0.5;
    let log_ratio = 2.0 * Float::ln(t) - Float::ln(nu);
    let (lx, ly) = if log_ratio > 0.0 {
        (
            -log_ratio - Float::ln_1p(Float::exp(-log_ratio)),
            -Float::ln_1p(Float::exp(-log_ratio)),
        )
    } else {
        (
            -Float::ln_1p(Float::exp(log_ratio)),
            log_ratio - Float::ln_1p(Float::exp(log_ratio)),
        )
    };
    let x = Float::exp(lx);
    let y = Float::exp(ly);
    let front = a * lx + 0.5 * ly - log_beta(a);
    let beta_log = if x < (a + 1.0) / (a + 2.5) {
        front + Float::ln(fraction(a, 0.5, x, y)?) - Float::ln(a)
    } else {
        Float::ln_1p(-Float::exp(
            front + Float::ln(fraction(0.5, a, y, x)?) + Float::ln(2.0),
        ))
    };
    Ok(beta_log - Float::ln(2.0))
}

fn check_nu<T: Float>(nu: T) -> Result<(), Error> {
    if !nu.is_finite() || nu <= T::ZERO {
        Err(invalid("nu", "must be finite and positive"))
    } else {
        Ok(())
    }
}

/// Tells you how likely it is that a Student t value is at or below `t`. Use it when you have little data.
///
/// The Student t CDF: the negative tail is half the regularized beta function.
/// Accepts non-NaN t and finite positive nu; infinite t gives an endpoint.
///
/// # Usage
///
/// Use for `P(T <= t)` with finite `nu`; for infinite `nu` use `normal_cdf`.
/// `t` is dimensionless, not NaN (infinities give 0 or 1).
/// `nu` is finite, `> 0`, need not be whole. `f32` and `f64` are supported.
/// The result is one-sided; for `P(|T| <= k)` use `coverage_probability`.
///
/// # Validation order
/// Checks `t` for NaN, then finite positive `nu`. Infinite `t` is accepted;
/// infinite `nu` is rejected. No shared state is changed.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `t` is NaN (name `t`), or `nu` is not finite and positive (name `nu`).
/// [`Error::NoConvergence`]: the incomplete beta fraction exceeds its term limit.
///
/// # Examples
///
/// ```
/// use ricemath_gum::student_t_cdf;
/// let p = student_t_cdf(2.228_138_851_986_f64, 10.0)?;
/// assert!((p - 0.975).abs() < 1e-9);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: the t distribution and the regularized incomplete beta function, as the references give
/// them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
/// # Precision
/// Computes in f64 (the t-distribution tail and its inversion) and rounds the result to `T` once.
/// # How it fits
///
/// [`student_t_quantile`] is the inverse. [`normal_cdf`](crate::normal_cdf) is the limit for infinite `nu`. [`coverage_probability`](crate::coverage_probability) gives the two-sided probability. See [Student's t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution).
///
/// # See also
///
/// - [`student_t_quantile`]: the inverse.
/// - [`normal_cdf`](crate::normal_cdf): infinite `nu`.
/// - [`coverage_probability`](crate::coverage_probability): two-sided probability.
pub fn student_t_cdf<T: Float>(t: T, nu: T) -> Result<T, Error> {
    if t.is_nan() {
        return Err(invalid("t", "must not be NaN"));
    }
    check_nu(nu)?;
    if !t.is_finite() {
        return value(if t < T::ZERO { T::ZERO } else { T::ONE });
    }
    let tail = Float::exp(log_tail(t.abs().to_f64(), nu.to_f64())?);
    value(T::from_f64(if t > T::ZERO { 1.0 - tail } else { tail }))
}

/// Gives the Student t value that has the probability `p` of the values below it. Use it when you have little data.
///
/// Inverts F(t) = p in the smaller tail using bracketed logarithmic Newton steps.
/// Requires finite p in (0, 1) and finite positive nu.
///
/// # Usage
///
/// Use for `t` with `P(T <= t) = p`; for a two-sided `k` use `coverage_factor`.
/// `p` is in `(0, 1)`; `nu` is finite and `> 0`. For infinite `nu` use `normal_quantile`.
/// For 95 % two-sided, `p` is 0.975, not 0.95. Both inputs are dimensionless.
/// Extreme inputs can overflow, e.g. `nu = 0.5`, `p = 1e-10` in `f32`: use `f64`.
///
/// # Validation order
/// Checks finite `p` in `(0, 1)`, then finite positive `nu`. Infinite `nu`
/// is rejected. No shared state is changed.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `p` outside `(0, 1)` (name `p`), or `nu` not finite and positive.
/// [`Error::NoValue`]: the quantile is above the largest value of the type.
/// [`Error::NoConvergence`]: no convergence after 200 steps, or in the beta fraction.
///
/// # Examples
///
/// ```
/// use ricemath_gum::student_t_quantile;
/// let t = student_t_quantile(0.975_f64, 10.0)?;
/// assert!((t - 2.228_138_851_986).abs() < 1e-9);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: the t distribution and the regularized incomplete beta function, as the references give
/// them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
/// # Precision
/// Computes in f64 (the t-distribution tail and its inversion) and rounds the result to `T` once.
/// # How it fits
///
/// [`student_t_cdf`] is the inverse. [`normal_quantile`](crate::normal_quantile) is the limit for infinite `nu`. [`coverage_factor`](crate::coverage_factor) uses this function for you. See [Student's t-distribution](https://en.wikipedia.org/wiki/Student%27s_t-distribution).
///
/// # See also
///
/// - [`student_t_cdf`]: the inverse.
/// - [`normal_quantile`](crate::normal_quantile): infinite `nu`.
/// - [`coverage_factor`](crate::coverage_factor): two-sided factor.
pub fn student_t_quantile<T: Float>(p: T, nu: T) -> Result<T, Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid(
            "p",
            "must be finite and strictly between zero and one",
        ));
    }
    check_nu(nu)?;
    if p.to_f64().to_bits() == 0.5_f64.to_bits() {
        return value(T::ZERO);
    }
    let q = p.min(T::ONE - p).to_f64();
    let nu = nu.to_f64();
    let target = Float::ln(q);
    let mut lo = 0.0;
    let mut hi = 1.0;
    while log_tail(hi, nu)? > target {
        lo = hi;
        hi *= 4.0;
        if hi > T::MAX.to_f64() {
            hi = T::MAX.to_f64();
            if log_tail(hi, nu)? > target {
                return Err(Error::NoValue {
                    reason: "quantile overflows",
                });
            }
            break;
        }
    }
    let mut t = lo * 0.5 + hi * 0.5;
    for _ in 0..200 {
        let tail = log_tail(t, nu)?;
        if tail > target {
            lo = t;
        } else {
            hi = t;
        }
        let density =
            -log_beta(nu * 0.5) - 0.5 * Float::ln(nu) - (nu * 0.5 + 0.5) * Float::ln_1p(t * t / nu);
        let newton = t + (tail - target) * Float::exp(tail - density);
        let next = if newton > lo && newton < hi {
            newton
        } else {
            lo * 0.5 + hi * 0.5
        };
        if Float::abs(next - t) <= 4.0 * f64::EPSILON * t {
            return value(T::from_f64(if p < T::HALF { -next } else { next }));
        }
        t = next;
    }
    Err(Error::NoConvergence {
        reason: "quantile iteration",
    })
}

#[rustfmt::skip]
#[path = "generated/student_t.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutant_tests {
    use super::{Wide, fraction, log_beta};
    use crate::Float;

    #[test]
    fn beta_at_asymptotic_boundary() {
        // For integer n, B(n, 1/2) = 4^n / (n * binomial(2n, n)).
        // Both integers below are exact in binary64.
        let expected = Float::ln(4_294_967_296.0_f64 / 9_617_286_240.0);
        assert_eq!(log_beta(16.0).to_bits(), expected.to_bits());
    }

    #[test]
    fn division_preserves_low_residual() {
        // (1 + 2^-52) / 3 has a nonzero low part; reconstructing the
        // numerator in compensated arithmetic must recover both parts.
        let numerator = Wide(1.0, f64::EPSILON);
        let quotient = numerator.div(Wide(3.0, f64::EPSILON));
        let residual = quotient.mul(Wide(3.0, f64::EPSILON)).sub(numerator);
        assert!(Float::abs(residual.0) <= f64::EPSILON * f64::EPSILON);
    }

    #[test]
    fn maximum_bracket_tail_is_representable() {
        let tail = super::log_tail(f64::MAX, 0.5).unwrap();
        let p = Float::exp(tail);
        assert_eq!(Float::ln(p).to_bits(), tail.to_bits());
        assert!(super::student_t_quantile(p, 0.5).unwrap().is_finite());
    }
    #[test]
    fn integer_beta_fraction_at_half() {
        // Integrating the linear beta(1,2) density gives I_(1/2)=3/4;
        // dividing by its exact normalized prefactor 1/4 gives three.
        assert_eq!(
            fraction(1.0, 2.0, 0.5, 0.5 - f64::EPSILON * 0.25)
                .unwrap()
                .to_bits(),
            3.0_f64.to_bits()
        );
    }
}
