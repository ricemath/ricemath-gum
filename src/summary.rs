//! The summary of the model values of a Monte Carlo run (JCGM 101): the estimate, the
//! standard uncertainty, the probabilistically symmetric coverage interval and the shortest
//! coverage interval.
//!
//! Status: implemented (row `MC-SUMMARY`, `spec/summary.yaml`). Design point G8 of `PLAN.md`.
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

/// The estimate, the standard uncertainty and the two coverage intervals of Monte Carlo values.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct McSummary<T> {
    /// The arithmetic mean of the model values (the estimate).
    pub mean: T,
    /// The standard uncertainty, the square root of the unbiased sample variance.
    pub standard_uncertainty: T,
    /// The low end of the probabilistically symmetric coverage interval.
    pub symmetric_low: T,
    /// The high end of the probabilistically symmetric coverage interval.
    pub symmetric_high: T,
    /// The low end of the shortest coverage interval.
    pub shortest_low: T,
    /// The high end of the shortest coverage interval.
    pub shortest_high: T,
}

/// The estimate, the standard uncertainty and the coverage intervals of `values`.
///
/// `p` is the coverage probability. The function sorts `values` ascending in place.
/// The interval ends are order statistics of that sorted slice (exact members of it).
/// The mean and the standard uncertainty are compensated sums, as the module doc states.
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name `"values"` when a value is not finite, when `M`
/// does not fit in `u32`, or when there are too few values for `p` (`q` below 1, `r` below
/// 1, or `r + q` above `M`). [`Error::InvalidInput`] with the name `"p"` when `p` is not
/// finite and inside `(0, 1)`. [`Error::NoValue`] when the mean or the standard uncertainty
/// is not a finite value of the type.
///
/// # Example
///
/// ```
/// use ricemath_gum::summary::mc_summary;
/// // Six model values and p = 0.5. The ends are values of the sorted slice.
/// let mut values = [10.0_f64, 0.0, 12.0, 0.0, 11.0, 0.0];
/// let s = mc_summary(&mut values, 0.5).unwrap();
/// assert_eq!((s.symmetric_low, s.symmetric_high), (0.0, 11.0));
/// assert_eq!((s.shortest_low, s.shortest_high), (0.0, 10.0));
/// ```
pub fn mc_summary<T: Float>(values: &mut [T], p: T) -> Result<McSummary<T>, Error> {
    check_all_finite("values", values)?;
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and in (0, 1)"));
    }
    let m = u32::try_from(values.len()).map_err(|_| invalid("values", "too many values"))?;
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
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GumValidation<T> {
    /// `|y - U - low|`, the difference of the low ends.
    pub d_low: T,
    /// `|y + U - high|`, the difference of the high ends.
    pub d_high: T,
    /// The numerical tolerance of the Monte Carlo standard uncertainty.
    pub delta: T,
    /// True when both differences are at most `delta`.
    pub passed: bool,
}

/// Validation of a GUM coverage interval by a Monte Carlo result (JCGM 101), as recalled:
/// the standard was not read.
///
/// `y` and `u_expanded` give the GUM interval `y -+ u_expanded`; `low` and `high` are the
/// Monte Carlo interval for the same coverage probability; `u_mc` is the Monte Carlo
/// standard uncertainty. When `u_mc` rounded to `significant_digits` digits is `c 10^l`,
/// with an integer `c` of that many digits, `delta = 10^l / 2`. The rounding uses the exact
/// value of the float (the `f64` nearest to `9.95` is below it, so it gives `9.9`).
///
/// # Errors
///
/// [`Error::InvalidInput`] with the name of the first input that fails: `"y"` (not finite),
/// `"u_expanded"` (not finite or below 0), `"low"` (not finite), `"high"` (not finite or
/// below `low`), `"u_mc"` (not finite or not above 0), `"significant_digits"` (outside
/// `1..=6`). [`Error::NoValue`] when a difference is not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_gum::summary::gum_validation;
/// // The ends agree exactly, so both differences are 0.
/// let v = gum_validation(10.0_f64, 0.5, 9.5, 10.5, 0.25, 2).unwrap();
/// assert!(v.passed && v.d_low <= 0.0 && v.d_high <= 0.0);
/// // 0.001234 with 2 digits is 12 * 10^-4, so delta = 5 * 10^-5.
/// let v = gum_validation(0.0_f64, 0.0, 0.0, 0.0, 0.001_234, 2).unwrap();
/// assert!((v.delta - 5e-5).abs() <= 4.0 * f64::EPSILON * 5e-5);
/// ```
pub fn gum_validation<T: Float>(
    y: T,
    u_expanded: T,
    low: T,
    high: T,
    u_mc: T,
    significant_digits: u32,
) -> Result<GumValidation<T>, Error> {
    // In the order of the inputs: the first check that fails names the error.
    let checks = [
        (y.is_finite(), "y", "must be finite"),
        (
            u_expanded.is_finite() && u_expanded >= T::ZERO,
            "u_expanded",
            "must be finite and at least 0",
        ),
        (low.is_finite(), "low", "must be finite"),
        (
            high.is_finite() && high >= low,
            "high",
            "must be finite and at least low",
        ),
        (
            u_mc.is_finite() && u_mc > T::ZERO,
            "u_mc",
            "must be finite and above 0",
        ),
        (
            (1..=6).contains(&significant_digits),
            "significant_digits",
            "must be in 1..=6",
        ),
    ];
    if let Some(&(_, name, reason)) = checks.iter().find(|check| !check.0) {
        return Err(invalid(name, reason));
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
    seen: bool,
    negative: bool,
    magnitude: i32,
}

impl core::fmt::Write for Exponent {
    fn write_str(&mut self, text: &str) -> core::fmt::Result {
        for byte in text.bytes() {
            match byte {
                b'e' => self.seen = true,
                b'-' if self.seen => self.negative = true,
                b'0'..=b'9' if self.seen => {
                    self.magnitude = self.magnitude * 10 + i32::from(byte - b'0');
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// `10^l / 2`, where `u` (finite, above 0) written with `digits` digits (1 to 6) is `c 10^l`.
/// The formatter of `core` rounds the exact value of `u`, without allocation.
fn numerical_tolerance<T: Float>(u: T, digits: u32) -> Result<T, Error> {
    let wrong = invalid("significant_digits", "must be in 1..=6");
    let after_point = digits.checked_sub(1).ok_or(wrong)?;
    let precision = usize::try_from(after_point).map_err(|_| wrong)?;
    let shift = i32::try_from(after_point).map_err(|_| wrong)?;
    let mut exponent = Exponent::default();
    core::fmt::Write::write_fmt(&mut exponent, format_args!("{:.*e}", precision, u.to_f64()))
        .map_err(|_| Error::NoValue {
            reason: "the number could not be written",
        })?;
    let leading = if exponent.negative {
        -exponent.magnitude
    } else {
        exponent.magnitude
    };
    Ok(T::from_f64(0.5 * Float::powi(10.0_f64, leading - shift)))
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
