//! The t distribution (Student): the distribution function and the quantile, for any finite
//! number of degrees of freedom `nu > 0` (not only integers).
//!
//! Status: planned. Row `STUDENT-T-DISTRIBUTION` writes this module and its test file
//! `tests/student_t.rs`, and sets `status: implemented` in `spec/student_t.yaml`. Nothing else
//! is in this file yet.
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

use crate::{Error, Float};
use crate::error::{invalid, value};

fn log_beta(a: f64) -> f64 {
    if a < 16.0 {
        return Float::ln_gamma(a) + Float::ln_gamma(0.5_f64) - Float::ln_gamma(a + 0.5);
    }
    let r = 1.0 / a;
    let s = r * r;
    let l = r * (-0.125 + s * (1.0 / 192.0 + s * (-1.0 / 640.0
        + s * (17.0 / 14336.0 + s * (-31.0 / 18432.0 + s * 691.0 / 180224.0)))));
    0.5 * Float::ln(core::f64::consts::PI) - (0.5 * Float::ln(a) + l)
}

fn nonzero(x: f64) -> f64 {
    if Float::abs(x) < 1e-300 { 1e-300 } else { x }
}

fn fraction(a: f64, b: f64, x: f64, y: f64) -> Result<f64, Error> {
    let mut c = 1.0;
    let mut d = 1.0 / nonzero(if x < 0.5 { 1.0 - (a + b) * x / (a + 1.0) } else { ((1.0 - b) + (a + b) * y) / (a + 1.0) });
    let mut h = d;
    for m in 1..=1000_u32 {
        let m = f64::from(m);
        let twice = 2.0 * m;
        let first = m * (b - m) * x / ((a + twice - 1.0) * (a + twice));
        d = 1.0 / nonzero(1.0 + first * d);
        c = nonzero(1.0 + first / c);
        h *= d * c;
        let delta = (a * (twice + 1.0 - b) + m * (3.0 * m + 2.0 - b))
            / ((a + twice) * (a + twice + 1.0));
        let correction = delta + (1.0 - delta) * y;
        if x < 0.5 {
            let second = -(a + m) * (a + b + m) * x / ((a + twice) * (a + twice + 1.0));
            d = 1.0 / nonzero(1.0 + second * d);
            c = nonzero(1.0 + second / c);
        } else {
        d = 1.0 / nonzero((1.0 - d) + correction * d);
        c = nonzero(((c - 1.0) + correction) / c);
        }
        h *= d * c;
        if Float::abs(d * c - 1.0) <= 4.0 * f64::EPSILON {
            return Ok(h);
        }
    }
    Err(Error::NoConvergence { reason: "incomplete beta fraction" })
}

// Return the logarithm so quantile iteration also works below normal tail values.
fn log_tail(t: f64, nu: f64) -> Result<f64, Error> {
    if t <= 0.0 { return Ok(-Float::ln(2.0)); }
    let a = nu * 0.5;
    let log_ratio = 2.0 * Float::ln(t) - Float::ln(nu);
    let (lx, ly) = if log_ratio > 0.0 {
        (-log_ratio - Float::ln_1p(Float::exp(-log_ratio)), -Float::ln_1p(Float::exp(-log_ratio)))
    } else {
        (-Float::ln_1p(Float::exp(log_ratio)), log_ratio - Float::ln_1p(Float::exp(log_ratio)))
    };
    let x = Float::exp(lx);
    let y = Float::exp(ly);
    let front = a * lx + 0.5 * ly - log_beta(a);
    let beta_log = if x < (a + 1.0) / (a + 2.5) {
        front + Float::ln(fraction(a, 0.5, x, y)?) - Float::ln(a)
    } else {
        Float::ln_1p(-Float::exp(front + Float::ln(fraction(0.5, a, y, x)?) + Float::ln(2.0)))
    };
    Ok(beta_log - Float::ln(2.0))
}

fn check_nu<T: Float>(nu: T) -> Result<(), Error> {
    if !nu.is_finite() || nu <= T::ZERO {
        Err(invalid("nu", "must be finite and positive"))
    } else { Ok(()) }
}

/// The Student t CDF: the negative tail is half the regularized beta function.
/// Accepts non-NaN t and finite positive nu; infinite t gives an endpoint.
///
/// # Errors
/// Returns invalid input for NaN t or invalid nu, or no convergence for the beta iteration.
///
/// # Example
/// ```
/// let p = ricemath_gum::student_t::student_t_cdf(0.0_f64, 3.0)?;
/// assert!((p - 0.5).abs() < 1e-15);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
pub fn student_t_cdf<T: Float>(t: T, nu: T) -> Result<T, Error> {
    if t.is_nan() { return Err(invalid("t", "must not be NaN")); }
    check_nu(nu)?;
    if !t.is_finite() { return value(if t < T::ZERO { T::ZERO } else { T::ONE }); }
    let tail = Float::exp(log_tail(t.abs().to_f64(), nu.to_f64())?);
    value(T::from_f64(if t > T::ZERO { 1.0 - tail } else { tail }))
}

/// Inverts F(t) = p in the smaller tail using bracketed logarithmic Newton steps.
/// Requires finite p in (0, 1) and finite positive nu.
///
/// # Errors
/// Returns invalid input, no value for overflow, or no convergence after 200 steps.
///
/// # Example
/// ```
/// let t = ricemath_gum::student_t::student_t_quantile(0.5_f64, 3.0)?;
/// assert!(t.abs() < 1e-15);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
pub fn student_t_quantile<T: Float>(p: T, nu: T) -> Result<T, Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and strictly between zero and one"));
    }
    check_nu(nu)?;
    if p <= T::HALF && p >= T::HALF { return value(T::ZERO); }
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
            if log_tail(hi, nu)? > target { return Err(Error::NoValue { reason: "quantile overflows" }); }
            break;
        }
    }
    let mut t = (lo + hi) * 0.5;
    for _ in 0..200 {
        let tail = log_tail(t, nu)?;
        if tail > target { lo = t; } else { hi = t; }
        let density = -log_beta(nu * 0.5) - 0.5 * Float::ln(nu)
            - (nu + 1.0) * 0.5 * Float::ln_1p(t * t / nu);
        let newton = t + (tail - target) * Float::exp(tail - density);
        let next = if newton > lo && newton < hi { newton } else { lo * 0.5 + hi * 0.5 };
        if Float::abs(next - t) <= 4.0 * f64::EPSILON * t {
            return value(T::from_f64(if p < T::HALF { -next } else { next }));
        }
        t = next;
    }
    Err(Error::NoConvergence { reason: "quantile iteration" })
}
