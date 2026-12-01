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
/// # See also
///
/// - [`coverage_probability`](crate::coverage_probability): the inverse: `p` from `k`.
/// - [`expanded_uncertainty`](crate::expanded_uncertainty): `k` times `u_c`.
/// - [`student_t_quantile`](crate::student_t_quantile): the one-sided quantile behind `k`.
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
/// # See also
///
/// - [`coverage_factor`](crate::coverage_factor): only the factor `k`.
/// - [`uncertainty_budget`](crate::uncertainty_budget): computes `u_c`, `nu_eff` and `U` from a model.
pub fn expanded_uncertainty<T: Float>(u_c: T, p: T, nu: T) -> Result<T, Error> {
    if !u_c.is_finite() || u_c < T::ZERO {
        return Err(invalid("u_c", "must be finite and nonnegative"));
    }
    value(coverage_factor(p, nu)? * u_c)
}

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
/// # See also
///
/// - [`coverage_factor`](crate::coverage_factor): the inverse: `k` from `p`.
/// - [`student_t_cdf`](crate::student_t_cdf): one-sided probability, finite `nu`.
/// - [`normal_cdf`](crate::normal_cdf): one-sided probability, normal.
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
