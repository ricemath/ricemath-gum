//! Conformity decisions from a measured value with a standard uncertainty: the probability that
//! the true value is inside a tolerance interval, acceptance limits, guard bands, decision rules,
//! capability indices, and the consumer and producer risks of a production process.
//!
//! Notation: measured value `y` with standard uncertainty `u`; tolerance limits `lower` (`T_L`)
//! and `upper` (`T_U`); acceptance limits `A_L` and `A_U`. After the measurement the knowledge of the
//! true value is a normal distribution N(y, u^2), or a scaled Student t distribution with `nu`
//! degrees of freedom (`nu = +inf` gives the normal distribution). All values have the unit of
//! the measurand; probabilities and indices have no unit. A tolerance limit that is absent is
//! written `-inf` (lower) or `+inf` (upper).
//!
//! Source status: JCGM 106:2012 (the role of measurement uncertainty in conformity assessment)
//! was not read. Every formula is derived from the definition of probability; the names follow
//! common use. The citations are in `spec/conformity.yaml`.
//!
//! Left out, with the reason: the first-order versions with uncertainties (`_u`, `_propagate`)
//! because a probability, a decision and a risk are not a measurand that has an uncertainty (the
//! derivative of a probability is a difference of densities, a different quantity); separate
//! `_upper` and `_lower` functions because a limit of `+inf` or `-inf` gives the one-sided
//! probability from [`conformity_probability`]; `_f32` functions because every function is
//! generic over `f32` and `f64`.
//!
//! ```text
//! pub fn conformity_probability<T: Float>(y: T, u: T, nu: T, lower: T, upper: T) -> Result<T, Error>
//! pub fn nonconformance_probability<T: Float>(y: T, u: T, nu: T, lower: T, upper: T) -> Result<T, Error>
//! pub fn acceptance_limits<T: Float>(lower: T, upper: T, u: T, min_probability: T) -> Result<(T, T), Error>
//! pub fn guard_band_simple<T: Float>(expanded_uncertainty: T, multiplier: T) -> Result<T, Error>
//! pub fn acceptance_limits_guarded<T: Float>(lower: T, upper: T, w: T) -> Result<(T, T), Error>
//! pub fn decision<T: Float>(y: T, u: T, lower: T, upper: T, rule: DecisionRule<T>) -> Result<DecisionResult<T>, Error>
//! pub fn measurement_capability_index<T: Float>(lower: T, upper: T, u: T) -> Result<T, Error>
//! pub fn test_uncertainty_ratio<T: Float>(lower: T, upper: T, expanded_uncertainty: T) -> Result<T, Error>
//! pub fn consumer_risk<T: Float>(y0: T, u0: T, lower: T, upper: T, a_lower: T, a_upper: T, u_m: T) -> Result<T, Error>
//! pub fn producer_risk<T: Float>(y0: T, u0: T, lower: T, upper: T, a_lower: T, a_upper: T, u_m: T) -> Result<T, Error>
//! ```

use crate::error::{Error, invalid, value};
use crate::float::Float;
use crate::normal::{normal_cdf, normal_quantile};
use crate::student_t::student_t_cdf;

#[path = "conformity_nodes.rs"]
mod nodes;

use nodes::{GL_NODES, GL_WEIGHTS};

/// The outcome of a conformity decision.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// The item conforms by the rule.
    Accept,
    /// The item does not conform by the rule.
    Reject,
}

/// A decision rule for [`decision`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum DecisionRule<T> {
    /// Accept when `lower <= y <= upper`.
    SimpleAcceptance,
    /// Accept when `lower + w <= y <= upper - w` (`w` in the unit of `y`; it may be negative).
    GuardBand(T),
    /// Accept when the conformity probability is at least this value, in `(0, 1)`.
    MinProbability(T),
}

/// The result of [`decision`]: the outcome and the conformity probability (normal distribution).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DecisionResult<T> {
    /// Accept or reject.
    pub decision: Decision,
    /// The probability that the true value is inside the tolerance, from N(y, u^2).
    pub probability: T,
}

/// Distribution function of the standardised variable: normal for infinite `nu`, else Student t.
fn cdf<T: Float>(x: T, nu: T) -> Result<T, Error> {
    if nu.is_finite() {
        student_t_cdf(x, nu)
    } else {
        normal_cdf(x)
    }
}

/// Checks that `v` is finite and greater than 0.
fn positive<T: Float>(name: &'static str, v: T) -> Result<(), Error> {
    if v.is_finite() && v > T::ZERO {
        Ok(())
    } else {
        Err(invalid(name, "must be finite and greater than 0"))
    }
}

/// Checks the pair of limits: not NaN, `lower < upper` (infinite values are allowed).
fn limits<T: Float>(lower: T, upper: T) -> Result<(), Error> {
    if lower.is_nan() || upper.is_nan() || lower >= upper {
        return Err(invalid(
            "lower",
            "limits must not be NaN and lower must be below upper",
        ));
    }
    Ok(())
}

/// Checks that `nu` is greater than 0 (infinity allowed).
fn check_dof<T: Float>(nu: T) -> Result<(), Error> {
    if nu.is_nan() || nu <= T::ZERO {
        return Err(invalid(
            "nu",
            "must be greater than 0 (infinity gives the normal)",
        ));
    }
    Ok(())
}

fn check_probability<T: Float>(name: &'static str, p: T) -> Result<(), Error> {
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid(name, "must be finite and strictly between 0 and 1"));
    }
    Ok(())
}

/// The probability between two standardised limits `a < b`, with tails and no cancellation from 1.
fn between<T: Float>(a: T, b: T, nu: T) -> Result<T, Error> {
    let p = if a >= T::ZERO {
        cdf(-a, nu)? - cdf(-b, nu)?
    } else {
        cdf(b, nu)? - cdf(a, nu)?
    };
    Ok(p.max(T::ZERO))
}

/// Gives the probability that the true value is inside the tolerance interval, given `y` and `u`.
///
/// `P = F((upper - y) / u) - F((lower - y) / u)`, with `F` the Student t distribution function with
/// `nu` degrees of freedom (the normal one for `nu = +inf`). Derived; JCGM 106 not read. The
/// difference is taken in the tail that is nearer to the interval, so a small probability keeps
/// its relative accuracy.
///
/// # Usage
///
/// `y`, `lower`, `upper` and `u` have one unit; `u` is a standard uncertainty. `nu > 0`, or
/// `+inf`. `lower` may be `-inf` and `upper` may be `+inf` (one-sided tolerance). The result is a
/// probability in `[0, 1]`. Accuracy: about 4 `f64` epsilons in absolute value, 1e-10 relative for
/// values down to 1e-30 (checked against mpmath at 60 digits).
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `y` (not finite), `u` (not finite or not above 0), `nu`
/// (NaN or not above 0), or `lower` (NaN, or `lower >= upper`).
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::conformity_probability;
/// let p = conformity_probability(0.0_f64, 1.0, f64::INFINITY, -2.0, 2.0)?;
/// assert!((p - 0.954_499_736_103_641_6).abs() < 1e-13);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 106:2012; locator: missing; read: none. Derived from the definition of probability.
/// # Precision
/// Computes in the caller number type `T`; the `f32` result is good to a few `f32` epsilons.
///
/// # See also
///
/// - [`nonconformance_probability`]: the complement, from the tails.
/// - [`decision`]: a decision rule on this probability.
/// - [`acceptance_limits`]: the limits of `y` for a given probability.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#conformity_probability`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn conformity_probability<T: Float>(y: T, u: T, nu: T, lower: T, upper: T) -> Result<T, Error> {
    if !y.is_finite() {
        return Err(invalid("y", "must be finite"));
    }
    positive("u", u)?;
    check_dof(nu)?;
    limits(lower, upper)?;
    value(between((lower - y) / u, (upper - y) / u, nu)?)
}

/// Gives the probability that the true value is outside the tolerance interval.
///
/// `1 - P` from the two tails: `F((lower - y) / u) + F(-(upper - y) / u)`; no subtraction from 1.
/// Derived; JCGM 106 not read.
///
/// # Usage
///
/// The arguments are those of [`conformity_probability`]. Use it when the probability is small
/// and its relative accuracy counts (1e-10 relative checked down to 1e-30).
///
/// # Errors
///
/// The errors of [`conformity_probability`].
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::nonconformance_probability;
/// let p = nonconformance_probability(0.0_f64, 1.0, f64::INFINITY, -2.0, 2.0)?;
/// assert!((p - 0.045_500_263_896_358_4).abs() < 1e-13);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 106:2012; locator: missing; read: none. Derived from the definition of probability.
/// # Precision
/// Computes in the caller number type `T`.
///
/// # See also
///
/// - [`conformity_probability`]: the probability inside the tolerance.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#nonconformance_probability`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn nonconformance_probability<T: Float>(
    y: T,
    u: T,
    nu: T,
    lower: T,
    upper: T,
) -> Result<T, Error> {
    if !y.is_finite() {
        return Err(invalid("y", "must be finite"));
    }
    positive("u", u)?;
    check_dof(nu)?;
    limits(lower, upper)?;
    value(cdf((lower - y) / u, nu)? + cdf(-(upper - y) / u, nu)?)
}

/// Bisection for the largest `y` above the midpoint with conformity probability `p` (normal).
fn upper_root<T: Float>(lower: T, upper: T, u: T, p: T) -> Result<T, Error> {
    let mut lo = (lower + upper) * T::HALF;
    let mut hi = upper + T::from_f64(50.0) * u;
    for _ in 0..400 {
        let mid = (lo + hi) * T::HALF;
        if mid <= lo || mid >= hi {
            break;
        }
        if conformity_probability(mid, u, T::INFINITY, lower, upper)? >= p {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    Ok(lo)
}

/// Gives the interval `(A_L, A_U)` of measured values whose conformity probability is at least
/// `min_probability` (normal distribution, standard uncertainty `u`).
///
/// One-sided: `A_U = upper - z u` with `z = normal_quantile(min_probability)` (and
/// `A_L = lower + z u`). Two-sided: the end above the midpoint is found by bisection on the
/// conformity probability, the other end is its mirror image. Derived; JCGM 106 not read.
///
/// # Usage
///
/// `lower`, `upper`, `u` have one unit; `min_probability` is in `(0, 1)`. A limit of `+inf` or
/// `-inf` is a one-sided tolerance. A `min_probability` below 0.5 gives limits beyond the
/// tolerance. Accuracy about 1e-12 absolute for tolerances of order 1.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `lower` (NaN or `lower >= upper`), `u`, or
/// `min_probability`; [`Error::NoValue`] when no `y` reaches `min_probability` (the tolerance is
/// too narrow for `u`).
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::acceptance_limits;
/// let (a_lo, a_up) = acceptance_limits(-2.0_f64, f64::INFINITY, 0.5, 0.95)?;
/// assert!((a_lo - (-2.0 + 1.644_853_626_951_472_2 * 0.5)).abs() < 1e-12);
/// assert!(a_up.is_infinite());
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 106:2012; locator: missing; read: none. Derived from the definition of probability.
/// # Precision
/// The bisection stops at the spacing of the type `T`.
///
/// # See also
///
/// - [`acceptance_limits_guarded`]: limits from a guard band width.
/// - [`conformity_probability`]: the function that is inverted.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#acceptance_limits`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn acceptance_limits<T: Float>(
    lower: T,
    upper: T,
    u: T,
    min_probability: T,
) -> Result<(T, T), Error> {
    limits(lower, upper)?;
    positive("u", u)?;
    check_probability("min_probability", min_probability)?;
    let z = normal_quantile(min_probability)?;
    if !lower.is_finite() && !upper.is_finite() {
        return Ok((-T::INFINITY, T::INFINITY));
    }
    if !lower.is_finite() {
        return Ok((-T::INFINITY, value(upper - z * u)?));
    }
    if !upper.is_finite() {
        return Ok((value(lower + z * u)?, T::INFINITY));
    }
    let mid = (lower + upper) * T::HALF;
    if conformity_probability(mid, u, T::INFINITY, lower, upper)? < min_probability {
        return Err(Error::NoValue {
            reason: "no measured value reaches the minimum probability",
        });
    }
    let a_upper = upper_root(lower, upper, u, min_probability)?;
    Ok((lower + upper - a_upper, a_upper))
}

/// Gives the guard band width `w = multiplier * expanded_uncertainty`.
///
/// # Usage
///
/// `expanded_uncertainty` is finite and at least 0, in the unit of the measurand; `multiplier`
/// is finite and has no unit (negative gives a relaxed acceptance). Exact up to one rounding.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `expanded_uncertainty` or `multiplier`.
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::guard_band_simple;
/// assert_eq!(guard_band_simple(0.5_f64, 2.0)?, 1.0);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: the definition `w = r U`, in common use; locator: missing; read: none.
/// # Precision
/// One multiplication in `T`.
///
/// # See also
///
/// - [`acceptance_limits_guarded`]: the limits that use `w`.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#guard_band_simple`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn guard_band_simple<T: Float>(expanded_uncertainty: T, multiplier: T) -> Result<T, Error> {
    if !expanded_uncertainty.is_finite() || expanded_uncertainty < T::ZERO {
        return Err(invalid(
            "expanded_uncertainty",
            "must be finite and at least 0",
        ));
    }
    if !multiplier.is_finite() {
        return Err(invalid("multiplier", "must be finite"));
    }
    value(multiplier * expanded_uncertainty)
}

/// Gives the acceptance limits `(lower + w, upper - w)` for a guard band `w`.
///
/// # Usage
///
/// `w` is finite, in the unit of the measurand; negative `w` widens the acceptance interval.
/// An infinite tolerance limit stays infinite.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `lower` (NaN or `lower >= upper`) or `w` (not finite, or so
/// large that `lower + w` is above `upper - w`).
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::acceptance_limits_guarded;
/// assert_eq!(acceptance_limits_guarded(-2.0_f64, 2.0, 0.5)?, (-1.5, 1.5));
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: the definition of a guard band, in common use; locator: missing; read: none.
/// # Precision
/// One addition in `T` for each limit.
///
/// # See also
///
/// - [`guard_band_simple`]: the width from an expanded uncertainty.
/// - [`decision`]: the rule `GuardBand`.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#acceptance_limits_guarded`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn acceptance_limits_guarded<T: Float>(lower: T, upper: T, w: T) -> Result<(T, T), Error> {
    limits(lower, upper)?;
    if !w.is_finite() {
        return Err(invalid("w", "must be finite"));
    }
    let (a_lower, a_upper) = (lower + w, upper - w);
    if a_lower > a_upper {
        return Err(invalid("w", "the guard band leaves no acceptance interval"));
    }
    Ok((a_lower, a_upper))
}

/// Decides accept or reject for a measured value by a rule, and gives the conformity probability.
///
/// # Usage
///
/// `y`, `u`, `lower`, `upper` as in [`conformity_probability`] with the normal distribution.
/// `SimpleAcceptance` accepts when `lower <= y <= upper`; `GuardBand(w)` accepts when
/// `lower + w <= y <= upper - w`; `MinProbability(p)` accepts when the probability is at least `p`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the names of [`conformity_probability`], and `w` (not finite) or
/// `p` (not in `(0, 1)`) for the rule.
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::{decision, Decision, DecisionRule};
/// let r = decision(1.9_f64, 0.5, -2.0, 2.0, DecisionRule::GuardBand(0.5))?;
/// assert_eq!(r.decision, Decision::Reject);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 106:2012; locator: missing; read: none. Derived from the definition of the rules.
/// # Precision
/// As [`conformity_probability`].
///
/// # See also
///
/// - [`acceptance_limits`]: the limits of the `MinProbability` rule.
/// - [`acceptance_limits_guarded`]: the limits of the `GuardBand` rule.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#decision`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn decision<T: Float>(
    y: T,
    u: T,
    lower: T,
    upper: T,
    rule: DecisionRule<T>,
) -> Result<DecisionResult<T>, Error> {
    let probability = conformity_probability(y, u, T::INFINITY, lower, upper)?;
    let accept = match rule {
        DecisionRule::SimpleAcceptance => lower <= y && y <= upper,
        DecisionRule::GuardBand(w) => {
            if !w.is_finite() {
                return Err(invalid("w", "must be finite"));
            }
            lower + w <= y && y <= upper - w
        }
        DecisionRule::MinProbability(p) => {
            check_probability("p", p)?;
            probability >= p
        }
    };
    let decision = if accept {
        Decision::Accept
    } else {
        Decision::Reject
    };
    Ok(DecisionResult {
        decision,
        probability,
    })
}

/// Gives the measurement capability index `(upper - lower) / (4 u)`.
///
/// # Usage
///
/// `lower` and `upper` are finite, `u` is a standard uncertainty in the same unit. No unit.
/// A definition in common use; not read from a source.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `lower` (not finite or `lower >= upper`) or `u`.
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::measurement_capability_index;
/// assert_eq!(measurement_capability_index(-2.0_f64, 2.0, 0.5)?, 2.0);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: a definition in common use; locator: missing; read: none.
/// # Precision
/// Two operations in `T`.
///
/// # See also
///
/// - [`test_uncertainty_ratio`]: the same idea with an expanded uncertainty.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#measurement_capability_index`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn measurement_capability_index<T: Float>(lower: T, upper: T, u: T) -> Result<T, Error> {
    if !lower.is_finite() || !upper.is_finite() || lower >= upper {
        return Err(invalid(
            "lower",
            "limits must be finite and lower below upper",
        ));
    }
    positive("u", u)?;
    value((upper - lower) / (T::from_f64(4.0) * u))
}

/// Gives the test uncertainty ratio `(upper - lower) / (2 U)`.
///
/// # Usage
///
/// `expanded_uncertainty` is `U` in the unit of the limits. No unit. A definition in common
/// use; not read from a source.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `lower` or `expanded_uncertainty`.
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::test_uncertainty_ratio;
/// assert_eq!(test_uncertainty_ratio(-2.0_f64, 2.0, 0.5)?, 4.0);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: a definition in common use; locator: missing; read: none.
/// # Precision
/// Two operations in `T`.
///
/// # See also
///
/// - [`measurement_capability_index`]: the version with a standard uncertainty.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/conformity.md#test_uncertainty_ratio`
///
/// - `JCGM (2012). JCGM 106:2012, The role of measurement uncertainty in conformity assessment.` `missing`: see-also; not read.
/// <!-- bib:end -->
pub fn test_uncertainty_ratio<T: Float>(
    lower: T,
    upper: T,
    expanded_uncertainty: T,
) -> Result<T, Error> {
    if !lower.is_finite() || !upper.is_finite() || lower >= upper {
        return Err(invalid(
            "lower",
            "limits must be finite and lower below upper",
        ));
    }
    positive("expanded_uncertainty", expanded_uncertainty)?;
    value((upper - lower) / (T::TWO * expanded_uncertainty))
}

/// The most panels that the risk integral may use.
const MAX_PANELS: f64 = 2_000_000.0;

/// Probability that a measurement of a true value `eta` is outside `[a_lower, a_upper]`.
fn rejected<T: Float>(eta: T, a_lower: T, a_upper: T, u_m: T) -> T {
    let tail = |x: T| normal_cdf(x).unwrap_or(T::ZERO);
    tail((a_lower - eta) / u_m) + tail(-(a_upper - eta) / u_m)
}

/// Probability that a measurement of `eta` is inside `[a_lower, a_upper]`.
fn accepted<T: Float>(eta: T, a_lower: T, a_upper: T, u_m: T) -> T {
    let (a, b) = ((a_lower - eta) / u_m, (a_upper - eta) / u_m);
    between(a, b, T::INFINITY).unwrap_or(T::ZERO)
}

/// Integral of `g0 * f` over `[from, to]` by 16-point Gauss-Legendre panels of width `h` at most.
fn panels<T: Float, F: Fn(T) -> T>(
    from: T,
    to: T,
    h: T,
    g0: &impl Fn(T) -> T,
    f: &F,
) -> Result<T, Error> {
    if to <= from {
        return Ok(T::ZERO);
    }
    let count = libm::ceil(((to - from) / h).to_f64());
    if count > MAX_PANELS {
        return Err(Error::NoValue {
            reason: "the risk integral needs too many panels (u_m is too small for u0)",
        });
    }
    let n = T::from_f64(count.max(1.0));
    let width = (to - from) / n;
    let mut total = T::ZERO;
    let mut k = T::ZERO;
    while k < n {
        let centre = from + (k + T::HALF) * width;
        let half = width * T::HALF;
        let mut sum = T::ZERO;
        for (x, w) in GL_NODES.iter().zip(GL_WEIGHTS.iter()) {
            let d = half * T::from_f64(*x);
            let (p, m) = (centre + d, centre - d);
            sum = sum + T::from_f64(*w) * (g0(p) * f(p) + g0(m) * f(m));
        }
        total = total + sum * half;
        k = k + T::ONE;
    }
    Ok(total)
}

/// Shared integral of the two global risks; `inside` selects the producer risk.
fn risk<T: Float>(
    y0: T,
    u0: T,
    lower: T,
    upper: T,
    a_lower: T,
    a_upper: T,
    u_m: T,
    inside: bool,
) -> Result<T, Error> {
    if !y0.is_finite() {
        return Err(invalid("y0", "must be finite"));
    }
    positive("u0", u0)?;
    limits(lower, upper)?;
    if a_lower.is_nan() || a_upper.is_nan() || a_lower > a_upper {
        return Err(invalid(
            "a_lower",
            "limits must not be NaN and a_lower must not exceed a_upper",
        ));
    }
    positive("u_m", u_m)?;
    let norm = T::ONE / (u0 * (T::TWO * T::PI).sqrt());
    let g0 = |eta: T| {
        let z = (eta - y0) / u0;
        norm * (-(z * z) * T::HALF).exp()
    };
    let h = u0.min(u_m);
    let span = T::from_f64(10.0) * u0;
    let (r_lo, r_hi) = (y0 - span, y0 + span);
    let total = if inside {
        let f = |eta: T| rejected(eta, a_lower, a_upper, u_m);
        panels(lower.max(r_lo), upper.min(r_hi), h, &g0, &f)?
    } else {
        let f = |eta: T| accepted(eta, a_lower, a_upper, u_m);
        panels(r_lo, lower.min(r_hi), h, &g0, &f)? + panels(upper.max(r_lo), r_hi, h, &g0, &f)?
    };
    value(total)
}

/// Gives the consumer risk: the probability that an item is out of tolerance and accepted.
///
/// The items have true values N(`y0`, `u0` squared) (the prior); a measurement with standard
/// uncertainty `u_m` accepts when the measured value is in `[a_lower, a_upper]`. The risk is the
/// integral over the true value `eta` outside `[lower, upper]` of the prior density `g0(eta)`
/// times `Phi((A_U - eta) / u_m) - Phi((A_L - eta) / u_m)`. Derived; JCGM 106 not read. Computed by 16-point Gauss-Legendre
/// panels of width `min(u0, u_m)` over `y0 +- 10 u0` (the prior mass beyond is about 1e-23).
///
/// # Usage
///
/// All values have the unit of the measurand. A limit may be infinite. The measured accuracy
/// against mpmath is 1e-12 absolute in `f64` (tests: 1e-12) and 2e-5 in `f32`.
///
/// # Errors
///
/// [`Error::InvalidInput`] with name `y0`, `u0`, `lower` (NaN or `lower >= upper`), `a_lower`
/// (NaN or above `a_upper`) or `u_m`; [`Error::NoValue`] when `u_m` is so small against `u0`
/// that more than two million panels are needed.
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::consumer_risk;
/// let r = consumer_risk(0.0_f64, 1.0, -2.0, 2.0, -2.0, 2.0, 0.5)?;
/// assert!((r - 0.012_388_749_307_823_3).abs() < 1e-12);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 106:2012; locator: missing; read: none. Derived from the definition of the risk.
/// # Precision
/// 1e-12 absolute in `f64` for the generated cases.
///
/// # See also
///
/// - [`producer_risk`]: the probability that a good item is rejected.
/// - [`acceptance_limits`]: limits that set the risk.
pub fn consumer_risk<T: Float>(
    y0: T,
    u0: T,
    lower: T,
    upper: T,
    a_lower: T,
    a_upper: T,
    u_m: T,
) -> Result<T, Error> {
    risk(y0, u0, lower, upper, a_lower, a_upper, u_m, false)
}

/// Gives the producer risk: the probability that an item is in tolerance and rejected.
///
/// The integral over `eta` inside `[lower, upper]` of `g0(eta)` times
/// `1 - Phi((A_U - eta) / u_m) + Phi((A_L - eta) / u_m)`; the model and the method are those of [`consumer_risk`]. Derived;
/// JCGM 106 not read.
///
/// # Usage
///
/// As [`consumer_risk`]. Accuracy 1e-12 absolute in `f64`.
///
/// # Errors
///
/// The errors of [`consumer_risk`].
///
/// # Examples
///
/// ```
/// use ricemath_gum::conformity::producer_risk;
/// let r = producer_risk(0.0_f64, 1.0, -2.0, 2.0, -2.0, 2.0, 0.5)?;
/// assert!((r - 0.040_526_755_531_767_54).abs() < 1e-12);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 106:2012; locator: missing; read: none. Derived from the definition of the risk.
/// # Precision
/// 1e-12 absolute in `f64` for the generated cases.
///
/// # See also
///
/// - [`consumer_risk`]: the probability that a bad item is accepted.
pub fn producer_risk<T: Float>(
    y0: T,
    u0: T,
    lower: T,
    upper: T,
    a_lower: T,
    a_upper: T,
    u_m: T,
) -> Result<T, Error> {
    risk(y0, u0, lower, upper, a_lower, a_upper, u_m, true)
}

#[rustfmt::skip]
#[path = "generated/conformity.rs"]
mod forms;
pub use forms::*;
