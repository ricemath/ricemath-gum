//! The summary of the model values of a Monte Carlo run (JCGM 101): the estimate, the
//! standard uncertainty, the probabilistically symmetric coverage interval and the shortest
//! coverage interval.
//!
//! The specification is in `spec/summary.yaml`.
//!
//! [`mc_summary`] sorts `values` ascending in place (`sort_unstable_by` with a total order;
//! no allocation). With `M` values and 1-based order statistics `y_(1) <= ... <= y_(M)`:
//!
//! ```text
//! q = floor(p M + 1/2), computed in f64 from p.to_f64() and M (exact integers below 2^53)
//! r = (M - q) / 2 when M - q is even, else (M - q + 1) / 2
//! q < 1 or r < 1 or r + q > M: Error::InvalidInput "values" (too few values for p)
//! mean: the compensated (Kahan-Babuska / Neumaier) sum of the sorted values, divided by M
//! standard_uncertainty: sqrt(S / (M - 1)), S the compensated sum of (y - mean)^2
//! symmetric interval: [y_(r), y_(r + q)]
//! shortest interval: [y_(s), y_(s + q)] with s in 1 ..= M - q the smallest index whose
//!   width y_(s + q) - y_(s) (computed in T) is the smallest
//! ```
//!
//! Integer to float conversions use [`Float::from_u32`] (an `M` above `u32::MAX` is
//! [`Error::InvalidInput`] `"values"`). There is no `as` cast.

use crate::error::{Error, check_all_finite, invalid, value};
use crate::float::Float;

/// Type A evaluation of repeated observations, in their original measurement unit.
///
/// # Units
/// Mean, standard deviation and standard uncertainty use the observation unit;
/// degrees of freedom are dimensionless.
/// # Domain
/// Successful evaluations return finite fields, nonnegative deviations and positive
/// degrees of freedom. Public-field construction accepts any values without validation.
/// # Examples
/// ```
/// let a: ricemath_gum::summary::TypeA<f64> =
///     ricemath_gum::summary::type_a_evaluation(&[1.0, 3.0])?;
/// assert_eq!(a.mean.to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_a.yaml`.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeA<T> {
    /// Arithmetic mean of the observations.
    /// Contract: [`TypeA`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [TypeA#citation] for source, locator and read status, and
    /// [TypeA#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::TypeA<f64>| record.mean;
    /// ```
    pub mean: T,
    /// Unbiased sample standard deviation.
    /// Contract: [`TypeA`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [TypeA#citation] for source, locator and read status, and
    /// [TypeA#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::TypeA<f64>| record.standard_deviation;
    /// ```
    pub standard_deviation: T,
    /// Standard deviation of the mean.
    /// Contract: [`TypeA`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [TypeA#citation] for source, locator and read status, and
    /// [TypeA#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::TypeA<f64>| record.standard_uncertainty;
    /// ```
    pub standard_uncertainty: T,
    /// Number of observations minus one, dimensionless.
    /// Contract: [`TypeA`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [TypeA#citation] for source, locator and read status, and
    /// [TypeA#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::TypeA<f64>| record.degrees_of_freedom;
    /// ```
    pub degrees_of_freedom: T,
}

/// Evaluate repeated observations with compensated mean and squared-deviation sums.
/// # Usage
/// Supply at least two finite observations in the same unit. Order is preserved.
/// # Validation order
/// Checks `values` count first (two through `u32::MAX`), then finite entries.
/// Shared observations are unchanged.
///
/// # Errors
/// [`Error::InvalidInput`] names `values` for fewer than two observations, nonfinite
/// entries, or a count above `u32::MAX`. Nonfinite arithmetic gives [`Error::NoValue`].
/// # Examples
/// ```
/// let a = ricemath_gum::summary::type_a_evaluation(&[1.0_f64, 3.0]).unwrap();
/// assert_eq!(a.mean.to_bits(), 2.0_f64.to_bits());
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_a.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_a_covariance_of_means`], [`type_a_correlation`], [`mc_summary`].
pub fn type_a_evaluation<T: Float>(values: &[T]) -> Result<TypeA<T>, Error> {
    let n = observation_count("values", values)?;
    evaluate_observations(values, n)
}

/// Covariance of the means of paired observations, in the product of their units.
/// # Usage
/// Supply equally sized slices of at least two finite, paired observations.
/// # Validation order
/// Checks `x` count and finiteness, then `y` length and finiteness.
/// Shared observations are unchanged.
///
/// # Errors
/// [`Error::InvalidInput`] names `x` for its count or nonfinite entries, then `y`
/// for a different length or nonfinite entries. Nonfinite arithmetic gives [`Error::NoValue`].
/// # Examples
/// ```
/// let c = ricemath_gum::summary::type_a_covariance_of_means(&[1.0_f64, 3.0], &[2.0, 6.0]).unwrap();
/// assert!((c - 2.0).abs() <= f64::EPSILON);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_a.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_a_evaluation`], [`type_a_correlation`].
pub fn type_a_covariance_of_means<T: Float>(x: &[T], y: &[T]) -> Result<T, Error> {
    let n = paired_count(x, y)?;
    let mx = value(compensated_sum(x.iter().copied()) / T::from_u32(n))?;
    let my = value(compensated_sum(y.iter().copied()) / T::from_u32(n))?;
    covariance_of_means(x, y, mx, my, n)
}

/// Dimensionless correlation of the means of paired observations.
/// # Usage
/// Supply paired finite observations with nonzero uncertainties; clamp rounding to `[-1, 1]`.
/// # Validation order
/// Checks `x` count and finiteness, then `y` length and finiteness.
/// Zero uncertainty gives `NoValue`; shared observations are unchanged.
///
/// # Errors
/// Inputs are checked in order, as for [`type_a_covariance_of_means`]. A zero
/// uncertainty or nonfinite arithmetic gives [`Error::NoValue`].
/// # Examples
/// ```
/// let r = ricemath_gum::summary::type_a_correlation(&[1.0_f64, 3.0], &[2.0, 6.0]).unwrap();
/// assert!((r - 1.0).abs() <= 8.0 * f64::EPSILON);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/type_a.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`type_a_evaluation`], [`type_a_covariance_of_means`].
pub fn type_a_correlation<T: Float>(x: &[T], y: &[T]) -> Result<T, Error> {
    let n = paired_count(x, y)?;
    let a = evaluate_observations(x, n)?;
    let b = evaluate_observations(y, n)?;
    if a.standard_uncertainty <= T::ZERO || b.standard_uncertainty <= T::ZERO {
        return Err(Error::NoValue {
            reason: "a mean has zero uncertainty",
        });
    }
    let denominator = a.standard_uncertainty * b.standard_uncertainty;
    let r = value(covariance_of_means(x, y, a.mean, b.mean, n)? / denominator)?;
    Ok(r.max(-T::ONE).min(T::ONE))
}

/// Check the logical count separately from storage, so its limit needs no huge buffer.
fn checked_count(name: &'static str, count: usize, reason: &'static str) -> Result<u32, Error> {
    u32::try_from(count).map_err(|_| invalid(name, reason))
}

fn observation_count<T: Float>(name: &'static str, x: &[T]) -> Result<u32, Error> {
    let n = checked_count(name, x.len(), "too many observations")?;
    if n < 2 {
        return Err(invalid(name, "at least two observations required"));
    }
    check_all_finite(name, x)?;
    Ok(n)
}
fn paired_count<T: Float>(x: &[T], y: &[T]) -> Result<u32, Error> {
    let n = observation_count("x", x)?;
    crate::error::check_len("y", y, x.len())?;
    check_all_finite("y", y)?;
    Ok(n)
}
fn evaluate_observations<T: Float>(x: &[T], n: u32) -> Result<TypeA<T>, Error> {
    let mean = value(compensated_sum(x.iter().copied()) / T::from_u32(n))?;
    let squares = compensated_sum(x.iter().map(|v| {
        let d = *v - mean;
        d * d
    }));
    let standard_deviation = value((squares / T::from_u32(n - 1)).sqrt())?;
    Ok(TypeA {
        mean,
        standard_deviation,
        standard_uncertainty: value(standard_deviation / T::from_u32(n).sqrt())?,
        degrees_of_freedom: T::from_u32(n - 1),
    })
}
fn covariance_of_means<T: Float>(x: &[T], y: &[T], mx: T, my: T, n: u32) -> Result<T, Error> {
    value(
        compensated_sum(x.iter().zip(y).map(|(v, w)| (*v - mx) * (*w - my)))
            / (T::from_u32(n) * T::from_u32(n - 1)),
    )
}

/// The estimate, the standard uncertainty and the two coverage intervals of Monte Carlo values.
///
/// # Units
/// All fields have the unit of the model output.
/// # Domain
/// Successful summaries have finite fields, nonnegative standard uncertainty and ordered
/// endpoints in each interval. Direct construction does not enforce these conditions.
/// # Examples
/// ```
/// let mut values = [1.0_f64, 2.0, 3.0, 4.0];
/// let summary: ricemath_gum::McSummary<f64> = ricemath_gum::mc_summary(&mut values, 0.5)?;
/// assert_eq!(summary.mean.to_bits(), 2.5_f64.to_bits());
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/summary.yaml`.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct McSummary<T> {
    /// The arithmetic mean of the model values (the estimate).
    /// Contract: [`McSummary`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McSummary#citation] for source, locator and read status, and
    /// [McSummary#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::McSummary<f64>| record.mean;
    /// ```
    pub mean: T,
    /// The standard uncertainty, the square root of the unbiased sample variance.
    /// Contract: [`McSummary`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McSummary#citation] for source, locator and read status, and
    /// [McSummary#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::McSummary<f64>| record.standard_uncertainty;
    /// ```
    pub standard_uncertainty: T,
    /// The low end of the probabilistically symmetric coverage interval.
    /// Contract: [`McSummary`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McSummary#citation] for source, locator and read status, and
    /// [McSummary#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::McSummary<f64>| record.symmetric_low;
    /// ```
    pub symmetric_low: T,
    /// The high end of the probabilistically symmetric coverage interval.
    /// Contract: [`McSummary`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McSummary#citation] for source, locator and read status, and
    /// [McSummary#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::McSummary<f64>| record.symmetric_high;
    /// ```
    pub symmetric_high: T,
    /// The low end of the shortest coverage interval.
    /// Contract: [`McSummary`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McSummary#citation] for source, locator and read status, and
    /// [McSummary#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::McSummary<f64>| record.shortest_low;
    /// ```
    pub shortest_low: T,
    /// The high end of the shortest coverage interval.
    /// Contract: [`McSummary`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McSummary#citation] for source, locator and read status, and
    /// [McSummary#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::McSummary<f64>| record.shortest_high;
    /// ```
    pub shortest_high: T,
}

/// Turns the model values of a Monte Carlo run into a mean, an uncertainty and a range.
///
/// The estimate, the standard uncertainty and the coverage intervals of `values`.
///
/// # Usage
///
/// Use this to summarize existing Monte Carlo model values; use
/// [`monte_carlo_fixed`](crate::monte_carlo_fixed) to generate and summarize them together.
/// `values` must be finite, contain at most `u32::MAX` entries, and have enough entries
/// for the coverage probability `p`, which is dimensionless, finite, and in `(0, 1)`.
/// Keep all values in the same output unit; the mean, uncertainty, and interval ends
/// have that unit. The slice is sorted ascending in place: its original order is lost.
/// Interval ends are sampled values, without interpolation; too few values for `p` fail.
/// The mean and standard uncertainty use compensated sums as the module doc states.
///
/// # Validation order
/// Checks finite `values`, then finite `p` in `(0, 1)`, then the u32 count
/// and interval ranks. Sorting occurs after these checks. Arithmetic errors can leave
/// the values sorted; input/rank errors leave them unchanged.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"values"` when a value is not finite, when `M`
/// does not fit in `u32`, or when there are too few values for `p` (`q` below 1, `r` below
/// 1, or `r + q` above `M`). [`Error::InvalidInput`] with the name `"p"` when `p` is not
/// finite or is outside `(0, 1)`. [`Error::NoValue`] when the mean or the standard uncertainty
/// is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_gum::mc_summary;
/// // Six model values in the same measurement unit, with coverage probability 0.5.
/// let mut values = [10.0_f64, 0.0, 12.0, 0.0, 11.0, 0.0];
/// let s = mc_summary(&mut values, 0.5).unwrap();
/// assert_eq!(s.symmetric_low.to_bits(), 0.0_f64.to_bits());
/// assert_eq!(s.symmetric_high.to_bits(), 11.0_f64.to_bits());
/// assert_eq!(s.shortest_low.to_bits(), 0.0_f64.to_bits());
/// assert_eq!(s.shortest_high.to_bits(), 10.0_f64.to_bits());
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/summary.yaml`.
/// # Precision
/// Computes in `T`; only the integer coverage rank `floor(p M + 1/2)` is computed in f64 from `p`.
/// # How it fits
///
/// [`monte_carlo_fixed`](crate::monte_carlo_fixed) and [`monte_carlo_adaptive`](crate::monte_carlo_adaptive) call it. Call it yourself when you ran the trials another way. See the [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method).
///
/// # See also
///
/// - [`monte_carlo_fixed`](crate::monte_carlo_fixed) generates a fixed number of model values.
/// - [`monte_carlo_adaptive`](crate::monte_carlo_adaptive) generates values until its stopping rule is met.
pub fn mc_summary<T: Float>(values: &mut [T], p: T) -> Result<McSummary<T>, Error> {
    check_all_finite("values", values)?;
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and in (0, 1)"));
    }
    let m = checked_count("values", values.len(), "too many values")?;
    let (q, r) = coverage_counts(m, p.to_f64())?;
    values.sort_unstable_by(total_order);
    let mean = value(compensated_sum(values.iter().copied()) / T::from_u32(m))?;
    let squares = compensated_sum(values.iter().copied().map(|y| {
        let delta = y - mean;
        delta * delta
    }));
    let divisor = m
        .checked_sub(1)
        .filter(|n| *n >= 1)
        .ok_or(invalid("values", "too few values for p"))?;
    let standard_uncertainty = value((squares / T::from_u32(divisor)).sqrt())?;
    let (shortest_low, shortest_high) = shortest_ends(values, q, m)?;
    let symmetric_high = r
        .checked_add(q)
        .ok_or(invalid("values", "too few values for p"))?;
    Ok(McSummary {
        mean,
        standard_uncertainty,
        symmetric_low: at(values, r)?,
        symmetric_high: at(values, symmetric_high)?,
        shortest_low,
        shortest_high,
    })
}

/// The comparison of a GUM coverage interval `y -+ U` with a Monte Carlo coverage interval.
///
/// # Units
/// Endpoint differences and numerical tolerance have the output unit; `passed` is a boolean.
/// # Domain
/// Successful results have finite nonnegative differences and a finite nonnegative tolerance.
/// `passed` means both differences are at most that tolerance. Direct construction is unchecked.
/// # Examples
/// ```
/// let v = ricemath_gum::summary::gum_validation(2.0_f64, 1.0, 1.0, 3.0, 1.0, 1)?;
/// assert!(v.passed);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/gum_validation.yaml`.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GumValidation<T> {
    /// `|y - U - low|`, the difference of the low ends.
    /// Contract: [`GumValidation`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [GumValidation#citation] for source, locator and read status, and
    /// [GumValidation#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::GumValidation<f64>| record.d_low;
    /// ```
    pub d_low: T,
    /// `|y + U - high|`, the difference of the high ends.
    /// Contract: [`GumValidation`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [GumValidation#citation] for source, locator and read status, and
    /// [GumValidation#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::GumValidation<f64>| record.d_high;
    /// ```
    pub d_high: T,
    /// The numerical tolerance of the Monte Carlo standard uncertainty.
    /// Contract: [`GumValidation`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [GumValidation#citation] for source, locator and read status, and
    /// [GumValidation#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::GumValidation<f64>| record.delta;
    /// ```
    pub delta: T,
    /// True when both differences are at most `delta`.
    /// Contract: [`GumValidation`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [GumValidation#citation] for source, locator and read status, and
    /// [GumValidation#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::summary::GumValidation<f64>| record.passed;
    /// ```
    pub passed: bool,
}

/// Validate a GUM coverage interval by Monte Carlo (JCGM 101, as recalled; text not read).
/// At equal coverage probabilities, compare `y -+ u_expanded` with `[low, high]`.
/// If rounding exact `u_mc` to `significant_digits` gives integer `c` times `10^l`, delta is `10^l / 2`.
/// # Usage
/// Use after a first-order evaluation (estimate `y`, expanded uncertainty `u_expanded`) and a
/// Monte Carlo run (interval `[low, high]`, standard uncertainty `u_mc`) of the same quantity.
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/gum_validation.yaml`.
/// # Precision
/// Computes `d_low`, `d_high` and the comparison in `T`; the numerical tolerance `delta` is
/// computed in f64 and rounded to `T` once.
/// # See also
/// - [`mc_summary`] gives the Monte Carlo interval and standard uncertainty.
/// - [`expanded_uncertainty`](crate::expanded_uncertainty) gives `u_expanded`.
/// # Validation order
/// Checks `y`, `u_expanded`, `low`, `high`, `u_mc`, then `significant_digits`.
/// Endpoints and estimates must be finite, uncertainties have the stated nonnegative/positive
/// ranges, and digits are in `1..=6`. No shared state is changed.
///
/// # Errors
/// First invalid input gives [`Error::InvalidInput`]: `y`, `low` finite; `u_expanded`
/// finite and nonnegative; `high` finite and >= `low`; `u_mc` finite and positive;
/// `significant_digits` in `1..=6`. Nonfinite differences give [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_gum::summary::gum_validation;
/// let v = gum_validation(10.0_f64, 0.5, 9.5, 10.5, 0.25, 2).unwrap();
/// assert!(v.passed && v.d_low <= 0.0 && v.d_high <= 0.0);
/// ```
pub fn gum_validation<T: Float>(
    y: T,
    u_expanded: T,
    low: T,
    high: T,
    u_mc: T,
    significant_digits: u32,
) -> Result<GumValidation<T>, Error> {
    let expanded_ok = u_expanded.is_finite() && u_expanded >= T::ZERO;
    for (ok, name) in [
        (y.is_finite(), "y"),
        (expanded_ok, "u_expanded"),
        (low.is_finite(), "low"),
        (high.is_finite() && high >= low, "high"),
        (u_mc.is_finite() && u_mc > T::ZERO, "u_mc"),
        ((1..=6).contains(&significant_digits), "significant_digits"),
    ] {
        if !ok {
            return Err(invalid(name, "outside the argument domain"));
        }
    }
    let delta = numerical_tolerance(u_mc, significant_digits)?;
    let d_low = value((y - u_expanded - low).abs())?;
    let d_high = value((y + u_expanded - high).abs())?;
    Ok(GumValidation {
        d_low,
        d_high,
        delta,
        passed: d_low <= delta && d_high <= delta,
    })
}

/// Reads the exponent of a number written in the `LowerExp` form (`d.ddde-x`).
#[derive(Default)]
struct Exponent {
    sign: i32,
    value: i32,
}
impl core::fmt::Write for Exponent {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for byte in text.bytes() {
            match byte {
                b'e' => self.sign = 1,
                b'-' => self.sign = -self.sign,
                b'0'..=b'9' => self.value = self.value * 10 + self.sign * i32::from(byte - b'0'),
                _ => {}
            }
        }
        Ok(())
    }
}
/// Round the exact float with the allocation-free core formatter and read its exponent.
fn numerical_tolerance<T: Float>(u: T, digits: u32) -> Result<T, Error> {
    let precision =
        usize::try_from(digits - 1).map_err(|_| invalid("significant_digits", "too big"))?;
    let mut exponent = Exponent::default();
    core::fmt::Write::write_fmt(&mut exponent, format_args!("{:.*e}", precision, u.to_f64()))
        .map_err(|_| Error::NoValue {
            reason: "format failed",
        })?;
    let shift = i32::try_from(digits - 1).map_err(|_| invalid("significant_digits", "too big"))?;
    let delta = 0.5 * Float::powi(10.0_f64, exponent.value - shift);
    Ok(T::from_f64(delta))
}

/// Total order of finite values (`NaN` is rejected before the sort).
fn total_order<T: Float>(left: &T, right: &T) -> core::cmp::Ordering {
    left.partial_cmp(right)
        .unwrap_or(core::cmp::Ordering::Equal)
}

/// `floor(v)` as `u32`. Every `u32` is an exact `f64`, so no `as` cast is required.
fn u32_floor(v: f64) -> Option<u32> {
    if !v.is_finite() || v < 0.0 {
        return None;
    }
    let limit = f64::from(u32::MAX);
    if v >= limit {
        return (v < limit + 1.0).then_some(u32::MAX);
    }
    let mut lo = 0u32;
    let mut hi = u32::MAX;
    while lo < hi {
        let mid = hi - (hi - lo) / 2;
        if f64::from(mid) <= v {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    Some(lo)
}

/// `(q, r)` of the module doc, or too few values for `p`.
fn coverage_counts(m: u32, p: f64) -> Result<(u32, u32), Error> {
    let q_f = Float::floor(p * f64::from(m) + 0.5);
    let q = u32_floor(q_f).ok_or(invalid("values", "too few values for p"))?;
    if q < 1 || q > m {
        return Err(invalid("values", "too few values for p"));
    }
    let gap = m - q;
    let r = if gap % 2 == 0 {
        gap / 2
    } else {
        gap.checked_add(1)
            .ok_or(invalid("values", "too few values for p"))?
            / 2
    };
    let end = r
        .checked_add(q)
        .ok_or(invalid("values", "too few values for p"))?;
    if r < 1 || end > m {
        return Err(invalid("values", "too few values for p"));
    }
    Ok((q, r))
}

/// The 1-based order statistic `y_(index)`.
fn at<T: Copy>(values: &[T], index: u32) -> Result<T, Error> {
    let zero_based = index
        .checked_sub(1)
        .ok_or(invalid("values", "too few values for p"))?;
    let offset =
        usize::try_from(zero_based).map_err(|_| invalid("values", "too few values for p"))?;
    values
        .get(offset)
        .copied()
        .ok_or(invalid("values", "too few values for p"))
}

/// Width `y_(s + q) - y_(s)` in `T`.
fn width_at<T: Float>(values: &[T], s: u32, q: u32) -> Result<T, Error> {
    let high = s
        .checked_add(q)
        .ok_or(invalid("values", "too few values for p"))?;
    Ok(at(values, high)? - at(values, s)?)
}

/// Shortest interval. The smallest width wins; the smallest index breaks a tie.
fn shortest_ends<T: Float>(values: &[T], q: u32, m: u32) -> Result<(T, T), Error> {
    let last = m
        .checked_sub(q)
        .ok_or(invalid("values", "too few values for p"))?;
    if last < 1 {
        return Err(invalid("values", "too few values for p"));
    }
    let mut best = 1u32;
    let mut best_width = width_at(values, best, q)?;
    for s in 2..=last {
        let width = width_at(values, s, q)?;
        if width < best_width {
            best_width = width;
            best = s;
        }
    }
    let high = best
        .checked_add(q)
        .ok_or(invalid("values", "too few values for p"))?;
    Ok((at(values, best)?, at(values, high)?))
}

/// Kahan-Babuska / Neumaier compensated sum. No allocation.
fn compensated_sum<T: Float>(values: impl Iterator<Item = T>) -> T {
    let mut sum = T::ZERO;
    let mut compensation = T::ZERO;
    for value in values {
        let next = sum + value;
        let lost = if sum.abs() >= value.abs() {
            (sum - next) + value
        } else {
            (value - next) + sum
        };
        compensation = compensation + lost;
        sum = next;
    }
    sum + compensation
}

/// Estimates and unbiased covariance of row-major Monte Carlo output trials.
/// # Usage
/// `m` outputs; buffers have lengths `m` and `m * m`.
/// # Validation order
/// Checks finite `values`, `m` (positive and dividing the value count), trial count,
/// `estimate` length, then `covariance` length. Outputs use the quantity units and
/// their products; arithmetic errors can leave earlier output entries written.
///
/// # Errors
/// Checks run in this order; the first failure is returned and names its argument:
/// `values` holds a nonfinite entry (`InvalidInput`, name `values`); `m` is zero or does not
/// divide `values.len()` (name `m`); fewer than two trials or more than `u32::MAX` trials
/// (name `values`); `m * m` overflows (name `m`); `estimate.len() != m` (name `estimate`);
/// `covariance.len() != m * m` (name `covariance`). A nonfinite mean or covariance entry
/// gives `NoValue`. On an error the output buffers can hold partial results.
/// # Examples
/// ```
/// let (mut e, mut c) = ([0.0_f64], [0.0]);
/// ricemath_gum::summary::mc_multivariate_summary(&[0.0, 2.0], 1, &mut e, &mut c)?;
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
/// # Citation
/// Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the
/// spec are in `spec/mc_multivariate.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # See also
/// [`mc_summary`], [`mc_coverage_region_factor`].
pub fn mc_multivariate_summary<T: Float>(
    values: &[T],
    m: usize,
    estimate: &mut [T],
    covariance: &mut [T],
) -> Result<(), Error> {
    let (n, mm) = multivariate_shape(values, m)?;
    crate::error::check_len("estimate", estimate, m)?;
    crate::error::check_len("covariance", covariance, mm)?;
    for (i, e) in estimate.iter_mut().enumerate() {
        *e = value(compensated_sum(values.iter().skip(i).step_by(m).copied()) / T::from_u32(n))?;
    }
    for (ij, c) in covariance.iter_mut().enumerate() {
        let (i, j) = (ij / m, ij % m);
        *c = value(
            compensated_sum(values.chunks_exact(m).map(|row| {
                (entry(row, i) - entry(estimate, i)) * (entry(row, j) - entry(estimate, j))
            })) / T::from_u32(n - 1),
        )?;
    }
    Ok(())
}
/// Empirical hyperellipsoidal coverage factor, dimensionless.
/// # Usage
/// Row-major trials, estimate, covariance, `0 < p < 1`, and `m*m + M` scratch entries.
/// Returns distance at rank `floor(p M + 1/2)`; zero rank is invalid `values`.
/// # Validation order
/// Checks finite `values`, dimension/trial counts, `estimate` length and finiteness,
/// `covariance` length and finiteness, `p` in `(0, 1)`, then `work` capacity.
/// The factor is dimensionless; estimates have output units and covariance has their
/// products. Factorization or distance errors may leave work changed.
///
/// # Errors
/// Checks run in this order; the first failure is returned and names its argument:
/// `values` holds a nonfinite entry (`InvalidInput`, name `values`); `m` is zero or does not
/// divide `values.len()` (name `m`); fewer than two trials or more than `u32::MAX` trials
/// (name `values`); `m * m` overflows (name `m`); `estimate.len() != m` (name `estimate`);
/// `estimate` holds a nonfinite entry (name `estimate`); `covariance.len() != m * m`
/// (name `covariance`); `covariance` holds a nonfinite entry (name `covariance`); `p` is not
/// finite or not in `(0, 1)` (name `p`); the `work` length overflows or is not
/// `m * m + values.len() / m` (name `work`); the rank `floor(p M + 1/2)` is zero (name
/// `values`). The function does not check that `covariance` is symmetric: it reads only the
/// lower triangle and the diagonal. A nonpositive Cholesky pivot or a nonfinite intermediate
/// or result gives `NoValue`. On an error `work` can hold partial results.
/// # Examples
/// ```
/// let k = ricemath_gum::summary::mc_coverage_region_factor(
///     &[0.0_f64, 2.0], 1, &[1.0], &[2.0], 0.5, &mut [0.0; 3])?;
/// assert!(k > 0.0);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
/// # Citation
/// Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the
/// spec are in `spec/mc_multivariate.yaml`.
/// # Precision
/// Computes in `T`; only the integer coverage rank `floor(p M + 1/2)` is computed in f64 from `p`.
/// # See also
/// [`mc_multivariate_summary`], [`mc_summary`].
pub fn mc_coverage_region_factor<T: Float>(
    values: &[T],
    m: usize,
    estimate: &[T],
    covariance: &[T],
    p: T,
    work: &mut [T],
) -> Result<T, Error> {
    let (n, mm) = multivariate_shape(values, m)?;
    crate::error::check_len("estimate", estimate, m)?;
    check_all_finite("estimate", estimate)?;
    crate::error::check_len("covariance", covariance, mm)?;
    check_all_finite("covariance", covariance)?;
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and in (0, 1)"));
    }
    let size = mm
        .checked_add(values.len() / m)
        .ok_or(invalid("work", "length overflow"))?;
    crate::error::check_len("work", work, size)?;
    let q = u32_floor(p.to_f64() * f64::from(n) + 0.5)
        .filter(|q| *q >= 1 && *q <= n)
        .ok_or(invalid("values", "too few values for p"))?;
    let (lower, distances) = work.split_at_mut(mm);
    for i in 0..m {
        for j in 0..=i {
            let sum =
                compensated_sum((0..j).map(|k| entry(lower, i * m + k) * entry(lower, j * m + k)));
            let pivot = value(entry(covariance, i * m + j) - sum)?;
            if i == j && pivot <= T::ZERO {
                return Err(Error::NoValue {
                    reason: "covariance is not positive definite",
                });
            }
            let v = if i == j {
                pivot.sqrt()
            } else {
                pivot / entry(lower, j * m + j)
            };
            put(lower, i * m + j, value(v)?)?;
        }
    }
    for (row, distance) in values.chunks_exact(m).zip(distances.iter_mut()) {
        let mut square = T::ZERO;
        for i in 0..m {
            // The first row's upper triangle stores solved components, leaving L intact.
            let sum =
                compensated_sum((0..i).map(|j| entry(lower, i * m + j) * entry(lower, j + 1)));
            let z = value((entry(row, i) - entry(estimate, i) - sum) / entry(lower, i * m + i))?;
            if i + 1 < m {
                put(lower, i + 1, z)?;
            }
            square = square + z * z;
        }
        *distance = value(square)?;
    }
    distances.sort_unstable_by(total_order);
    value(at(distances, q)?.sqrt())
}
fn multivariate_shape<T: Float>(values: &[T], m: usize) -> Result<(u32, usize), Error> {
    check_all_finite("values", values)?;
    if m == 0 || values.len() % m != 0 {
        return Err(invalid("m", "must be positive and divide values.len()"));
    }
    let n = checked_count("values", values.len() / m, "too many trials")?;
    if n < 2 {
        return Err(invalid("values", "at least two trials required"));
    }
    let mm = m
        .checked_mul(m)
        .ok_or(invalid("m", "matrix length overflow"))?;
    Ok((n, mm))
}
fn entry<T: Float>(slice: &[T], i: usize) -> T {
    slice.get(i).copied().unwrap_or(T::NAN)
}
fn put<T>(slice: &mut [T], i: usize, v: T) -> Result<(), Error> {
    *slice
        .get_mut(i)
        .ok_or(invalid("work", "has the wrong length"))? = v;
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/summary.rs"]
mod forms;
pub use forms::*;

#[cfg(test)]
mod mutant_tests {
    use super::{coverage_counts, u32_floor};

    #[test]
    fn floor_domain_and_integer_edges() {
        for v in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -1.0, -0.5] {
            assert_eq!(u32_floor(v), None, "{v}");
        }
        for (v, expected) in [
            (0.0, 0),
            (-0.0, 0),
            (0.5, 0),
            (1.0, 1),
            (1.5, 1),
            (2_147_483_648.0, 2_147_483_648),
            (4_294_967_294.5, u32::MAX - 1),
            (4_294_967_295.0, u32::MAX),
            (4_294_967_295.5, u32::MAX),
        ] {
            assert_eq!(u32_floor(v), Some(expected), "{v}");
        }
        assert_eq!(u32_floor(4_294_967_296.0), None);
    }

    #[test]
    fn coverage_rank_and_parity_boundaries() {
        assert_eq!(coverage_counts(3, 1.0 / 3.0).unwrap(), (1, 1));
        assert_eq!(coverage_counts(4, 0.5).unwrap(), (2, 1));
        assert_eq!(coverage_counts(5, 0.4).unwrap(), (2, 2));
        assert_eq!(coverage_counts(4, 0.75).unwrap(), (3, 1));
        assert_eq!(
            coverage_counts(u32::MAX, 1.0 / f64::from(u32::MAX)).unwrap(),
            (1, u32::MAX / 2)
        );
        for (m, p) in [(4, 0.0), (4, 1.0), (4, 2.0), (0, 0.5)] {
            assert!(coverage_counts(m, p).is_err(), "m={m}, p={p}");
        }
    }
}

#[cfg(test)]
mod count_guard_tests {
    use super::*;

    /// Given a count above u32, when validated, then the declared field and reason survive.
    #[test]
    fn oversized_count_without_large_buffers() {
        let Ok(limit) = usize::try_from(u32::MAX) else {
            return;
        };
        assert_eq!(
            checked_count("x", limit, "too many observations").unwrap(),
            u32::MAX
        );
        let Some(above) = limit.checked_add(1) else {
            return;
        };
        for (name, reason) in [
            ("x", "too many observations"),
            ("values", "too many values"),
            ("values", "too many trials"),
        ] {
            assert!(matches!(checked_count(name, above, reason),
                Err(Error::InvalidInput { name: field, reason: detail })
                if field == name && detail == reason));
        }
    }
}
