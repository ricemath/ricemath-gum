//! The law of propagation of uncertainty, first order: the combined standard uncertainty
//! from the sensitivity coefficients and the standard uncertainties of the inputs, for
//! uncorrelated inputs, for inputs with a correlation matrix and from a covariance matrix.
//!
//! The specification is in `spec/combine.yaml`.
//!
//! The textbook sums `sum (c_i u_i)^2` and `sum_i sum_j c_i c_j u(x_i, x_j)` overflow or
//! underflow when a term is near the square root of the largest or the smallest value of
//! the type. The functions here divide each term by the largest term `m` first, sum the
//! squares of the quotients (each at most 1) and multiply the square root of the sum by `m`.
//! A matrix is read in row-major order: the entry of row `i` and column `j` is
//! `r[i * n + j]`.

use crate::error::{
    Error, check_all_finite, check_all_non_negative, check_len, check_not_empty, invalid, value,
};
use crate::float::Float;

/// The checks of `c` and `u` that every function of the module makes; returns `n`.
fn check_c_u<T: Float>(c: &[T], u: &[T]) -> Result<usize, Error> {
    check_not_empty("c", c)?;
    check_all_finite("c", c)?;
    check_len("u", u, c.len())?;
    check_all_non_negative("u", u)?;
    Ok(c.len())
}

/// Checks a square matrix of `n * n` finite entries (row-major) that is symmetric (bit for
/// bit) and has diagonal entries that `diagonal` accepts.
fn check_matrix<T: Float>(
    name: &'static str,
    m: &[T],
    n: usize,
    diagonal: impl Fn(T) -> bool,
    reason: &'static str,
) -> Result<(), Error> {
    let len = n
        .checked_mul(n)
        .ok_or(invalid(name, "the matrix is too large"))?;
    check_len(name, m, len)?;
    check_all_finite(name, m)?;
    for (i, row) in m.chunks_exact(n).enumerate() {
        if !row.get(i).is_some_and(|d| diagonal(*d)) {
            return Err(invalid(name, reason));
        }
        for (j, mij) in row.iter().enumerate().skip(i + 1) {
            if m.get(j * n + i) != Some(mij) {
                return Err(invalid(name, "the matrix must be symmetric"));
            }
        }
    }
    Ok(())
}

/// The sum `s = sum_i sum_(j >= i) g_ij` with `g_ij = (w_i w_j) e_ij`, doubled for `j > i`,
/// over a symmetric matrix `e` (row-major, already scaled), and the rule for a negative sum
/// (design point G6): a negative `s` with `|s| <= n^2 EPSILON sum |g_ij|` is 0 (rounding),
/// a larger negative `s` is [`Error::NoValue`].
fn quadratic_form<T: Float>(
    w: impl Fn(usize) -> T,
    e: impl Fn(usize, usize) -> T,
    n: usize,
) -> Result<T, Error> {
    let mut s = T::ZERO;
    let mut a = T::ZERO;
    for i in 0..n {
        let wi = w(i);
        for j in i..n {
            let mut g = (wi * w(j)) * e(i, j);
            if j > i {
                g = T::TWO * g;
            }
            s = s + g;
            a = a + g.abs();
        }
    }
    if s >= T::ZERO {
        return Ok(s);
    }
    let nn = T::from_u32(u32::try_from(n).unwrap_or(u32::MAX));
    if -s <= nn * nn * T::EPSILON * a {
        Ok(T::ZERO)
    } else {
        Err(Error::NoValue {
            reason: "the matrix gives a negative variance (it is not positive semidefinite)",
        })
    }
}

/// Tells you how uncertain a result is when you know the uncertainty of each independent input and how much each input changes the result.
///
/// The combined standard uncertainty of uncorrelated inputs:
/// `u_c = sqrt(sum_i (c_i u_i)^2)`.
///
/// `c` holds the sensitivity coefficients `c_i = df/dx_i`, `u` the standard uncertainties
/// `u(x_i)`, both of length `n`. Method: `m = max_i |c_i| u_i`; `u_c = 0` when `m = 0`; else
/// `u_c = m sqrt(sum_i (|c_i| u_i / m)^2)`, summed in the order of `i`.
///
/// # Usage
///
/// Use for independent inputs; for correlated ones use the correlated or covariance form.
/// `c[i]` is in output unit per input unit; `u[i] >= 0` is in the input unit.
/// `c` is non-empty and finite; `u` has the same length. `f32` and `f64` are supported.
/// Pass standard uncertainties, not variances or expanded uncertainties.
///
/// # Validation order
/// Checks `c` (nonempty, finite), then `u` (matching length, finite, nonnegative).
/// Shared inputs are unchanged; nonfinite result arithmetic gives `NoValue`.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `c` is empty or holds a value that is not finite (name `"c"`),
/// or when `u` has a length other than `n` or a value that is not finite and at least 0
/// (name `"u"`). [`Error::NoValue`] when a term `|c_i| u_i` or the result is above the
/// largest finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_gum::combined_standard_uncertainty;
/// // y = x1 + 2 x2 with u(x1) = 3, u(x2) = 2: u_c = sqrt(9 + 16) = 5.
/// let uc = combined_standard_uncertainty(&[1.0_f64, 2.0], &[3.0, 2.0])?;
/// assert_eq!(uc, 5.0);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/combine.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// Get `c` from [`sensitivity_coefficients`](crate::sensitivity_coefficients) or write it by hand, then pass the result to [`expanded_uncertainty`](crate::expanded_uncertainty). For linked inputs use [`combined_standard_uncertainty_correlated`] or [`combined_standard_uncertainty_covariance`]. The formula is the first-order [law of propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty).
///
/// # See also
///
/// - [`combined_standard_uncertainty_correlated`]: takes a correlation matrix.
/// - [`combined_standard_uncertainty_covariance`]: takes a covariance matrix.
/// - [`second_order_standard_uncertainty`](crate::second_order_standard_uncertainty): adds second-order terms for a model.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/combine.md#combined_standard_uncertainty`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.1.2, eq. (10), p. 19`: formula; read directly.
/// <!-- bib:end -->
pub fn combined_standard_uncertainty<T: Float>(c: &[T], u: &[T]) -> Result<T, Error> {
    check_c_u(c, u)?;
    let m = c
        .iter()
        .zip(u)
        .fold(T::ZERO, |m, (ci, ui)| m.max(ci.abs() * *ui));
    let m = value(m)?;
    if m <= T::ZERO {
        return Ok(T::ZERO);
    }
    let s = c.iter().zip(u).fold(T::ZERO, |s, (ci, ui)| {
        let t = (ci.abs() * *ui) / m;
        s + t * t
    });
    value(m * s.sqrt())
}

/// Tells you how uncertain a result is when some inputs are linked, and you give the strength of each link as a correlation.
///
/// The combined standard uncertainty of correlated inputs:
/// `u_c^2 = sum_i sum_j c_i c_j u_i u_j r_ij`.
///
/// `c` and `u` as in [`combined_standard_uncertainty`]; `r` is the `n x n` correlation matrix
/// in row-major order. Method: `t_i = c_i u_i`, `m = max_i |t_i|`, `u_c = 0` when `m = 0`;
/// `w_i = t_i / m`; `s` is the sum of `g_ij = (w_i w_j) r_ij` over `j >= i` (doubled for
/// `j > i`) in the order of `i`, then `j`; a negative `s` follows the rule of design point G6
/// (`PLAN.md`); `u_c = m sqrt(s)`.
///
/// # Usage
///
/// Use with `u` and correlation coefficients; use the covariance form for covariances.
/// `c[i]` is in output unit per input unit; `u[i] >= 0` is in the input unit.
/// `r` is `n x n`, row-major, symmetric bit for bit, diagonal 1, entries in `[-1, 1]`.
/// Do not pass a covariance matrix as `r`. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks `c`, then `u`, then `r` (shape, finite entries, symmetry, diagonal and range).
/// Signed zeros compare as equal in symmetry checks. Shared inputs are unchanged;
/// a materially negative quadratic form or nonfinite result gives `NoValue`.
///
/// # Errors
///
/// As [`combined_standard_uncertainty`], and [`Error::InvalidInput`] (name `"r"`) when `r` has
/// a length other than `n * n`, an entry that is not finite or not in `[-1, 1]`, a diagonal
/// entry other than 1, or is not symmetric. [`Error::NoValue`] when `r` gives a negative
/// variance (it is not positive semidefinite).
///
/// # Examples
///
/// ```
/// use ricemath_gum::combined_standard_uncertainty_correlated;
/// // y = x1 - x2 with fully correlated inputs of equal uncertainty: u_c = 0.
/// let r = [1.0_f64, 1.0, 1.0, 1.0];
/// let uc = combined_standard_uncertainty_correlated(&[1.0, -1.0], &[0.5, 0.5], &r)?;
/// assert_eq!(uc, 0.0);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/combine.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// Use it in place of [`combined_standard_uncertainty`] when you know correlations. With a covariance table use [`combined_standard_uncertainty_covariance`]. [`uncertainty_budget`](crate::uncertainty_budget) calls it when you give `r`. See [correlation](https://en.wikipedia.org/wiki/Correlation).
///
/// # See also
///
/// - [`combined_standard_uncertainty`]: independent inputs, no matrix.
/// - [`combined_standard_uncertainty_covariance`]: takes covariances, not correlations.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/combine.md#combined_standard_uncertainty_correlated`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.2.2, eqs. (14)-(16), p. 21`: formula; read directly.
/// <!-- bib:end -->
pub fn combined_standard_uncertainty_correlated<T: Float>(
    c: &[T],
    u: &[T],
    r: &[T],
) -> Result<T, Error> {
    let n = check_c_u(c, u)?;
    check_matrix(
        "r",
        r,
        n,
        |d| d.to_f64().to_bits() == 1.0_f64.to_bits(),
        "each diagonal entry must be 1",
    )?;
    if !r.iter().all(|v| v.abs() <= T::ONE) {
        return Err(invalid("r", "each entry must be at least -1 and at most 1"));
    }
    let t = |i: usize| match (c.get(i), u.get(i)) {
        (Some(ci), Some(ui)) => *ci * *ui,
        _ => T::NAN,
    };
    let m = (0..n).fold(T::ZERO, |m, i| m.max(t(i).abs()));
    let m = value(m)?;
    if m <= T::ZERO {
        return Ok(T::ZERO);
    }
    let s = quadratic_form(
        |i| t(i) / m,
        |i, j| r.get(i * n + j).copied().unwrap_or(T::NAN),
        n,
    )?;
    value(m * s.sqrt())
}

/// Tells you how uncertain a result is when you give the covariance table of the inputs.
///
/// The combined standard uncertainty from the covariance matrix of the inputs:
/// `u_c^2 = sum_i sum_j c_i c_j v_ij`.
///
/// `c` as in [`combined_standard_uncertainty`]; `v` is the `n x n` covariance matrix in
/// row-major order (`v_ii = u(x_i)^2`, `v_ij = u(x_i, x_j)`). Method: `mc = max_i |c_i|`,
/// `mv = max_ij |v_ij|`, `u_c = 0` when one of them is 0; `s` is the sum of
/// `g_ij = ((c_i / mc) (c_j / mc)) (v_ij / mv)` over `j >= i` (doubled for `j > i`) in the
/// order of `i`, then `j`; a negative `s` follows the rule of design point G6 (`PLAN.md`);
/// `u_c = mc (sqrt(mv) sqrt(s))`.
///
/// # Usage
///
/// Use with a covariance matrix; with `u` and correlations use the correlated form.
/// `c[i]` is in output unit per input unit; `v[i * n + j]` is in unit(i) times unit(j).
/// `v` is `n x n`, row-major, symmetric bit for bit, diagonal `>= 0`.
/// The diagonal holds variances `u^2`, not `u`. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks `c` (nonempty, finite), then `v` (shape, finite entries, symmetry,
/// nonnegative diagonal). Shared inputs are unchanged; a materially negative quadratic
/// form or nonfinite result gives `NoValue`.
///
/// # Errors
///
/// [`Error::InvalidInput`] as [`combined_standard_uncertainty`] for `c`, and (name `"v"`)
/// when `v` has a length other than `n * n`, an entry that is not finite, a negative diagonal
/// entry, or is not symmetric. [`Error::NoValue`] when `v` gives a negative variance or the
/// result is above the largest finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_gum::combined_standard_uncertainty_covariance;
/// // u(x1)^2 = 4, u(x2)^2 = 9, u(x1, x2) = 3; y = x1 + x2: u_c^2 = 4 + 9 + 6 = 19.
/// let v = [4.0_f64, 3.0, 3.0, 9.0];
/// let uc = combined_standard_uncertainty_covariance(&[1.0, 1.0], &v)?;
/// assert!((uc - 19.0_f64.sqrt()).abs() <= 4.0 * f64::EPSILON * uc);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/combine.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// Use it when you have covariances and not correlations; with `u` and correlations call [`combined_standard_uncertainty_correlated`]. See [covariance matrix](https://en.wikipedia.org/wiki/Covariance_matrix).
///
/// # See also
///
/// - [`combined_standard_uncertainty_correlated`]: takes `u` and correlations.
/// - [`output_covariance`]: covariance matrix of several outputs.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/combine.md#combined_standard_uncertainty_covariance`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.2.2, eq. (13), p. 21`: formula; read directly.
/// <!-- bib:end -->
pub fn combined_standard_uncertainty_covariance<T: Float>(c: &[T], v: &[T]) -> Result<T, Error> {
    check_not_empty("c", c)?;
    check_all_finite("c", c)?;
    let n = c.len();
    check_matrix(
        "v",
        v,
        n,
        |d| d >= T::ZERO,
        "each diagonal entry must be at least 0",
    )?;
    let mc = c.iter().fold(T::ZERO, |m, ci| m.max(ci.abs()));
    let mv = v.iter().fold(T::ZERO, |m, vij| m.max(vij.abs()));
    if mc <= T::ZERO || mv <= T::ZERO {
        return Ok(T::ZERO);
    }
    let s = quadratic_form(
        |i| c.get(i).copied().unwrap_or(T::NAN) / mc,
        |i, j| v.get(i * n + j).copied().unwrap_or(T::NAN) / mv,
        n,
    )?;
    value(mc * (mv.sqrt() * s.sqrt()))
}

/// Restore a product of finite factors without overflowing intermediate products.
fn covariance_product<T: Float>(factors: [T; 4]) -> Result<T, Error> {
    let mut mantissa = 1.0;
    let mut exponent = 0;
    for factor in factors {
        let (fraction, power) = libm::frexp(factor.to_f64());
        mantissa *= fraction;
        exponent += power;
    }
    value(T::from_f64(libm::scalbn(mantissa, exponent)))
}
/// Compute `out = c v c^T` in row-major order (`c` is `m x n`).
/// Uses scaled nested sums, G6 diagonals, and bitwise symmetric output.
///
/// # Usage
///
/// Use for `m` outputs that share `n` inputs: `c` holds the sensitivity coefficients row by
/// row, `v` is the `n x n` covariance matrix of the inputs, and `out` receives the `m x m`
/// covariance matrix of the outputs.
///
/// # Citation
/// Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the
/// spec are in `spec/multivariate.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
///
/// - [`output_correlation`] converts the result to a correlation matrix.
/// - [`combined_standard_uncertainty_covariance`] is the case of one output.
///
/// # Validation order
/// Checks positive `m` first, then `c` (nonempty complete finite rows),
/// `v` (shape, finiteness, symmetry, nonnegative diagonal), and `out` length.
/// Output entries have the product of their output quantities' units. Earlier entries
/// can be written before an arithmetic error; validation errors leave `out` unchanged.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `m`, empty, nonrectangular or nonfinite `c`,
/// invalid `v` (as in [`combined_standard_uncertainty_covariance`]), or an `out`
/// length other than `m * m`, checked in that order. [`Error::NoValue`] for a
/// negative variance beyond G6 rounding tolerance or a nonfinite result.
///
/// # Examples
///
/// ```
/// ricemath_gum::combine::output_covariance(&[1.0_f64], 1, &[3.0], &mut [0.0]).unwrap();
/// ```
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/combine.md#output_covariance`
///
/// - `JCGM (2011). JCGM 102:2011, Supplement 2 to the GUM: Extension to any number of output quantities.` `missing`: formula; not read.
///
/// Source gap: `source not read: locator missing, read none`.
/// <!-- bib:end -->
pub fn output_covariance<T: Float>(c: &[T], m: usize, v: &[T], out: &mut [T]) -> Result<(), Error> {
    if m == 0 {
        return Err(invalid("m", "must be at least 1"));
    }
    check_not_empty("c", c)?;
    if c.len() % m != 0 {
        return Err(invalid("c", "must have m complete rows"));
    }
    check_all_finite("c", c)?;
    let n = c.len() / m;
    check_matrix("v", v, n, |d| d >= T::ZERO, "diagonal must be nonnegative")?;
    let len = m.checked_mul(m).ok_or(invalid("out", "matrix too large"))?;
    check_len("out", out, len)?;
    let mv = v.iter().fold(T::ZERO, |a, b| a.max(b.abs()));
    for (i, ci) in c.chunks_exact(n).enumerate() {
        let mi = ci.iter().fold(T::ZERO, |a, b| a.max(b.abs()));
        for (j, cj) in c.chunks_exact(n).enumerate().skip(i) {
            let mj = cj.iter().fold(T::ZERO, |a, b| a.max(b.abs()));
            let mut s = T::ZERO;
            if mi > T::ZERO && mj > T::ZERO && mv > T::ZERO {
                let e = |p: usize, q: usize| v.get(p * n + q).copied().unwrap_or(T::NAN) / mv;
                if i == j {
                    s = quadratic_form(|p| ci.get(p).copied().unwrap_or(T::NAN) / mi, e, n)?;
                } else {
                    for (p, cp) in ci.iter().enumerate() {
                        let inner = cj
                            .iter()
                            .enumerate()
                            .fold(T::ZERO, |a, (q, cq)| a + e(p, q) * (*cq / mj));
                        s = s + (*cp / mi) * inner;
                    }
                }
            }
            let entry = covariance_product([s, mi, mj, mv])?;
            for index in [i * m + j, j * m + i] {
                if let Some(slot) = out.get_mut(index) {
                    *slot = entry;
                }
            }
        }
    }
    Ok(())
}
/// Convert row-major `m x m` covariance to bitwise symmetric correlation.
/// Divide by the larger standard uncertainty first; the diagonal is exactly one.
///
/// # Usage
///
/// Use to read the correlation of outputs from their covariance matrix `u_y` (`m x m`,
/// symmetric, positive diagonal); `out` receives `m * m` values.
///
/// # Citation
/// Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the
/// spec are in `spec/multivariate.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
///
/// - [`output_covariance`] computes the covariance matrix of the outputs.
/// - [`combined_standard_uncertainty_correlated`] takes a correlation matrix of the inputs.
///
/// # Validation order
/// Checks positive `m`, then `u_y` (matrix shape, finiteness and symmetry),
/// then `out` length. A nonpositive variance gives `NoValue` before writes.
/// `u_y` uses products of output units; `out` is dimensionless. Arithmetic errors
/// can leave earlier entries written; validation errors leave `out` unchanged.
///
/// # Errors
///
/// [`Error::InvalidInput`] for zero `m`, a wrong-sized, nonfinite or asymmetric
/// `u_y`, or a wrong-sized `out`, in that order. [`Error::NoValue`] for any
/// nonpositive diagonal or a nonfinite correlation.
///
/// # Examples
///
/// ```
/// ricemath_gum::combine::output_correlation(&[4.0_f64], 1, &mut [0.0]).unwrap();
/// ```
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/combine.md#output_correlation`
///
/// - `JCGM (2011). JCGM 102:2011, Supplement 2 to the GUM: Extension to any number of output quantities.` `missing`: formula; not read.
/// <!-- bib:end -->
pub fn output_correlation<T: Float>(u_y: &[T], m: usize, out: &mut [T]) -> Result<(), Error> {
    if m == 0 {
        return Err(invalid("m", "must be at least 1"));
    }
    check_matrix("u_y", u_y, m, |_| true, "finite diagonal required")?;
    check_len("out", out, u_y.len())?;
    if (0..m).any(|i| u_y.get(i * m + i).is_some_and(|d| *d <= T::ZERO)) {
        return Err(Error::NoValue {
            reason: "correlation requires positive variances",
        });
    }
    for i in 0..m {
        let si = u_y.get(i * m + i).copied().unwrap_or(T::NAN).sqrt();
        for j in i..m {
            let sj = u_y.get(j * m + j).copied().unwrap_or(T::NAN).sqrt();
            let entry = if i == j {
                T::ONE
            } else {
                value((u_y.get(i * m + j).copied().unwrap_or(T::NAN) / si.max(sj)) / si.min(sj))?
            };
            for index in [i * m + j, j * m + i] {
                if let Some(slot) = out.get_mut(index) {
                    *slot = entry;
                }
            }
        }
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/combine.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{
        combined_standard_uncertainty, combined_standard_uncertainty_correlated,
        combined_standard_uncertainty_covariance,
    };
    use crate::error::Error;

    #[test]
    fn small_cases_are_exact() {
        assert_eq!(combined_standard_uncertainty(&[3.0_f64], &[2.0]), Ok(6.0));
        assert_eq!(combined_standard_uncertainty(&[-3.0_f32], &[2.0]), Ok(6.0));
        assert_eq!(
            combined_standard_uncertainty(&[0.0_f64, 0.0], &[1.0, 2.0]),
            Ok(0.0)
        );
        let r = [1.0_f64, 0.0, 0.0, 1.0];
        assert_eq!(
            combined_standard_uncertainty_correlated(&[3.0, 4.0], &[1.0, 1.0], &r),
            Ok(5.0)
        );
        let v = [9.0_f64, 0.0, 0.0, 16.0];
        assert_eq!(
            combined_standard_uncertainty_covariance(&[1.0, 1.0], &v),
            Ok(5.0)
        );
    }

    #[test]
    fn errors() {
        assert!(matches!(
            combined_standard_uncertainty::<f64>(&[], &[]),
            Err(Error::InvalidInput { name: "c", .. })
        ));
        assert!(matches!(
            combined_standard_uncertainty(&[1.0_f64], &[-1.0]),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        let not_symmetric = [1.0_f64, 0.5, 0.25, 1.0];
        assert!(matches!(
            combined_standard_uncertainty_correlated(&[1.0, 1.0], &[1.0, 1.0], &not_symmetric),
            Err(Error::InvalidInput { name: "r", .. })
        ));
        let not_psd = [1.0_f64, 2.0, 2.0, 1.0];
        assert!(matches!(
            combined_standard_uncertainty_covariance(&[1.0, -1.0], &not_psd),
            Err(Error::NoValue { .. })
        ));
        assert!(matches!(
            combined_standard_uncertainty(&[1e300_f64], &[1e300]),
            Err(Error::NoValue { .. })
        ));
    }
    #[test]
    fn negative_variance_rounding_allowance_accumulates_magnitudes() {
        // This scaled matrix has nonnegative diagonals and an exact sum of -8 eps,
        // within the documented 2^2 eps allowance times an absolute sum near four.
        let result = super::quadratic_form(
            |_| 1.0_f64,
            |i, j| {
                if i == j {
                    1.0 - 4.0 * f64::EPSILON
                } else {
                    -1.0
                }
            },
            2,
        )
        .unwrap();
        assert_eq!(result.to_bits(), 0.0_f64.to_bits());
    }
}
