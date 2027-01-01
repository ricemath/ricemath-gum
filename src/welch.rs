//! The effective degrees of freedom of the combined standard uncertainty (the
//! Welch-Satterthwaite formula), and the degrees of freedom of a Type B evaluation from the
//! relative uncertainty of its standard uncertainty.
//!
//! The specification is in `spec/welch.yaml` and the tests are in `tests/welch.rs`.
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

/// Tells you how much data supports the final uncertainty, as one degrees-of-freedom number.
///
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
/// # Validation order
/// Checks `c` (nonempty, finite), `u` (matching length, finite, nonnegative),
/// then `nu` (matching length, positive, including positive infinity).
/// Shared inputs are unchanged; zero total contribution gives `NoValue`.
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
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/welch.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// Call it after the combine step and before [`coverage_factor`](crate::coverage_factor). Use [`type_b_degrees_of_freedom`] to find `nu` for an input without repeated measurements. See the [Welch-Satterthwaite equation](https://en.wikipedia.org/wiki/Welch%E2%80%93Satterthwaite_equation).
///
/// # See also
///
/// - [`type_b_degrees_of_freedom`] estimates an input's degrees of freedom from relative uncertainty.
/// - [`combined_standard_uncertainty`](crate::combined_standard_uncertainty) combines independent uncertainties.
/// - [`coverage_factor`](crate::coverage_factor) uses effective degrees of freedom to obtain a coverage factor.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/welch.md#effective_degrees_of_freedom`
///
/// - `` Welch, B. L. (1947). The Generalization of `Student's' Problem when Several Different Population Variances are Involved. Biometrika 34(1/2), 28. doi:10.2307/2332510 `` `missing`: formula; not read.
/// - `Satterthwaite, F. E. (1946). An Approximate Distribution of Estimates of Variance Components. Biometrics Bulletin 2(6), 110. doi:10.2307/3002019` `missing`: formula; not read.
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `G.4.1, eq. (G.2b), p. 73`: formula; read directly.
/// <!-- bib:end -->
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
    // A very small positive nu can overflow 1/nu even when nu_eff is representable.
    // Rescale only this exceptional denominator; preserve ordinary rounding and fixtures.
    if !d.is_finite() {
        let scale = nu
            .iter()
            .copied()
            .filter(|v| v.is_finite())
            .fold(T::INFINITY, Float::min);
        d = T::ZERO;
        for ((ci, ui), ni) in c.iter().zip(u).zip(nu) {
            let w = (ci.abs() * *ui) / m;
            let q = w * w;
            d = d + (q * q) * (scale / *ni);
        }
        return value(((s / d) * scale) * s);
    }
    if d <= T::ZERO {
        Ok(T::INFINITY)
    } else {
        value((s * s) / d)
    }
}

/// Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements.
///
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
/// # Validation order
/// Checks finite nonnegative `relative_uncertainty`; zero returns positive infinity.
/// No shared state is changed.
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
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/welch.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// Give the result as an entry of `nu` to [`effective_degrees_of_freedom`] or [`uncertainty_budget`](crate::uncertainty_budget). See [degrees of freedom](https://en.wikipedia.org/wiki/Degrees_of_freedom_(statistics)).
///
/// # See also
///
/// - [`effective_degrees_of_freedom`] combines degrees of freedom for independent inputs.
/// - [`uncertainty_budget`](crate::uncertainty_budget) computes a model budget using input degrees of freedom.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/welch.md#type_b_degrees_of_freedom`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `G.4.2, eq. (G.3), p. 74; G.4.3, p. 74`: formula; read directly.
/// <!-- bib:end -->
pub fn type_b_degrees_of_freedom<T: Float>(relative_uncertainty: T) -> Result<T, Error> {
    check_all_non_negative("relative_uncertainty", &[relative_uncertainty])?;
    if relative_uncertainty <= T::ZERO {
        return Ok(T::INFINITY);
    }
    value(T::ONE / (T::TWO * (relative_uncertainty * relative_uncertainty)))
}

/// Standard uncertainty of rectangular bounds: `a / sqrt(3)`.
///
/// # Usage
/// Pass the finite, nonnegative half-width in the quantity's unit; zero gives zero.
/// # Validation order
/// Checks finite nonnegative `half_width` before computing. No shared state is changed.
///
/// # Errors
/// [`Error::InvalidInput`] names `"half_width"` for a nonfinite or negative width.
/// # Examples
/// ```
/// let u = ricemath_gum::welch::type_b_rectangular(1.0_f64).unwrap();
/// assert!(u > 0.57 && u < 0.58);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_b.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_b_trapezoidal`] includes rectangular bounds at `beta = 1`.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/welch.md#type_b_rectangular`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `4.3.7, eq. (7), p. 13`: see-also; read directly.
/// <!-- bib:end -->
pub fn type_b_rectangular<T: Float>(half_width: T) -> Result<T, Error> {
    check_all_non_negative("half_width", &[half_width])?;
    Ok(half_width / T::from_u32(3).sqrt())
}

/// Standard uncertainty of symmetric triangular bounds: `a / sqrt(6)`.
///
/// # Usage
/// Pass the finite, nonnegative half-width in the quantity's unit; zero gives zero.
/// # Validation order
/// Checks finite nonnegative `half_width` before computing. No shared state is changed.
///
/// # Errors
/// [`Error::InvalidInput`] names `"half_width"` for a nonfinite or negative width.
/// # Examples
/// ```
/// let u = ricemath_gum::welch::type_b_triangular(1.0_f64).unwrap();
/// assert!(u > 0.40 && u < 0.41);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_b.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_b_trapezoidal`] includes triangular bounds at `beta = 0`.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/welch.md#type_b_triangular`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `4.3.9, eq. (9b), p. 14`: see-also; read directly.
/// <!-- bib:end -->
pub fn type_b_triangular<T: Float>(half_width: T) -> Result<T, Error> {
    check_all_non_negative("half_width", &[half_width])?;
    Ok(half_width / T::from_u32(6).sqrt())
}

/// Standard uncertainty of symmetric arcsine bounds: `a / sqrt(2)`.
///
/// # Usage
/// Pass the finite, nonnegative half-width in the quantity's unit; zero gives zero.
/// # Validation order
/// Checks finite nonnegative `half_width` before computing. No shared state is changed.
///
/// # Errors
/// [`Error::InvalidInput`] names `"half_width"` for a nonfinite or negative width.
/// # Examples
/// ```
/// let u = ricemath_gum::welch::type_b_arcsine(1.0_f64).unwrap();
/// assert!(u > 0.70 && u < 0.71);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_b.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_b_rectangular`] uses a uniform density within the bounds.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/welch.md#type_b_arcsine`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `H.1.3.4, unnumbered equation for u(Delta), p. 82`: see-also; read directly.
/// <!-- bib:end -->
pub fn type_b_arcsine<T: Float>(half_width: T) -> Result<T, Error> {
    check_all_non_negative("half_width", &[half_width])?;
    Ok(half_width / T::TWO.sqrt())
}

/// Standard uncertainty of symmetric trapezoidal bounds: `a sqrt((1 + beta^2)/6)`.
///
/// # Usage
/// `half_width` is finite and nonnegative, in the quantity's unit. `beta` is the
/// dimensionless top/base half-width ratio in `[0, 1]`; zero width gives zero.
/// # Validation order
/// Checks finite nonnegative `half_width`, then finite `beta` in `[0, 1]`, even
/// when width is zero. No shared state is changed.
///
/// # Errors
/// [`Error::InvalidInput`] names `"half_width"` for a nonfinite or negative width,
/// then `"beta"` for a nonfinite ratio or one outside `[0, 1]`.
/// # Examples
/// ```
/// let u = ricemath_gum::welch::type_b_trapezoidal(1.0_f64, 0.5).unwrap();
/// assert!(u > 0.45 && u < 0.46);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_b.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_b_triangular`] and [`type_b_rectangular`] are the endpoint shapes.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/welch.md#type_b_trapezoidal`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `4.3.9, eq. (9a) and note 2, p. 14`: see-also; read directly.
/// <!-- bib:end -->
pub fn type_b_trapezoidal<T: Float>(half_width: T, beta: T) -> Result<T, Error> {
    check_all_non_negative("half_width", &[half_width])?;
    if !beta.is_finite() || beta < T::ZERO || beta > T::ONE {
        return Err(invalid("beta", "must be finite and in [0, 1]"));
    }
    Ok(half_width * ((T::ONE + beta * beta) / T::from_u32(6)).sqrt())
}

/// Standard uncertainty for a rectangular density whose half-width is uniform
/// in `[a - d, a + d]`: `sqrt(a^2/3 + d^2/9)`.
///
/// # Usage
/// `half_width = a` and `d` have the quantity's unit and satisfy `0 <= d <= a`.
/// Both must be finite. The scaled form avoids squaring large or tiny widths;
/// zero width gives zero after validating both inputs.
/// # Validation order
/// Checks finite nonnegative `half_width`, then finite `d` in `[0, half_width]`,
/// even when width is zero. No shared state is changed.
///
/// # Errors
/// [`Error::InvalidInput`] names `"half_width"` for a nonfinite or negative width,
/// then `"d"` for a nonfinite value or one outside `[0, half_width]`.
/// # Examples
/// ```
/// let u = ricemath_gum::welch::type_b_curvilinear_trapezoidal(1.0_f64, 1.0).unwrap();
/// assert!(u > 0.66 && u < 0.67);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_b.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_b_rectangular`] is the limiting case `d = 0`.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/welch.md#type_b_curvilinear_trapezoidal`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn type_b_curvilinear_trapezoidal<T: Float>(half_width: T, d: T) -> Result<T, Error> {
    check_all_non_negative("half_width", &[half_width])?;
    if !d.is_finite() || d < T::ZERO || d > half_width {
        return Err(invalid("d", "must be finite and in [0, half_width]"));
    }
    if half_width <= T::ZERO {
        return Ok(T::ZERO);
    }
    let r = d / half_width;
    Ok(half_width * (T::ONE / T::from_u32(3) + r * r / T::from_u32(9)).sqrt())
}

#[rustfmt::skip]
#[path = "generated/welch.rs"]
mod forms;
pub use forms::*;
