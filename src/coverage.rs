//! The coverage factor `k_p` for a coverage probability `p` and `nu` degrees of freedom (the
//! t quantile at `(1 + p) / 2`; the normal quantile for `nu = +inf`), the expanded uncertainty
//! `U = k_p u_c`, and the coverage probability of a given `k`.
//!
//! Implemented with replay and property tests in `tests/coverage.rs` and the specification
//! `spec/coverage.yaml`. It calls `crate::normal` and `crate::student_t` (rows
//! `NORMAL-DISTRIBUTION` and `STUDENT-T-DISTRIBUTION`).
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn coverage_factor<T: Float>(p: T, nu: T) -> Result<T, Error>
//! pub fn expanded_uncertainty<T: Float>(u_c: T, p: T, nu: T) -> Result<T, Error>
//! pub fn coverage_probability<T: Float>(k: T, nu: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; arguments in the order of
//! the signature; variant `-` or a case name.
//!
//! Inputs, in the order of the arguments: `u_c` finite and at least 0 (`"u_c"`); `p` finite in
//! `(0, 1)` (`"p"`); `k` not NaN and at least 0 (`"k"`; `+inf` gives 1); `nu` greater than 0,
//! `+inf` allowed, not NaN (`"nu"`).
//!
//! Method: `q = (ONE - p) * HALF` (the upper tail; exact for `p >= 1/2`);
//! `coverage_factor = -normal_quantile(q)` for `nu = +inf`, else `-student_t_quantile(q, nu)`
//! (the quantile of the small tail is accurate; `quantile((1 + p) / 2)` is not, because
//! `(1 + p) / 2` rounds). `expanded_uncertainty = coverage_factor(p, nu) * u_c`.
//! `coverage_probability(k, nu) = 1 - 2 F(-k)` with `F` the normal or t distribution function
//! (`ONE - TWO * F(-k)`). The errors of the called functions pass through unchanged, except
//! that their argument names are this function's names (`"p"` and `"nu"`).

use crate::error::{invalid, value};
use crate::normal::{normal_cdf, normal_quantile};
use crate::student_t::{student_t_cdf, student_t_quantile};
use crate::{Error, Float};

fn check_beta<T: Float>(beta: T) -> Result<(), Error> {
    if !beta.is_finite() || beta < T::ZERO || beta > T::ONE {
        return Err(invalid(
            "beta",
            "must be finite and between 0 and 1 inclusive",
        ));
    }
    Ok(())
}

/// Coverage factor of a symmetric trapezoid with unit base half-width.
///
/// # Usage
///
/// `p` is the central probability; `beta` is top/base half-width in `[0, 1]`.
/// The standard uncertainty is `sqrt((1 + beta^2) / 6)`.
///
/// # Validation order
/// Checks finite `p` in `(0, 1)`, then finite `beta` in `[0, 1]`.
/// No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for nonfinite `p` or `p` outside `(0, 1)`,
/// then for nonfinite `beta` or `beta` outside `[0, 1]`, with that argument's name.
///
/// # Examples
///
/// ```
/// use ricemath_gum::coverage::coverage_factor_trapezoidal;
/// let k = coverage_factor_trapezoidal(0.95_f64, 1.0)?;
/// assert!((k - 0.95 * 3.0_f64.sqrt()).abs() < 1e-14);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/coverage_shapes.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
///
/// [`coverage_probability_trapezoidal`] is the inverse; [`coverage_factor_arcsine`]
/// handles an arcsine output.
pub fn coverage_factor_trapezoidal<T: Float>(p: T, beta: T) -> Result<T, Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and strictly between 0 and 1"));
    }
    check_beta(beta)?;
    let b2 = beta * beta;
    let u = ((T::ONE + b2) / T::from_f64(6.0)).sqrt();
    let central = p * ((T::ONE + beta) * T::HALF);
    let x = if central <= beta {
        central
    } else {
        let tail = ((T::ONE - p) * (T::ONE - beta) * (T::ONE + beta)).sqrt();
        // Rationalize 1 - tail so tiny p at beta = 0 retains relative accuracy.
        (p + (T::ONE - p) * b2) / (T::ONE + tail)
    };
    Ok(x / u)
}

/// Central coverage probability of a symmetric trapezoidal output.
///
/// # Usage
///
/// Supply a nonnegative factor `k` and top/base half-width `beta` in `[0, 1]`.
/// Factors at or beyond the support, including positive infinity, give one.
///
/// # Validation order
/// Checks nonnegative, non-NaN `k` (positive infinity accepted), then finite
/// `beta` in `[0, 1]`. No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for NaN or negative `k`, then for nonfinite
/// `beta` or `beta` outside `[0, 1]`, with that argument's name.
///
/// # Examples
///
/// ```
/// use ricemath_gum::coverage::coverage_probability_trapezoidal;
/// assert!(coverage_probability_trapezoidal(10.0_f64, 0.5)? > 0.999);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/coverage_shapes.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
///
/// [`coverage_factor_trapezoidal`] gives the inverse.
pub fn coverage_probability_trapezoidal<T: Float>(k: T, beta: T) -> Result<T, Error> {
    if k.is_nan() || k < T::ZERO {
        return Err(invalid("k", "must be nonnegative and not NaN"));
    }
    check_beta(beta)?;
    let x = k * ((T::ONE + beta * beta) / T::from_f64(6.0)).sqrt();
    if x >= T::ONE {
        Ok(T::ONE)
    } else if x <= beta {
        Ok(T::TWO * x / (T::ONE + beta))
    } else {
        // Integrated linear side, factored to avoid cancellation near x = 0.
        Ok(((x - beta) + x * (T::ONE - x) + beta * (T::ONE - beta))
            / ((T::ONE - beta) * (T::ONE + beta)))
    }
}

/// Coverage factor `sqrt(2) sin(pi p / 2)` of a symmetric arcsine output.
///
/// # Usage
///
/// Supply central probability `p` in `(0, 1)`; the factor is dimensionless.
///
/// # Validation order
/// Checks finite `p` in `(0, 1)`. No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] named `p` for nonfinite `p` or `p` outside `(0, 1)`.
///
/// # Examples
///
/// ```
/// use ricemath_gum::coverage::coverage_factor_arcsine;
/// assert!((coverage_factor_arcsine(0.5_f64)? - 1.0).abs() < 1e-14);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/coverage_shapes.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
///
/// [`coverage_factor_trapezoidal`] handles a trapezoidal output.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/coverage.md#coverage_factor_arcsine`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn coverage_factor_arcsine<T: Float>(p: T) -> Result<T, Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and strictly between 0 and 1"));
    }
    Ok(T::TWO.sqrt() * (p * (T::PI * T::HALF)).sin())
}

fn check_nu<T: Float>(nu: T) -> Result<(), Error> {
    if nu.is_nan() || nu <= T::ZERO {
        Err(invalid(
            "nu",
            "must be positive; positive infinity is allowed",
        ))
    } else {
        Ok(())
    }
}

/// Gives the number to multiply an uncertainty by, to get a range that holds the true value with the chance you choose.
///
/// The coverage factor `k = -F_nu^-1((1 - p) / 2)`.
///
/// Requires finite `0 < p < 1` and positive `nu`. Positive infinite `nu` uses
/// the standard normal distribution; finite `nu` uses Student's t distribution.
///
/// # Usage
///
/// Use to get `k` for a coverage probability; for `U` use `expanded_uncertainty`.
/// `p` is in `(0, 1)`; `nu > 0` or `+inf` (normal). All are dimensionless.
/// Pass `0.95`, not `95`. `f32` and `f64` are supported.
/// In `f32`, a `p` very near 1 can round to 1 and fail.
///
/// # Validation order
/// Checks finite `p` in `(0, 1)`, then positive `nu` (positive infinity accepted).
/// No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `p` or `nu` for invalid inputs,
/// checked in that order. Propagates [`Error::NoValue`] for an unrepresentable
/// quantile and [`Error::NoConvergence`] if quantile iteration fails.
///
/// # Examples
///
/// ```
/// use ricemath_gum::coverage_factor;
/// let k = coverage_factor(0.95_f64, 10.0)?;
/// assert!((k - 2.228_138_851_986).abs() < 1e-9);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/coverage.yaml`.
/// # Precision
/// Computes in `T`, except the t-distribution quantile from
/// [`student_t_quantile`], which computes in f64 and rounds
/// once to `T`.
/// # How it fits
///
/// Get `nu` from [`effective_degrees_of_freedom`](crate::effective_degrees_of_freedom). Multiply the result by the output of [`combined_standard_uncertainty`](crate::combined_standard_uncertainty), or call [`expanded_uncertainty`] to do that. [`coverage_probability`] is the inverse. See [coverage probability](https://en.wikipedia.org/wiki/Coverage_probability).
///
/// # See also
///
/// - [`coverage_probability`]: the inverse: `p` from `k`.
/// - [`expanded_uncertainty`]: `k` times `u_c`.
/// - [`student_t_quantile`]: the one-sided quantile behind `k`.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/coverage.md#coverage_factor`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `G.3.2, eqs. (G.1a)-(G.1d), p. 72; G.3.4 and note, p. 73`: see-also; read directly.
/// <!-- bib:end -->
pub fn coverage_factor<T: Float>(p: T, nu: T) -> Result<T, Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and strictly between 0 and 1"));
    }
    check_nu(nu)?;
    let q = (T::ONE - p) * T::HALF;
    let quantile = if nu.is_finite() {
        student_t_quantile(q, nu)
    } else {
        normal_quantile(q)
    }?;
    value(-quantile)
}

/// Gives the half-width of the range that you report with a result, for the chance you choose.
///
/// The expanded uncertainty `U = coverage_factor(p, nu) * u_c`.
///
/// Requires finite `u_c >= 0`, finite `0 < p < 1`, and positive `nu`.
/// Positive infinite `nu` selects the normal distribution.
///
/// # Usage
///
/// Use to get `U` from `u_c`; from a model use `uncertainty_budget`.
/// `u_c >= 0` is in the output unit, and so is `U`; `p` is in `(0, 1)`; `nu > 0` or `+inf`.
/// Pass the standard uncertainty, not an already expanded one, and `0.95`, not `95`.
/// `f32` and `f64` are supported.
///
/// # Validation order
/// Checks finite nonnegative `u_c`, then `p` and `nu` through [`coverage_factor`].
/// No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid arguments, checked in signature
/// order. Propagates quantile errors from [`coverage_factor`], and returns
/// [`Error::NoValue`] if the product is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::expanded_uncertainty;
/// let u = expanded_uncertainty(0.5_f64, 0.95, 10.0)?;
/// assert!((u - 0.5 * 2.228_138_851_986).abs() < 1e-9);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/coverage.yaml`.
/// # Precision
/// Computes in `T`, except the coverage factor from
/// [`student_t_quantile`], which computes in f64 and rounds
/// once to `T`.
/// # How it fits
///
/// Call it after [`combined_standard_uncertainty`](crate::combined_standard_uncertainty) and [`effective_degrees_of_freedom`](crate::effective_degrees_of_freedom). It uses [`coverage_factor`]. [`uncertainty_budget`](crate::uncertainty_budget) gives `U` together with all earlier steps. See [measurement uncertainty](https://en.wikipedia.org/wiki/Measurement_uncertainty).
///
/// # See also
///
/// - [`coverage_factor`]: only the factor `k`.
/// - [`uncertainty_budget`](crate::uncertainty_budget): computes `u_c`, `nu_eff` and `U` from a model.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/coverage.md#expanded_uncertainty`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `6.2.1, eq. (18), p. 23; G.3.2, eq. (G.1d), p. 72`: see-also; read directly.
/// <!-- bib:end -->
pub fn expanded_uncertainty<T: Float>(u_c: T, p: T, nu: T) -> Result<T, Error> {
    if !u_c.is_finite() || u_c < T::ZERO {
        return Err(invalid("u_c", "must be finite and nonnegative"));
    }
    value(coverage_factor(p, nu)? * u_c)
}

/// Tells you how likely it is that the true value lies inside a range of plus and minus `k` standard uncertainties.
///
/// The central coverage probability `p(k) = 1 - 2 F_nu(-k)`.
///
/// Requires nonnegative `k` that is not NaN and positive `nu`. Positive infinite
/// `nu` selects the normal distribution. Infinite `k` gives 1; zero gives 0.
///
/// # Usage
///
/// Use to find the probability a given `k` covers; `coverage_factor` is the inverse.
/// `k >= 0` is dimensionless (`+inf` gives 1); `nu > 0` or `+inf` (normal).
/// Pass `k = U / u_c`, not `U`. The result is a fraction, not percent.
/// `f32` and `f64` are supported.
///
/// # Validation order
/// Checks nonnegative, non-NaN `k`, then positive `nu`. Positive infinity is
/// accepted for either; NaN and negative infinity are rejected. No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `k` or `nu`, checked in that order.
/// Propagates [`Error::NoConvergence`] if the t distribution iteration fails,
/// and [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::coverage_probability;
/// let p = coverage_probability(2.228_138_851_986_f64, 10.0)?;
/// assert!((p - 0.95).abs() < 1e-9);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/coverage.yaml`.
/// # Precision
/// Computes in `T`, except the t-distribution value from
/// [`student_t_cdf`], which computes in f64 and rounds once to
/// `T`.
/// # How it fits
///
/// It is the inverse of [`coverage_factor`]. It uses [`student_t_cdf`] and [`normal_cdf`]. See [coverage probability](https://en.wikipedia.org/wiki/Coverage_probability).
///
/// # See also
///
/// - [`coverage_factor`]: the inverse: `k` from `p`.
/// - [`student_t_cdf`]: one-sided probability, finite `nu`.
/// - [`normal_cdf`]: one-sided probability, normal.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/coverage.md#coverage_probability`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `G.3.2, eq. (G.1a), p. 72; G.3.4 note, p. 73`: see-also; read directly.
/// <!-- bib:end -->
pub fn coverage_probability<T: Float>(k: T, nu: T) -> Result<T, Error> {
    if k.is_nan() || k < T::ZERO {
        return Err(invalid("k", "must be nonnegative and not NaN"));
    }
    check_nu(nu)?;
    let tail = if nu.is_finite() {
        student_t_cdf(-k, nu)
    } else {
        normal_cdf(-k)
    }
    .map_err(|error| match error {
        Error::InvalidInput {
            name: "t" | "z",
            reason,
        } => invalid("k", reason),
        other => other,
    })?;
    value(T::ONE - T::TWO * tail)
}

/// The upper tail `Q` of the chi-square distribution at `x = 2h` for `m` degrees of freedom.
fn region_tail<T: Float>(h: T, m: u32) -> T {
    let ln_h = h.ln();
    let mut sum = T::ZERO;
    if m % 2 == 0 {
        for j in (0..m / 2).rev() {
            let jf = T::from_u32(j);
            sum = sum + (-h + jf * ln_h - (jf + T::ONE).ln_gamma()).exp();
        }
    } else {
        for j in (1..=(m - 1) / 2).rev() {
            let jf = T::from_u32(j) - T::HALF;
            sum = sum + (-h + jf * ln_h - (jf + T::ONE).ln_gamma()).exp();
        }
        sum = sum + h.sqrt().erfc();
    }
    sum
}

fn check_region_m(m: u32) -> Result<(), Error> {
    if (1..=100).contains(&m) {
        Ok(())
    } else {
        Err(invalid("m", "must be in 1..=100"))
    }
}

/// The probability `P(chi2_m <= k^2)` that a normal `m`-output vector lies in the
/// hyperellipsoid of coverage factor `k`.
///
/// Requires `k >= 0` (not NaN; `+inf` gives 1) and `m` in `1..=100`.
///
/// # Usage
///
/// Use to find the coverage probability of a region for `m` outputs; `coverage_region_factor`
/// is the inverse. `k` is dimensionless, the result is a fraction. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks nonnegative, non-NaN `k` (positive infinity accepted), then integer
/// `m` in `1..=100`. No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `k` or `m`, checked in that order, and
/// [`Error::NoValue`] if the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::coverage::coverage_region_probability;
/// let p = coverage_region_probability(1.0_f64, 2)?;
/// assert!((p - (1.0 - (-0.5_f64).exp())).abs() < 1e-12);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the
/// spec are in `spec/coverage_region.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
///
/// - [`coverage_region_factor`]: the inverse: `k` from `p`.
/// - [`coverage_probability`]: the interval for one output.
pub fn coverage_region_probability<T: Float>(k: T, m: u32) -> Result<T, Error> {
    if k.is_nan() || k < T::ZERO {
        return Err(invalid("k", "must be nonnegative and not NaN"));
    }
    check_region_m(m)?;
    if k == T::ZERO {
        return Ok(T::ZERO);
    }
    if !k.is_finite() {
        return Ok(T::ONE);
    }
    let h = k * k * T::HALF;
    value(T::ONE - region_tail(h, m))
}

/// The coverage factor `k >= 0` of a hyperellipsoidal region with probability `p` for `m` outputs,
/// so that `P(chi2_m <= k^2) = p`.
///
/// Requires finite `0 < p < 1` and `m` in `1..=100`. Solves on the small tail `1 - p`.
///
/// # Usage
///
/// Use for the region factor of a normal output vector; `m = 1` gives the same value as
/// `coverage_factor(p, +inf)`. `p` is a fraction, not percent. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks finite `p` in `(0, 1)`, then integer `m` in `1..=100`.
/// No shared state is changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] with name `p` or `m`, checked in that order,
/// [`Error::NoConvergence`] if the search fails within 200 steps, and [`Error::NoValue`] if
/// the result is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::coverage::coverage_region_factor;
/// let k = coverage_region_factor(0.95_f64, 2)?;
/// assert!((k - (-2.0 * (0.05_f64).ln()).sqrt()).abs() < 1e-12);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the
/// spec are in `spec/coverage_region.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
///
/// - [`coverage_region_probability`]: the inverse: `p` from `k`.
/// - [`coverage_factor`]: the factor for one output.
pub fn coverage_region_factor<T: Float>(p: T, m: u32) -> Result<T, Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and strictly between 0 and 1"));
    }
    check_region_m(m)?;
    let q = T::ONE - p;
    let mf = T::from_u32(m);
    let ln2 = T::TWO.ln();
    let ln_norm = ln2 * (T::ONE - mf * T::HALF) - (mf * T::HALF).ln_gamma();
    let mut lo = T::ZERO;
    let mut hi = T::ONE;
    let mut doublings = 0_u32;
    while region_tail(hi * hi * T::HALF, m) > q {
        lo = hi;
        hi = hi * T::TWO;
        doublings += 1;
        if doublings > 200 || !hi.is_finite() {
            return Err(Error::NoConvergence {
                reason: "coverage region factor bracket",
            });
        }
    }
    let mut x = (lo + hi) * T::HALF;
    for step in 0..200_u32 {
        let h = x * x * T::HALF;
        let f = region_tail(h, m) - q;
        if f > T::ZERO {
            lo = x;
        } else {
            hi = x;
        }
        // Density of k: dQ/dk = -2 k^(m-1) e^-h / (2^(m/2) Gamma(m/2)).
        let density = (ln_norm + ln2 + (mf - T::ONE) * x.ln() - h).exp();
        let newton = x + f / density;
        let next = if step % 3 == 2 || !(newton > lo && newton < hi) {
            (lo + hi) * T::HALF
        } else {
            newton
        };
        let done = (next - x).abs() <= T::TWO * T::EPSILON * next || (hi - lo) <= T::EPSILON * hi;
        x = next;
        if done || f == T::ZERO {
            return value(x);
        }
    }
    Err(Error::NoConvergence {
        reason: "coverage region factor iteration",
    })
}

#[rustfmt::skip]
#[path = "generated/coverage.rs"]
mod forms;
pub use forms::*;
