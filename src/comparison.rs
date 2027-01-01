//! Scores for laboratory comparisons, degrees of equivalence and consensus values with dark
//! uncertainty.
//!
//! The specification is in `spec/comparison.yaml` and the tests are in `tests/comparison.rs`.
//!
//! Public signatures (the spec file holds the formulas, the input rules and the citations):
//!
//! ```text
//! pub fn en_number<T: Float>(x: T, expanded_u_x: T, x_ref: T, expanded_u_ref: T) -> Result<T, Error>
//! pub fn zeta_score<T: Float>(x: T, u_x: T, x_ref: T, u_ref: T) -> Result<T, Error>
//! pub fn z_score<T: Float>(x: T, assigned: T, sigma_pt: T) -> Result<T, Error>
//! pub fn z_prime_score<T: Float>(x: T, assigned: T, sigma_pt: T, u_assigned: T) -> Result<T, Error>
//! pub fn score_class<T: Float>(score: T, kind: ScoreKind) -> Result<ScoreClass, Error>
//! pub fn degree_of_equivalence<T: Float>(x: T, u_x: T, x_ref: T, u_ref: T, covariance: T) -> Result<(T, T, T), Error>
//! pub fn degree_of_equivalence_to_weighted_mean<T: Float>(values: &[T], uncertainties: &[T], i: usize) -> Result<(T, T, T), Error>
//! pub fn pairwise_degree_of_equivalence<T: Float>(x_i: T, u_i: T, x_j: T, u_j: T) -> Result<(T, T, T), Error>
//! pub fn consistency_chi_square<T: Float>(values: &[T], uncertainties: &[T]) -> Result<(T, usize, T), Error>
//! pub fn consensus_dersimonian_laird<T: Float>(values: &[T], uncertainties: &[T]) -> Result<(T, T, T), Error>
//! pub fn consensus_mandel_paule<T: Float>(values: &[T], uncertainties: &[T]) -> Result<(T, T, T), Error>
//! ```
//!
//! The functions allocate nothing: the sums are recomputed where a second pass needs them.
//! `score_class` is withdrawn (see `docs/WITHDRAWN.md`); users compare a score with their own limits.

use crate::error::{Error, check_all_finite, invalid, value};
use crate::float::Float;

/// The coverage factor of the expanded uncertainty of a degree of equivalence.
const K_EXPANDED: f64 = 2.0;
/// The most doublings that bracket the Mandel-Paule root.
const BRACKET_STEPS: u32 = 2000;
/// The most bisection steps of the Mandel-Paule root.
const BISECTION_STEPS: u32 = 4000;

/// The kind of a score, for [`score_class`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ScoreKind {
    /// The `En` number.
    En,
    /// The zeta score.
    Zeta,
    /// The z score.
    Z,
    /// The z' score.
    ZPrime,
}

/// The class of a score.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[repr(u8)]
pub enum ScoreClass {
    /// At or inside the first limit.
    Satisfactory,
    /// Above the warning limit, at or inside the action limit (never for `En`).
    Questionable,
    /// Above the action limit (for `En`: above 1).
    Unsatisfactory,
}

fn check_finite<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() {
        Ok(())
    } else {
        Err(invalid(name, "must be finite"))
    }
}

fn check_non_negative<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v >= T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and at least 0"))
    }
}

fn check_positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// `sqrt(a^2 + b^2)` scaled by the larger term, so that it does not overflow.
fn root_sum_squares<T: Float>(a: T, b: T) -> T {
    let (a, b) = (a.abs(), b.abs());
    let m = a.max(b);
    if m == T::ZERO {
        return T::ZERO;
    }
    let (p, q) = (a / m, b / m);
    m * (p * p + q * q).sqrt()
}

fn ratio<T: Float>(num: T, den: T) -> Result<T, Error> {
    if den == T::ZERO {
        return Err(Error::NoValue {
            reason: "the denominator of the score is 0",
        });
    }
    value(num / den)
}

/// Checks the lists of the consensus functions: at least two values, equal lengths, finite
/// values, finite positive uncertainties.
fn check_lists<T: Float>(values: &[T], uncertainties: &[T]) -> Result<(), Error> {
    if values.len() < 2 {
        return Err(invalid("values", "must hold at least two values"));
    }
    check_all_finite("values", values)?;
    if uncertainties.len() != values.len() {
        return Err(invalid("uncertainties", "has the wrong length"));
    }
    if uncertainties.iter().all(|u| u.is_finite() && *u > T::ZERO) {
        Ok(())
    } else {
        Err(invalid(
            "uncertainties",
            "each value must be finite and greater than 0",
        ))
    }
}

/// The weighted mean and the sum of weights for the weights `1 / (u_j^2 + tau2)`.
fn weighted<T: Float>(values: &[T], uncertainties: &[T], tau2: T) -> (T, T) {
    let mut sw = T::ZERO;
    let mut swx = T::ZERO;
    for (x, u) in values.iter().zip(uncertainties) {
        let w = T::ONE / (*u * *u + tau2);
        sw = sw + w;
        swx = swx + w * *x;
    }
    (swx / sw, sw)
}

/// The sum `w_j (x_j - m)^2` for the weights `1 / (u_j^2 + tau2)`.
fn chi_sum<T: Float>(values: &[T], uncertainties: &[T], tau2: T, m: T) -> T {
    let mut s = T::ZERO;
    for (x, u) in values.iter().zip(uncertainties) {
        let d = *x - m;
        s = s + d * d / (*u * *u + tau2);
    }
    s
}

fn count<T: Float>(n: usize) -> Result<T, Error> {
    u32::try_from(n)
        .map(T::from_u32)
        .map_err(|_| invalid("values", "has too many values"))
}

/// The En number: the difference to a reference over the root of the sum of the squared
/// expanded uncertainties.
///
/// `En = (x - x_ref) / sqrt(U_x^2 + U_ref^2)`.
///
/// # Usage
///
/// `x` and `x_ref` are in one unit; `expanded_u_x` and `expanded_u_ref` are expanded
/// uncertainties in the same unit, finite and at least 0. Users compare the number with their own limits.
/// Accuracy: a few `eps`.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that is not finite, or an uncertainty
/// that is negative. [`Error::NoValue`] when both uncertainties are 0 or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::en_number;
/// let en = en_number(10.3_f64, 0.2, 10.0, 0.1).unwrap();
/// assert!((en - 1.3416407864998738).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`zeta_score`] for standard uncertainties; [`score_class`] for the class.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#en_number`
///
/// - `Eurachem (2021). Selection, Use and Interpretation of Proficiency Testing Schemes. 3rd edition.` `7.2.4 a) to d), pp. 16-17`: formula; read directly.
/// <!-- bib:end -->
pub fn en_number<T: Float>(x: T, expanded_u_x: T, x_ref: T, expanded_u_ref: T) -> Result<T, Error> {
    check_finite("x", x)?;
    check_non_negative("expanded_u_x", expanded_u_x)?;
    check_finite("x_ref", x_ref)?;
    check_non_negative("expanded_u_ref", expanded_u_ref)?;
    ratio(x - x_ref, root_sum_squares(expanded_u_x, expanded_u_ref))
}

/// The zeta score: the difference to a reference over the root of the sum of the squared
/// standard uncertainties.
///
/// `zeta = (x - x_ref) / sqrt(u_x^2 + u_ref^2)`.
///
/// # Usage
///
/// Same unit for the four arguments; `u_x` and `u_ref` are standard uncertainties, finite and
/// at least 0. Users compare the score with their own limits.
///
/// # Errors
///
/// As [`en_number`], with the names `"u_x"` and `"u_ref"`.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::zeta_score;
/// let z = zeta_score(10.3_f64, 0.1, 10.0, 0.1).unwrap();
/// assert!((z - 0.3 / 0.02_f64.sqrt()).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`en_number`]; [`score_class`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#zeta_score`
///
/// - `Eurachem (2021). Selection, Use and Interpretation of Proficiency Testing Schemes. 3rd edition.` `7.2.4 a) to d), pp. 16-17`: formula; read directly.
/// <!-- bib:end -->
pub fn zeta_score<T: Float>(x: T, u_x: T, x_ref: T, u_ref: T) -> Result<T, Error> {
    check_finite("x", x)?;
    check_non_negative("u_x", u_x)?;
    check_finite("x_ref", x_ref)?;
    check_non_negative("u_ref", u_ref)?;
    ratio(x - x_ref, root_sum_squares(u_x, u_ref))
}

/// The z score: the difference to the assigned value in units of the standard deviation for
/// proficiency assessment.
///
/// `z = (x - assigned) / sigma_pt`.
///
/// # Usage
///
/// `x` and `assigned` in one unit, finite; `sigma_pt` in the same unit, finite and greater
/// than 0. Users compare the score with their own limits.
///
/// # Errors
///
/// [`Error::InvalidInput`] names `"x"`, `"assigned"` or `"sigma_pt"`. [`Error::NoValue`] when
/// the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::z_score;
/// assert_eq!(z_score(12.0_f64, 10.0, 0.5).unwrap(), 4.0);
/// ```
///
/// # See also
///
/// [`z_prime_score`]; [`score_class`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#z_score`
///
/// - `Eurachem (2021). Selection, Use and Interpretation of Proficiency Testing Schemes. 3rd edition.` `7.2.4 a) to d), pp. 16-17`: formula; read directly.
/// <!-- bib:end -->
pub fn z_score<T: Float>(x: T, assigned: T, sigma_pt: T) -> Result<T, Error> {
    check_finite("x", x)?;
    check_finite("assigned", assigned)?;
    check_positive("sigma_pt", sigma_pt)?;
    ratio(x - assigned, sigma_pt)
}

/// The z' score: the z score with the standard uncertainty of the assigned value added.
///
/// `z' = (x - assigned) / sqrt(sigma_pt^2 + u_assigned^2)`.
///
/// # Usage
///
/// As [`z_score`]; `u_assigned` is the standard uncertainty of the assigned value, finite and
/// at least 0, in the unit of `x`.
///
/// # Errors
///
/// As [`z_score`], with the name `"u_assigned"`.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::z_prime_score;
/// assert_eq!(z_prime_score(12.0_f64, 10.0, 0.3, 0.4).unwrap(), 4.0);
/// ```
///
/// # See also
///
/// [`z_score`]; [`score_class`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#z_prime_score`
///
/// - `Eurachem (2021). Selection, Use and Interpretation of Proficiency Testing Schemes. 3rd edition.` `7.2.4 a) to d), pp. 16-17`: formula; read directly.
/// <!-- bib:end -->
pub fn z_prime_score<T: Float>(x: T, assigned: T, sigma_pt: T, u_assigned: T) -> Result<T, Error> {
    check_finite("x", x)?;
    check_finite("assigned", assigned)?;
    check_positive("sigma_pt", sigma_pt)?;
    check_non_negative("u_assigned", u_assigned)?;
    ratio(x - assigned, root_sum_squares(sigma_pt, u_assigned))
}

/// Withdrawn: the class limits have no clear free source, see `docs/WITHDRAWN.md`.
///
/// Every call returns [`Error::NoValue`] with the reason
/// `withdrawn: no clear free source, see docs/WITHDRAWN.md`, for every input.
///
/// # Usage
///
/// Do not call this function. Compare the score with your own limits.
///
/// # Errors
///
/// [`Error::NoValue`] always.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::{ScoreKind, score_class};
/// assert!(score_class(2.5_f64, ScoreKind::Zeta).is_err());
/// ```
///
/// # See also
///
/// [`en_number`], [`zeta_score`], [`z_score`], [`z_prime_score`].
pub fn score_class<T: Float>(_score: T, _kind: ScoreKind) -> Result<ScoreClass, Error> {
    // Closed by the owner's decision of 2026-12-25. Do not work on this. See docs/WITHDRAWN.md.
    Err(Error::NoValue {
        reason: "withdrawn: no clear free source, see docs/WITHDRAWN.md",
    })
}

/// The degree of equivalence of a result to a reference, with its uncertainty.
///
/// `d = x - x_ref`; `u_d^2 = u_x^2 + u_ref^2 - 2 covariance`; expanded with `k = 2`.
/// Returns `(d, u_d, 2 u_d)`.
///
/// # Usage
///
/// All in one unit; `covariance` in the square of that unit. `u_x`, `u_ref` finite, at least 0.
///
/// # Errors
///
/// [`Error::InvalidInput`] names the first argument that is not finite, or a negative
/// uncertainty. [`Error::NoValue`] when `u_d^2` is negative (a covariance that is too large)
/// or the result overflows.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::degree_of_equivalence;
/// let (d, u, big_u) = degree_of_equivalence(10.3_f64, 0.3, 10.0, 0.4, 0.0).unwrap();
/// assert!((d - 0.3).abs() < 1e-14 && (u - 0.5).abs() < 1e-14 && (big_u - 1.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`pairwise_degree_of_equivalence`]; [`degree_of_equivalence_to_weighted_mean`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#degree_of_equivalence`
///
/// - `Bich, W.; Cox, M. G.; Estler, W. T.; Nielsen, L.; Woeger, W. (2002). Proposed guidelines for the evaluation of key comparison data. BIPM working document CCAUV/02-36 (a draft).` `eq. 3 and 4`: formula; read directly.
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.2.2, eq. (13), p. 21`: formula; read directly.
/// <!-- bib:end -->
pub fn degree_of_equivalence<T: Float>(
    x: T,
    u_x: T,
    x_ref: T,
    u_ref: T,
    covariance: T,
) -> Result<(T, T, T), Error> {
    check_finite("x", x)?;
    check_non_negative("u_x", u_x)?;
    check_finite("x_ref", x_ref)?;
    check_non_negative("u_ref", u_ref)?;
    check_finite("covariance", covariance)?;
    let var = u_x * u_x + u_ref * u_ref - T::TWO * covariance;
    if var < T::ZERO {
        return Err(Error::NoValue {
            reason: "the variance of the difference is negative",
        });
    }
    let u_d = value(var.sqrt())?;
    Ok((
        value(x - x_ref)?,
        u_d,
        value(T::from_f64(K_EXPANDED) * u_d)?,
    ))
}

/// The degree of equivalence of two independent results.
///
/// `d = x_i - x_j`; `u_d^2 = u_i^2 + u_j^2`; expanded with `k = 2`. Returns `(d, u_d, 2 u_d)`.
///
/// # Usage
///
/// All in one unit; the uncertainties are finite and at least 0.
///
/// # Errors
///
/// As [`degree_of_equivalence`].
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::pairwise_degree_of_equivalence;
/// let (d, u, _) = pairwise_degree_of_equivalence(1.0_f64, 0.3, 0.0, 0.4).unwrap();
/// assert!((d - 1.0).abs() < 1e-14 && (u - 0.5).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`degree_of_equivalence`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#pairwise_degree_of_equivalence`
///
/// - `Bich, W.; Cox, M. G.; Estler, W. T.; Nielsen, L.; Woeger, W. (2002). Proposed guidelines for the evaluation of key comparison data. BIPM working document CCAUV/02-36 (a draft).` `section 5, step 4(c)ii`: formula; read directly.
/// <!-- bib:end -->
pub fn pairwise_degree_of_equivalence<T: Float>(
    x_i: T,
    u_i: T,
    x_j: T,
    u_j: T,
) -> Result<(T, T, T), Error> {
    degree_of_equivalence(x_i, u_i, x_j, u_j, T::ZERO)
}

/// The degree of equivalence of result `i` to the inverse-variance weighted mean of all.
///
/// With `w_j = 1 / u_j^2`, `x_ref = sum w_j x_j / sum w_j`, `u_ref^2 = 1 / sum w_j`:
/// `d = x_i - x_ref` and `u_d^2 = u_i^2 - u_ref^2` (derived for this crate: the covariance of
/// `x_i` and `x_ref` is `u_ref^2`). Returns `(d, u_d, 2 u_d)`.
///
/// # Usage
///
/// At least two values, finite, in one unit; uncertainties of the same length, finite and
/// greater than 0; `i` is the zero-based index of the result.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"values"`, `"uncertainties"` or `"i"`. [`Error::NoValue`] on
/// overflow or a negative `u_d^2` from rounding.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::degree_of_equivalence_to_weighted_mean;
/// let (d, _, _) = degree_of_equivalence_to_weighted_mean(&[10.0_f64, 12.0, 11.0], &[0.5; 3], 0).unwrap();
/// assert!((d + 1.0).abs() < 1e-14);
/// ```
///
/// # See also
///
/// [`consistency_chi_square`]; [`consensus_dersimonian_laird`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#degree_of_equivalence_to_weighted_mean`
///
/// - `Bich, W.; Cox, M. G.; Estler, W. T.; Nielsen, L.; Woeger, W. (2002). Proposed guidelines for the evaluation of key comparison data. BIPM working document CCAUV/02-36 (a draft).` `eq. 1 to 5, Appendix C`: formula; read directly.
/// <!-- bib:end -->
pub fn degree_of_equivalence_to_weighted_mean<T: Float>(
    values: &[T],
    uncertainties: &[T],
    i: usize,
) -> Result<(T, T, T), Error> {
    check_lists(values, uncertainties)?;
    let (Some(x_i), Some(u_i)) = (values.get(i), uncertainties.get(i)) else {
        return Err(invalid("i", "must be less than the number of values"));
    };
    let (x_ref, sw) = weighted(values, uncertainties, T::ZERO);
    let var = *u_i * *u_i - T::ONE / sw;
    if var.is_nan() || var < T::ZERO {
        return Err(Error::NoValue {
            reason: "the variance of the difference is not positive",
        });
    }
    let u_d = value(var.sqrt())?;
    Ok((
        value(*x_i - x_ref)?,
        u_d,
        value(T::from_f64(K_EXPANDED) * u_d)?,
    ))
}

/// The upper tail of the chi-square distribution with `dof` degrees of freedom at `chi2`,
/// from the finite sums for whole degrees of freedom.
fn chi_square_upper<T: Float>(chi2: T, dof: u32) -> T {
    if chi2 <= T::ZERO {
        return T::ONE;
    }
    let h = chi2 * T::HALF;
    let ln_h = h.ln();
    let mut sum = T::ZERO;
    if dof % 2 == 0 {
        for j in 0..dof / 2 {
            let jf = T::from_u32(j);
            sum = sum + (-h + jf * ln_h - (jf + T::ONE).ln_gamma()).exp();
        }
    } else {
        for j in 1..=(dof - 1) / 2 {
            let jf = T::from_u32(j) - T::HALF;
            sum = sum + (-h + jf * ln_h - (jf + T::ONE).ln_gamma()).exp();
        }
        sum = sum + h.sqrt().erfc();
    }
    sum.min(T::ONE)
}

/// The chi-square statistic of the consistency of results with their weighted mean.
///
/// `chi2 = sum w_j (x_j - x_ref)^2`, `w_j = 1 / u_j^2`, `dof = n - 1`, and `p` the upper tail
/// of the chi-square distribution at `chi2`. Returns `(chi2, dof, p)`.
///
/// # Usage
///
/// At least two values, finite, in one unit; uncertainties of the same length, finite and
/// greater than 0. A small `p` says that the results differ more than their uncertainties
/// allow. `p` is computed by finite sums over whole degrees of freedom: its cost grows with `n`.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"values"` or `"uncertainties"`; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::consistency_chi_square;
/// let (chi2, dof, _p) = consistency_chi_square(&[10.0_f64, 12.0, 11.0], &[0.5; 3]).unwrap();
/// assert_eq!(dof, 2);
/// assert!((chi2 - 8.0).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`consensus_dersimonian_laird`]; [`consensus_mandel_paule`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#consistency_chi_square`
///
/// - `Bich, W.; Cox, M. G.; Estler, W. T.; Nielsen, L.; Woeger, W. (2002). Proposed guidelines for the evaluation of key comparison data. BIPM working document CCAUV/02-36 (a draft).` `section 5, step 3`: formula; read directly.
/// <!-- bib:end -->
pub fn consistency_chi_square<T: Float>(
    values: &[T],
    uncertainties: &[T],
) -> Result<(T, usize, T), Error> {
    check_lists(values, uncertainties)?;
    let (m, _) = weighted(values, uncertainties, T::ZERO);
    let chi2 = value(chi_sum(values, uncertainties, T::ZERO, m))?;
    let dof = values.len() - 1;
    let dof32 = u32::try_from(dof).map_err(|_| invalid("values", "has too many values"))?;
    Ok((chi2, dof, chi_square_upper(chi2, dof32)))
}

/// The mean and its standard uncertainty for the random-effects weights, with `tau2`.
fn consensus_from<T: Float>(
    values: &[T],
    uncertainties: &[T],
    tau2: T,
) -> Result<(T, T, T), Error> {
    let (m, sw) = weighted(values, uncertainties, tau2);
    Ok((value(m)?, value((T::ONE / sw).sqrt())?, tau2))
}

/// The consensus value with dark uncertainty by the DerSimonian-Laird moment estimator.
///
/// Random-effects model `x_j = mu + lambda_j + e_j`, `var(lambda_j) = tau^2`,
/// `var(e_j) = u_j^2`. With `w_j = 1 / u_j^2`, `S1 = sum w_j`, `S2 = sum w_j^2` and
/// `Q = sum w_j (x_j - x_ref)^2`: `tau2 = max(0, (Q - (n - 1)) / (S1 - S2 / S1))`, then
/// `w*_j = 1 / (u_j^2 + tau2)`, `mean = sum w*_j x_j / sum w*_j`, `u_mean^2 = 1 / sum w*_j`.
/// Returns `(mean, u_mean, tau2)`.
///
/// # Usage
///
/// At least two values, finite, in one unit; uncertainties of the same length, finite and
/// greater than 0. `tau2` is in the square of that unit. `u_mean` does not include the
/// uncertainty of `tau2`; it is too small for few laboratories (under about 6). The formulas
/// are those of Huang et al., arXiv:2109.12526, eq. 1 and 2, and the uncertainty of the mean is
/// the one of Paule and Mandel (1982), section 6 (both read); `DerSimonian` and Laird (1986) was
/// not read. The tests check the defining equation `Q = (n - 1) + tau2 (S1 - S2 / S1)` when `tau2 > 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"values"` or `"uncertainties"`; [`Error::NoValue`] on overflow.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::consensus_dersimonian_laird;
/// let (mean, u, tau2) = consensus_dersimonian_laird(&[10.0_f64, 12.0, 11.0], &[0.5; 3]).unwrap();
/// assert!((mean - 11.0).abs() < 1e-12 && (tau2 - 0.75).abs() < 1e-12);
/// assert!((u - 0.5773502691896258).abs() < 1e-12);
/// ```
///
/// # See also
///
/// [`consensus_mandel_paule`]; [`consistency_chi_square`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#consensus_dersimonian_laird`
///
/// - `Huang; Morikawa; Friede; Hattori (2021). arXiv:2109.12526 (title not recorded). https://arxiv.org/abs/2109.12526` `eq. 1 and 2, p. 9`: formula; read directly.
/// - `Paule, R. C.; Mandel, J. (1982). Consensus Values and Weighting Factors. Journal of Research of the National Bureau of Standards 87(5), 377-385. doi:10.6028/jres.087.022` `section 6, p. 381`: formula; read directly.
/// - `DerSimonian, R.; Laird, N. (1986). Meta-analysis in clinical trials. Controlled Clinical Trials 7(3), 177-188. doi:10.1016/0197-2456(86)90046-2` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn consensus_dersimonian_laird<T: Float>(
    values: &[T],
    uncertainties: &[T],
) -> Result<(T, T, T), Error> {
    check_lists(values, uncertainties)?;
    let (m, s1) = weighted(values, uncertainties, T::ZERO);
    let q = chi_sum(values, uncertainties, T::ZERO, m);
    let mut s2 = T::ZERO;
    for u in uncertainties {
        let w = T::ONE / (*u * *u);
        s2 = s2 + w * w;
    }
    let dof = count::<T>(values.len() - 1)?;
    let tau2 = value((q - dof) / (s1 - s2 / s1))?.max(T::ZERO);
    consensus_from(values, uncertainties, tau2)
}

/// `F(tau2) = sum (x_j - m)^2 / (u_j^2 + tau2) - (n - 1)`.
fn mandel_paule_f<T: Float>(values: &[T], uncertainties: &[T], tau2: T, dof: T) -> T {
    let (m, _) = weighted(values, uncertainties, tau2);
    chi_sum(values, uncertainties, tau2, m) - dof
}

/// The consensus value with dark uncertainty by the Mandel-Paule estimator.
///
/// `tau2` is the root `>= 0` of `F(tau2) = sum (x_j - m(tau2))^2 / (u_j^2 + tau2) - (n - 1)`,
/// with `m(tau2)` the weighted mean for the weights `1 / (u_j^2 + tau2)`; `tau2 = 0` when
/// `F(0) <= 0`. `F` falls as `tau2` grows: the root is bracketed by doubling and found by
/// bisection. Mean and `u_mean` as for [`consensus_dersimonian_laird`]. Returns
/// `(mean, u_mean, tau2)`.
///
/// # Usage
///
/// As [`consensus_dersimonian_laird`], with the same limit: `u_mean` does not include the
/// uncertainty of `tau2` and is too small for few laboratories (under about 6). The formulas
/// are those of Paule and Mandel (1982), eq. 1, 3, 5 and 6 (read; the paper uses Newton steps,
/// the code uses bisection). The tests check the defining equation `F(tau2) = 0` when `tau2 > 0`.
///
/// # Errors
///
/// [`Error::InvalidInput`] named `"values"` or `"uncertainties"`; [`Error::NoValue`] on
/// overflow; [`Error::NoConvergence`] when no bracket is found.
///
/// # Examples
///
/// ```
/// use ricemath_gum::comparison::consensus_mandel_paule;
/// let (mean, _u, tau2) = consensus_mandel_paule(&[10.0_f64, 12.0, 11.0], &[0.5; 3]).unwrap();
/// assert!((mean - 11.0).abs() < 1e-12 && (tau2 - 0.75).abs() < 1e-10);
/// ```
///
/// # See also
///
/// [`consensus_dersimonian_laird`]; [`consistency_chi_square`].
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/comparison.md#consensus_mandel_paule`
///
/// - `Paule, R. C.; Mandel, J. (1982). Consensus Values and Weighting Factors. Journal of Research of the National Bureau of Standards 87(5), 377-385. doi:10.6028/jres.087.022` `eq. 1, 3, 5, 6`: formula; read directly.
/// <!-- bib:end -->
pub fn consensus_mandel_paule<T: Float>(
    values: &[T],
    uncertainties: &[T],
) -> Result<(T, T, T), Error> {
    check_lists(values, uncertainties)?;
    let dof = count::<T>(values.len() - 1)?;
    if mandel_paule_f(values, uncertainties, T::ZERO, dof) <= T::ZERO {
        return consensus_from(values, uncertainties, T::ZERO);
    }
    let mut lo = T::ZERO;
    let mut hi = T::ONE;
    let (mut min, mut max) = (T::INFINITY, -T::INFINITY);
    for v in values {
        min = min.min(*v);
        max = max.max(*v);
    }
    let spread = max - min;
    if spread > T::ZERO {
        hi = spread * spread;
    }
    let mut bracketed = false;
    for _ in 0..BRACKET_STEPS {
        if mandel_paule_f(values, uncertainties, hi, dof) <= T::ZERO {
            bracketed = true;
            break;
        }
        lo = hi;
        hi = hi * T::TWO;
        if !hi.is_finite() {
            break;
        }
    }
    if !bracketed {
        return Err(Error::NoConvergence {
            reason: "no bracket of the Mandel-Paule root",
        });
    }
    for _ in 0..BISECTION_STEPS {
        let mid = lo + (hi - lo) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if mandel_paule_f(values, uncertainties, mid, dof) > T::ZERO {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    consensus_from(values, uncertainties, lo + (hi - lo) * T::HALF)
}

#[rustfmt::skip]
#[path = "generated/comparison.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod tests {
    use super::{consensus_dersimonian_laird, consensus_mandel_paule, en_number};

    #[test]
    fn hand_cases() {
        let en = en_number(10.3_f64, 0.2, 10.0, 0.1).unwrap();
        assert!((en - 1.341_640_786_499_873_8).abs() < 1e-13);
        let v = [10.0_f64, 12.0, 11.0];
        let (_, _, t1) = consensus_dersimonian_laird(&v, &[0.5; 3]).unwrap();
        let (_, _, t2) = consensus_mandel_paule(&v, &[0.5; 3]).unwrap();
        assert!((t1 - 0.75).abs() < 1e-12 && (t2 - 0.75).abs() < 1e-10);
    }
}
