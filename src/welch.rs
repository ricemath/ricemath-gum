//! The effective degrees of freedom of the combined standard uncertainty (the
//! Welch-Satterthwaite formula), and the degrees of freedom of a Type B evaluation from the
//! relative uncertainty of its standard uncertainty.
//!
//! Status: implemented. Row `WELCH-SATTERTHWAITE`; replay and property tests are in
//! `tests/welch.rs`, with the specification in `spec/welch.yaml`.
//!
//! Public signatures (the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn effective_degrees_of_freedom<T: Float>(c: &[T], u: &[T], nu: &[T]) -> Result<T, Error>
//! pub fn type_b_degrees_of_freedom<T: Float>(relative_uncertainty: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the functions of the same
//! names. Variant `-` or a case name; column `n` is the number of inputs; the arguments are
//! `c` (n values), then `u` (n values), then `nu` (the rest).
//!
//! `effective_degrees_of_freedom`: inputs, in this order: `c` not empty and finite (name
//! `"c"`), `u` of length `n`, finite and at least 0 (`"u"`), `nu` of length `n`, each value
//! greater than 0 or `+inf` (an exact input), not NaN (`"nu"`). Use the checks of
//! `crate::error` (`check_not_empty`, `check_all_finite`, `check_len`,
//! `check_all_non_negative`). Method (keep the operation order: the tolerance factors of the
//! fixture rows were measured for it, `tools/oracle/mirror.py`):
//!
//! ```text
//! t_i = |c_i| u_i;  m = max_i t_i;  m == 0: Error::NoValue (the combined uncertainty is 0)
//! s = 0, d = 0;  for each i in order: w = t_i / m;  q = w * w;  s = s + q;
//!                                      if nu_i is finite: d = d + (q * q) / nu_i
//! d == 0: +inf (every contribution has infinite degrees of freedom)
//! else:   (s * s) / d, through crate::error::value (NoValue above the largest value)
//! ```
//!
//! The textbook form `u_c^4 / sum (c_i u_i)^4 / nu_i` overflows for a term near the fourth
//! root of the largest value of the type; the scaled form does not.
//!
//! `type_b_degrees_of_freedom(r)`: `nu = 1 / (2 r^2)` for the relative uncertainty
//! `r = Delta u / u` of a standard uncertainty `u`. `r` must be finite and at least 0 (name
//! `"relative_uncertainty"`); `r = 0` gives `+inf` (an exactly known `u`); a result above the
//! largest value of the type gives `Error::NoValue`. Method: `ONE / (TWO * (r * r))`.

use crate::error::{
    Error, check_all_finite, check_all_non_negative, check_len, check_not_empty, invalid, value,
};
use crate::float::Float;

/// The effective degrees of freedom for independent inputs:
/// `nu_eff = (sum_i (c_i u_i)^2)^2 / sum_i ((c_i u_i)^4 / nu_i)`.
///
/// # Usage
///
/// Use this for independent inputs; use [`uncertainty_budget`](crate::uncertainty_budget)
/// for a complete model budget. `c` must be nonempty and finite; `u` must have the same
/// length, with finite, nonnegative standard uncertainties in each input's unit.
/// Each sensitivity `c_i` has output units divided by input units: keep units consistent.
/// `nu` must have the same length, with dimensionless positive values or positive infinity.
/// Infinite `nu_i` contributes zero to the denominator; a zero denominator gives infinity.
/// The calculation scales terms before taking powers; all-zero contributions fail.
/// Do not apply this independent-input formula to correlated inputs.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"c"` for an empty slice or nonfinite coefficient;
/// `"u"` for a length mismatch, nonfinite value, or negative uncertainty; and `"nu"`
/// for a length mismatch, NaN, or a nonpositive value (including negative infinity).
/// [`Error::NoValue`] occurs when all contributions are zero, a contribution overflows,
/// or the result overflows the type. Inputs are checked in argument order.
///
/// # Examples
///
/// ```
/// use ricemath_gum::effective_degrees_of_freedom;
/// // A single independent contribution retains its input degrees of freedom.
/// let nu = effective_degrees_of_freedom(&[2.0_f64], &[0.5], &[7.0]).unwrap();
/// assert_eq!(nu.to_bits(), 7.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`type_b_degrees_of_freedom`] estimates an input's degrees of freedom from relative uncertainty.
/// - [`combined_standard_uncertainty`](crate::combined_standard_uncertainty) combines independent uncertainties.
/// - [`coverage_factor`](crate::coverage_factor) uses effective degrees of freedom to obtain a coverage factor.
pub fn effective_degrees_of_freedom<T: Float>(c: &[T], u: &[T], nu: &[T]) -> Result<T, Error> {
    check_not_empty("c", c)?;
    check_all_finite("c", c)?;
    check_len("u", u, c.len())?;
    check_all_non_negative("u", u)?;
    check_len("nu", nu, c.len())?;
    if !nu.iter().all(|v| *v > T::ZERO) {
        return Err(invalid(
            "nu",
            "each value must be positive or positive infinity",
        ));
    }

    let m = c
        .iter()
        .zip(u)
        .fold(T::ZERO, |m, (ci, ui)| m.max(ci.abs() * *ui));
    let m = value(m)?;
    if m <= T::ZERO {
        return Err(Error::NoValue {
            reason: "the combined uncertainty is zero",
        });
    }
    let mut s = T::ZERO;
    let mut d = T::ZERO;
    for ((ci, ui), ni) in c.iter().zip(u).zip(nu) {
        let w = (ci.abs() * *ui) / m;
        let q = w * w;
        s = s + q;
        if ni.is_finite() {
            d = d + (q * q) / *ni;
        }
    }
    if d <= T::ZERO {
        Ok(T::INFINITY)
    } else {
        value((s * s) / d)
    }
}

/// The degrees of freedom of a Type B evaluation: `nu = 1 / (2 r^2)`, where
/// `r = Delta u / u` is the relative uncertainty of the standard uncertainty.
///
/// # Usage
///
/// Use this to estimate a Type B input's degrees of freedom from how well its standard
/// uncertainty is known; use [`effective_degrees_of_freedom`] to combine input degrees
/// of freedom. `relative_uncertainty` is the dimensionless ratio `Delta u / u`, finite
/// and nonnegative. Use matching units for `Delta u` and `u`, and pass a ratio rather
/// than a percentage or the standard uncertainty itself. Zero means an exactly known
/// standard uncertainty and returns positive infinity; a small positive ratio can overflow.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `"relative_uncertainty"` when the argument is not
/// finite or is negative. [`Error::NoValue`] when the result overflows the type.
///
/// # Examples
///
/// ```
/// use ricemath_gum::type_b_degrees_of_freedom;
/// // The relative uncertainty of the standard uncertainty is 0.5.
/// let nu = type_b_degrees_of_freedom(0.5_f64).unwrap();
/// assert_eq!(nu.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # See also
///
/// - [`effective_degrees_of_freedom`] combines degrees of freedom for independent inputs.
/// - [`uncertainty_budget`](crate::uncertainty_budget) computes a model budget using input degrees of freedom.
pub fn type_b_degrees_of_freedom<T: Float>(relative_uncertainty: T) -> Result<T, Error> {
    check_all_non_negative("relative_uncertainty", &[relative_uncertainty])?;
    if relative_uncertainty <= T::ZERO {
        return Ok(T::INFINITY);
    }
    value(T::ONE / (T::TWO * (relative_uncertainty * relative_uncertainty)))
}
