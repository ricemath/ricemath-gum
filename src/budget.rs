//! The complete uncertainty budget of a measurement model by the GUM: the estimate, the
//! sensitivity coefficients, the combined standard uncertainty (uncorrelated or correlated
//! inputs), the effective degrees of freedom, the coverage factor and the expanded
//! uncertainty.
//!
//! Implemented for row `UNCERTAINTY-BUDGET`, with replay and property tests in
//! `tests/budget.rs` and the specification in `spec/budget.yaml`. It calls `crate::dual`, `crate::combine`, `crate::welch` and
//! `crate::coverage` (rows `DUAL-SENSITIVITY`, `WELCH-SATTERTHWAITE`, `COVERAGE-FACTOR`).
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Budget<T> { pub y: T, pub combined_standard_uncertainty: T,
//!     pub effective_degrees_of_freedom: T, pub coverage_factor: T, pub expanded_uncertainty: T }
//! pub fn uncertainty_budget<T: Float, M: Model<T>>(model: &M, x: &[T], u: &[T], nu: &[T], r: Option<&[T]>, p: T, work: &mut [Dual<T>], c: &mut [T]) -> Result<Budget<T>, Error>
//! ```
//!
//! Method, in this order: (1) `y` and `c` by `crate::dual::sensitivity_coefficients(model, x,
//! work, c)`; (2) the checks of `u` (`"u"`), of `nu` (`"nu"`: length `n`, each value greater
//! than 0 or `+inf`, not NaN) and of `p` (`"p"`: finite in `(0, 1)`); (3) with `r = Some(..)`
//! and a finite value in `nu`: `Error::InvalidInput` with the name `"nu"` (the
//! Welch-Satterthwaite formula needs independent inputs; this crate gives no effective degrees
//! of freedom for correlated inputs); (4) `u_c` by `combined_standard_uncertainty(c, u)` or,
//! with `r`, `combined_standard_uncertainty_correlated(c, u, r)`; (5) `nu_eff` by
//! `effective_degrees_of_freedom(c, u, nu)`, and `+inf` when every value of `nu` is `+inf`
//! (also with `r`, and also when `u_c = 0`); (6) `k = coverage_factor(p, nu_eff)`; (7)
//! `U = k u_c`. The errors of the called functions pass through unchanged.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `uncertainty_budget`, variant `<model>/<indep|corr>/<field>` with the fields `y`, `uc`,
//! `nu_eff`, `k` and `U` and the models of `tests/common/models.rs`. Arguments: `x` (column
//! `n` values), `u` (n), `nu` (n), for `corr` then `r` (n * n), and last `p`. Tolerance
//! `256 eps scale`; the scale of each field is `|o| + sum |a d o / d a|` over every argument
//! (measured through the whole chain at 60 digits).

use crate::combine::{combined_standard_uncertainty, combined_standard_uncertainty_correlated};
use crate::coverage::coverage_factor;
use crate::dual::{Dual, sensitivity_coefficients};
use crate::error::{check_all_non_negative, check_len, invalid, value};
use crate::welch::effective_degrees_of_freedom;
use crate::{Error, Float, Model};

/// The estimate and uncertainty summary of a measurement model.
///
/// Sensitivity coefficients remain in the caller's `c` buffer.
///
/// # Units
/// Output estimate, standard uncertainty and expanded uncertainty use the output unit;
/// degrees of freedom and coverage factor are dimensionless.
/// # Domain
/// Successful budgets contain finite estimates and nonnegative finite uncertainties.
/// Effective degrees of freedom are positive, possibly positive infinity; the factor is finite.
/// Public fields may be constructed freely; construction performs no validation.
/// # Examples
/// ```
/// let b = ricemath_gum::Budget { y: 2.0_f64, combined_standard_uncertainty: 0.5,
///     effective_degrees_of_freedom: f64::INFINITY, coverage_factor: 2.0,
///     expanded_uncertainty: 1.0 };
/// assert_eq!(b.y.to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/budget.yaml`.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Budget<T> {
    /// The model estimate at the input estimates.
    /// Contract: [`Budget`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Budget#citation] for source, locator and read status, and
    /// [Budget#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::budget::Budget<f64>| record.y;
    /// ```
    pub y: T,
    /// The combined standard uncertainty, in the unit of the output.
    /// Contract: [`Budget`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Budget#citation] for source, locator and read status, and
    /// [Budget#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::budget::Budget<f64>| record.combined_standard_uncertainty;
    /// ```
    pub combined_standard_uncertainty: T,
    /// The effective degrees of freedom, or positive infinity for exact input uncertainties.
    /// Contract: [`Budget`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Budget#citation] for source, locator and read status, and
    /// [Budget#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::budget::Budget<f64>| record.effective_degrees_of_freedom;
    /// ```
    pub effective_degrees_of_freedom: T,
    /// The coverage factor for the requested probability.
    /// Contract: [`Budget`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Budget#citation] for source, locator and read status, and
    /// [Budget#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::budget::Budget<f64>| record.coverage_factor;
    /// ```
    pub coverage_factor: T,
    /// The product of the coverage factor and the combined standard uncertainty.
    /// Contract: [`Budget`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Budget#citation] for source, locator and read status, and
    /// [Budget#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::budget::Budget<f64>| record.expanded_uncertainty;
    /// ```
    pub expanded_uncertainty: T,
}

/// Evaluates the GUM uncertainty budget and writes the sensitivity coefficients into `c`.
///
/// `x` must be nonempty and finite. Both buffers, `u`, and `nu` have length `x.len()`.
/// Standard uncertainties are finite and nonnegative; degrees of freedom are positive,
/// including positive infinity; `p` is finite and strictly between zero and one.
/// An optional correlation matrix is row-major and follows the rules of
/// [`combined_standard_uncertainty_correlated`]. Correlation requires every `nu` to be
/// positive infinity. All-infinite degrees of freedom select normal coverage, including
/// when the combined uncertainty is zero.
///
/// # Usage
///
/// Use for a whole GUM budget in one call; call the parts for one quantity only.
/// `x` and `u` share each input's unit; `nu > 0` or `+inf`; `p` is in `(0, 1)`, not percent.
/// `r` is a row-major `n x n` correlation matrix; with `r`, every `nu` must be `+inf`.
/// Do not pass variances or expanded uncertainties as `u`. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks `x`, `work` and `c` through sensitivity evaluation, then `u`, `nu`, `p`,
/// the correlated-input restriction on `nu`, and `r` when present. Computation errors
/// from sensitivity evaluation can precede later input errors. `c` and `work` may be changed
/// before an error in a later stage.
///
/// # Errors
///
/// [`Error::InvalidInput`]: `x` empty or not finite; `work`, `c`, `u` or `nu` not of length `n`;
/// `u` negative or not finite; `nu` not positive; `p` outside `(0, 1)`; `r` given with a finite
/// `nu` (name `nu`); `r` not a correlation matrix (name `r`).
/// [`Error::NoValue`]: a model value, coefficient or result is not finite, `r` gives a negative
/// variance, or every contribution is zero while some `nu` is finite.
/// [`Error::NoConvergence`]: the quantile iteration for the coverage factor fails.
///
/// # Examples
///
/// ```
/// use ricemath_gum::{uncertainty_budget, Dual, Float, Model, Scalar};
/// struct Product;
/// impl<T: Float> Model<T> for Product {
///     fn eval<S: Scalar<T>>(&self, x: &[S]) -> S { x[0] * x[1] }
/// }
/// let mut work = [Dual { value: 0.0_f64, derivative: 0.0 }; 2];
/// let mut c = [0.0_f64; 2];
/// let b = uncertainty_budget(&Product, &[2.0, 3.0], &[0.1, 0.2],
///     &[f64::INFINITY; 2], None, 0.95, &mut work, &mut c)?;
/// assert_eq!(b.y.to_bits(), 6.0_f64.to_bits());
/// assert_eq!(c.map(f64::to_bits), [3.0_f64.to_bits(), 2.0_f64.to_bits()]);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/budget.yaml`.
/// # Precision
/// Computes in `T`, except the coverage factor from
/// [`student_t_quantile`](crate::student_t::student_t_quantile), which computes in f64 and rounds
/// once to `T`.
/// # How it fits
///
/// It calls [`sensitivity_coefficients`], [`combined_standard_uncertainty`] (or the correlated form), [`effective_degrees_of_freedom`] and [`coverage_factor`] in this order. Check the answer with [`monte_carlo_adaptive`](crate::monte_carlo_adaptive). See [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # See also
///
/// - [`sensitivity_coefficients`]: only the value and the coefficients.
/// - [`effective_degrees_of_freedom`]: only `nu_eff`.
/// - [`expanded_uncertainty`](crate::expanded_uncertainty): `U` from a known `u_c` and `nu`.
/// - [`monte_carlo_adaptive`](crate::monte_carlo_adaptive): propagates distributions instead of first-order terms.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/budget.md#uncertainty_budget`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `G.6.4, steps 1-4, p. 76; 6.2.1, eq. (18), p. 23`: formula; read directly.
/// <!-- bib:end -->
pub fn uncertainty_budget<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    u: &[T],
    nu: &[T],
    r: Option<&[T]>,
    p: T,
    work: &mut [Dual<T>],
    c: &mut [T],
) -> Result<Budget<T>, Error> {
    let y = sensitivity_coefficients(model, x, work, c)?;
    check_len("u", u, x.len())?;
    check_all_non_negative("u", u)?;
    check_len("nu", nu, x.len())?;
    if !nu.iter().all(|v| *v > T::ZERO) {
        return Err(invalid(
            "nu",
            "each value must be positive or positive infinity",
        ));
    }
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and strictly between 0 and 1"));
    }
    let all_infinite = nu.iter().all(|v| !v.is_finite());
    if r.is_some() && !all_infinite {
        return Err(invalid(
            "nu",
            "correlated inputs require infinite degrees of freedom",
        ));
    }
    let uc = match r {
        Some(r) => combined_standard_uncertainty_correlated(c, u, r)?,
        None => combined_standard_uncertainty(c, u)?,
    };
    let nu_eff = if all_infinite {
        T::INFINITY
    } else {
        effective_degrees_of_freedom(c, u, nu)?
    };
    let k = coverage_factor(p, nu_eff)?;
    Ok(Budget {
        y,
        combined_standard_uncertainty: uc,
        effective_degrees_of_freedom: nu_eff,
        coverage_factor: k,
        expanded_uncertainty: value(k * uc)?,
    })
}

/// Writes `out[i] = |c[i]| u[i]` and returns the combined standard uncertainty.
/// # Usage
/// Pass independent sensitivity coefficients and standard uncertainties with a caller buffer.
/// # Validation order
/// Checks `c` (nonempty and finite), `u` (length and nonnegative finite entries),
/// then `out` length. Writes output-unit absolute contributions; arithmetic failure can
/// leave earlier output entries written.
///
/// # Errors
/// `InvalidInput`: empty/nonfinite `c`, mismatched/invalid `u`, then mismatched `out`.
/// Require finite nonnegative `u`. `NoValue`: nonfinite contribution or result.
/// # Examples
/// ```
/// let mut out = [0.0; 2];
/// ricemath_gum::budget::uncertainty_contributions(&[-1.0, 2.0], &[3.0, 2.0], &mut out)?;
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/contributions.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`contribution_shares`], [`combined_standard_uncertainty`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/budget.md#uncertainty_contributions`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.1.3, eqs. (11a)-(11b), p. 19; Table H.1, p. 82`: formula; read directly.
/// <!-- bib:end -->
pub fn uncertainty_contributions<T: Float>(c: &[T], u: &[T], out: &mut [T]) -> Result<T, Error> {
    check_contributions(c, u, out)?;
    let uc = combined_standard_uncertainty(c, u)?;
    for ((ci, ui), oi) in c.iter().zip(u).zip(out) {
        *oi = ci.abs() * *ui;
    }
    Ok(uc)
}

/// Writes the independent variance shares `(a[i]/m)^2 / sum (a[j]/m)^2`.
/// # Usage
/// Here `a[i] = |c[i]| u[i]` and `m = max a[i]`; returns the combined standard uncertainty.
/// # Validation order
/// Checks `c`, `u`, then `out` as for [`uncertainty_contributions`]. Shares are
/// dimensionless; the returned combined uncertainty has the output unit. Zero combined
/// uncertainty gives `NoValue` before shares are written.
///
/// # Errors
/// As [`uncertainty_contributions`]; zero combined uncertainty also gives `NoValue`.
/// # Examples
/// ```
/// let mut out = [0.0; 2];
/// ricemath_gum::budget::contribution_shares(&[1.0, 1.0], &[1.0, 1.0], &mut out)?;
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/contributions.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`uncertainty_contributions`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/budget.md#contribution_shares`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `missing`: formula; not read.
/// <!-- bib:end -->
pub fn contribution_shares<T: Float>(c: &[T], u: &[T], out: &mut [T]) -> Result<T, Error> {
    check_contributions(c, u, out)?;
    let uc = combined_standard_uncertainty(c, u)?;
    if uc <= T::ZERO {
        return Err(Error::NoValue {
            reason: "zero uncertainty has no variance shares",
        });
    }
    let m = c
        .iter()
        .zip(u)
        .map(|(ci, ui)| ci.abs() * *ui)
        .fold(T::ZERO, Float::max);
    let mut sum = T::ZERO;
    for ((ci, ui), oi) in c.iter().zip(u).zip(out.iter_mut()) {
        let t = ci.abs() * *ui / m;
        *oi = t * t;
        sum = sum + *oi;
    }
    for oi in out {
        *oi = *oi / sum;
    }
    Ok(uc)
}

fn check_contributions<T: Float>(c: &[T], u: &[T], out: &[T]) -> Result<(), Error> {
    crate::error::check_not_empty("c", c)?;
    crate::error::check_all_finite("c", c)?;
    check_len("u", u, c.len())?;
    check_all_non_negative("u", u)?;
    check_len("out", out, c.len())
}

/// Relative combined uncertainty `sqrt(sum (p[i] u[i] / x[i])^2)` of a power model.
/// # Usage
/// Independent `Y = constant * product X[i]^p[i]`; scale terms before squaring; zero gives zero.
/// # Validation order
/// Checks dimensionless `p` (nonempty and finite), `x` (matching length, finite, nonzero),
/// then `u` (matching length, finite, nonnegative). Each `u` has the unit of its `x`;
/// the result is dimensionless. Shared inputs are never changed.
///
/// # Errors
/// `InvalidInput`: empty/nonfinite `p`, mismatched/nonfinite/zero `x`, then invalid `u`.
/// Require matching finite nonnegative `u`. `NoValue`: nonfinite term or result.
/// # Examples
/// ```
/// ricemath_gum::budget::relative_uncertainty_power_model(&[2.0], &[4.0], &[0.1])?;
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/contributions.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`combined_standard_uncertainty`], [`uncertainty_contributions`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/budget.md#relative_uncertainty_power_model`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.1.6, eq. (12), p. 20`: formula; read directly.
/// <!-- bib:end -->
pub fn relative_uncertainty_power_model<T: Float>(p: &[T], x: &[T], u: &[T]) -> Result<T, Error> {
    crate::error::check_not_empty("p", p)?;
    crate::error::check_all_finite("p", p)?;
    check_len("x", x, p.len())?;
    crate::error::check_all_finite("x", x)?;
    if x.iter().any(|xi| xi.abs() <= T::ZERO) {
        return Err(invalid("x", "each value must be nonzero"));
    }
    check_len("u", u, p.len())?;
    check_all_non_negative("u", u)?;
    let term = |((pi, xi), ui): ((&T, &T), &T)| value((*pi * *ui / *xi).abs());
    let mut m = T::ZERO;
    for a in p.iter().zip(x).zip(u) {
        m = m.max(term(a)?);
    }
    if m <= T::ZERO {
        return Ok(T::ZERO);
    }
    let mut sum = T::ZERO;
    for a in p.iter().zip(x).zip(u) {
        let t = term(a)? / m;
        sum = sum + t * t;
    }
    value(m * sum.sqrt())
}

#[rustfmt::skip]
#[path = "generated/budget.rs"]
mod forms;
pub use forms::*;
