//! The propagation of distributions by the Monte Carlo method (JCGM 101): a fixed number of
//! trials, and the adaptive procedure that stops when the results are stable to a requested
//! number of significant digits.
//!
//! Implemented by row `MONTE-CARLO`, with replay tests in `tests/monte_carlo.rs` and
//! specification `spec/monte_carlo.yaml`. It calls `crate::sampling` and `crate::summary` (rows `SAMPLING`
//! and `MC-SUMMARY`).
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct McResult<T> { pub summary: McSummary<T>, pub trials: usize, pub batches: usize,
//!     pub numerical_tolerance: T }
//! pub fn monte_carlo_fixed<T: Float, M: Model<T>, R: RandomSource>(model: &M, inputs: &[Distribution<T>], rng: &mut R, p: T, x: &mut [T], values: &mut [T]) -> Result<McSummary<T>, Error>
//! pub fn monte_carlo_adaptive<T: Float, M: Model<T>, R: RandomSource>(model: &M, inputs: &[Distribution<T>], rng: &mut R, p: T, significant_digits: u32, x: &mut [T], values: &mut [T]) -> Result<McResult<T>, Error>
//! ```
//!
//! No allocation: `x` (length = number of inputs) holds the inputs of one trial and `values`
//! holds the model values. Inputs, in this order: `inputs` not empty (`"inputs"`); `x` of the
//! same length (`"x"`); `p` finite in `(0, 1)` (`"p"`); `significant_digits` from 1 to 15
//! (`"significant_digits"`). The parameters of each distribution are checked by
//! `crate::sampling::sample` (its errors pass through).
//!
//! One trial: for each input `i` in order, `x[i] = sample(&inputs[i], rng)`; then
//! `model.eval(x)`; a value that is not finite gives `Error::NoValue`.
//!
//! `monte_carlo_fixed`: `M = values.len()` trials into `values`, then
//! `crate::summary::mc_summary(values, p)` (its `"values"` error for too few values passes
//! through).
//!
//! `monte_carlo_adaptive` (JCGM 101 adaptive procedure, as this crate states it):
//!
//! ```text
//! m = 10000 c, c the smallest integer >= 1 with (10000 c) (1 - p) >= 100 (count c up)
//! h = 0; Welford running mean and sum of squares for each of: mean, u, low, high
//! loop:
//!   (h + 1) m > values.len(): Error::NoConvergence
//!   m trials into values[h m .. (h + 1) m]; s = mc_summary(that batch, p); h = h + 1
//!   add s.mean, s.standard_uncertainty, s.symmetric_low, s.symmetric_high to the Welford sums
//!   h == 1: next round
//!   sd_q = sqrt(M2_q / ((h - 1) h)) for each of the four
//!   u_all = standard deviation (divisor h m - 1) of values[.. h m] (two passes)
//!   e = the integer with 10^e <= u_all < 10^(e + 1) (found by counting, powi of 10)
//!   delta = HALF 10^(e - significant_digits + 1)   (u_all = 0: delta = 0)
//!   each 2 sd_q <= delta: stop
//! result: summary = mc_summary(values[.. h m], p), trials = h m, batches = h,
//!         numerical_tolerance = delta
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; analytic oracle values
//! (unit `abs`, a statistical bound). `monte_carlo_fixed`: variant
//! `<model>/<d1.d2...>/s<seed>/m<M>/<field>`, `monte_carlo_adaptive`: variant
//! `<model>/<d1.d2...>/s<seed>/d<digits>/<field>`; `<model>` of `tests/common/models.rs`;
//! `d1.d2...` the input distributions (names as in `crate::sampling`: `normal` 2 parameters,
//! `rectangular` 2, `triangular` 3, `arcsine` 2, `student_t` 3); the arguments are the
//! parameters of each input in order, then `p`; column `n` is the number of inputs; fields
//! `mean`, `u`, `sym_low`, `sym_high`, `short_low`, `short_high`. The random source is
//! `tests/common/rng.rs` with that seed; the adaptive test gives `values` a length of 400000.

use crate::error::{check_len, check_not_empty, invalid, value};
use crate::sampling::{Distribution, RandomSource, sample};
use crate::summary::{McSummary, mc_summary};
use crate::{Error, Float, Model};

/// An adaptive run's summary, trial counts, and achieved numerical tolerance.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct McResult<T> {
    /// Summary of all completed trials.
    pub summary: McSummary<T>,
    /// Number of completed trials.
    pub trials: usize,
    /// Number of completed batches.
    pub batches: usize,
    /// Tolerance derived from the uncertainty and requested significant digits.
    pub numerical_tolerance: T,
}

fn check<T: Float>(inputs: &[Distribution<T>], p: T, x: &[T]) -> Result<(), Error> {
    check_not_empty("inputs", inputs)?;
    check_len("x", x, inputs.len())?;
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and in (0, 1)"));
    }
    Ok(())
}

fn trials<T: Float, M: Model<T>, R: RandomSource>(
    model: &M,
    inputs: &[Distribution<T>],
    rng: &mut R,
    x: &mut [T],
    values: &mut [T],
) -> Result<(), Error> {
    for y in values {
        for (slot, distribution) in x.iter_mut().zip(inputs) {
            *slot = sample(distribution, rng)?;
        }
        *y = value(model.eval(x))?;
    }
    Ok(())
}

/// Propagates independent inputs through `model` for `values.len()` trials.
/// The caller supplies all storage; the returned summary sorts `values` in place.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for empty inputs, wrong `x` length, invalid `p`,
/// invalid distribution parameters, or too few values for the summary.
/// Sampling errors pass through; nonfinite model results give [`Error::NoValue`].
///
/// # Example
/// ```
/// use ricemath_gum::{Model, Scalar};
/// use ricemath_gum::sampling::{Distribution, RandomSource};
/// use ricemath_gum::monte_carlo::monte_carlo_fixed;
/// struct Counter(u64);
/// impl RandomSource for Counter {
///     fn next_u64(&mut self) -> u64 {
///         self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); self.0
///     }
/// }
/// struct First;
/// impl Model<f64> for First {
///     fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S { x[0] }
/// }
/// let s = monte_carlo_fixed(&First, &[Distribution::Rectangular { lower: 0.0, upper: 1.0 }],
///     &mut Counter(0), 0.95, &mut [0.0], &mut [0.0; 1000])?;
/// // A broad statistical bound on the uniform mean (over ten standard errors).
/// assert!((s.mean - 0.5).abs() < 0.1);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
pub fn monte_carlo_fixed<T: Float, M: Model<T>, R: RandomSource>(
    model: &M,
    inputs: &[Distribution<T>],
    rng: &mut R,
    p: T,
    x: &mut [T],
    values: &mut [T],
) -> Result<McSummary<T>, Error> {
    check(inputs, p, x)?;
    trials(model, inputs, rng, x, values)?;
    mc_summary(values, p)
}

fn full() -> Error {
    Error::NoConvergence {
        reason: "buffer cannot hold another complete batch",
    }
}

/// Compensated sum for the two-pass uncertainty of all completed trials.
fn sum<T: Float>(values: impl Iterator<Item = T>) -> T {
    let (mut sum, mut correction) = (T::ZERO, T::ZERO);
    for v in values {
        let next = sum + v;
        correction = correction
            + if sum.abs() >= v.abs() {
                (sum - next) + v
            } else {
                (v - next) + sum
            };
        sum = next;
    }
    sum + correction
}

fn tolerance<T: Float>(values: &[T], digits: u32) -> Result<T, Error> {
    let n = u32::try_from(values.len()).map_err(|_| invalid("values", "too many values"))?;
    let mean = value(sum(values.iter().copied()) / T::from_u32(n))?;
    let squares = sum(values.iter().map(|v| {
        let d = *v - mean;
        d * d
    }));
    let u = value((squares / T::from_u32(n - 1)).sqrt())?;
    if u <= T::ZERO {
        return Ok(T::ZERO);
    }
    let ten = 10.0_f64;
    let mut e = 0;
    while ten.powi(e) > u.to_f64() {
        e -= 1;
    }
    while ten.powi(e + 1) <= u.to_f64() {
        e += 1;
    }
    let digits = i32::try_from(digits).map_err(|_| invalid("significant_digits", "too large"))?;
    Ok(T::from_f64(0.5 * ten.powi(e - digits + 1)))
}

/// Propagates independent inputs until the four batch statistics meet the stop rule.
/// Complete batches fill the caller's buffer; only the completed prefix is summarized.
///
/// # Errors
/// Input and sampling errors are as for [`monte_carlo_fixed`]. Significant digits
/// outside `1..=15` give [`Error::InvalidInput`]. Insufficient buffer space for
/// convergence gives [`Error::NoConvergence`]; nonfinite results give [`Error::NoValue`].
///
/// # Example
/// ```
/// use ricemath_gum::{Model, Scalar};
/// use ricemath_gum::sampling::{Distribution, RandomSource};
/// use ricemath_gum::monte_carlo::monte_carlo_adaptive;
/// struct Counter(u64);
/// impl RandomSource for Counter {
///     fn next_u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(1); self.0 }
/// }
/// struct Constant;
/// impl Model<f64> for Constant {
///     fn eval<S: Scalar<f64>>(&self, _: &[S]) -> S { S::constant(2.0) }
/// }
/// let mut values = [0.0; 20_000];
/// let r = monte_carlo_adaptive(&Constant,
///     &[Distribution::Normal { mean: 0.0, standard_deviation: 1.0 }],
///     &mut Counter(0), 0.95, 2, &mut [0.0], &mut values)?;
/// // The constant model has zero statistical error and zero numerical tolerance.
/// assert!((r.summary.mean - 2.0).abs() <= r.numerical_tolerance);
/// assert_eq!(r.batches, 2);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
pub fn monte_carlo_adaptive<T: Float, M: Model<T>, R: RandomSource>(
    model: &M,
    inputs: &[Distribution<T>],
    rng: &mut R,
    p: T,
    significant_digits: u32,
    x: &mut [T],
    values: &mut [T],
) -> Result<McResult<T>, Error> {
    check(inputs, p, x)?;
    if !(1..=15).contains(&significant_digits) {
        return Err(invalid("significant_digits", "must be from 1 to 15"));
    }
    let mut m = 10_000_u32;
    while T::from_u32(m) * (T::ONE - p) < T::from_u32(100) {
        m = m.checked_add(10_000).ok_or_else(full)?;
        if u64::from(m) > u64::try_from(values.len()).map_err(|_| full())? {
            return Err(full());
        }
    }
    let m = usize::try_from(m).map_err(|_| full())?;
    let (mut means, mut squares) = ([T::ZERO; 4], [T::ZERO; 4]);
    let (mut h, mut end) = (0_u32, 0_usize);
    loop {
        let next = end.checked_add(m).ok_or_else(full)?;
        let batch = values.get_mut(end..next).ok_or_else(full)?;
        trials(model, inputs, rng, x, batch)?;
        let s = mc_summary(batch, p)?;
        h += 1;
        let count = T::from_u32(h);
        for ((mean, square), q) in means.iter_mut().zip(&mut squares).zip([
            s.mean,
            s.standard_uncertainty,
            s.symmetric_low,
            s.symmetric_high,
        ]) {
            let d = q - *mean;
            *mean = *mean + d / count;
            *square = *square + d * (q - *mean);
        }
        end = next;
        if h < 2 {
            continue;
        }
        let all = values.get_mut(..end).ok_or_else(full)?;
        let delta = tolerance(all, significant_digits)?;
        let divisor = T::from_u32(h - 1) * count;
        if squares
            .iter()
            .all(|s| T::TWO * (*s / divisor).sqrt() <= delta)
        {
            return Ok(McResult {
                summary: mc_summary(all, p)?,
                trials: end,
                batches: usize::try_from(h).map_err(|_| full())?,
                numerical_tolerance: delta,
            });
        }
    }
}
