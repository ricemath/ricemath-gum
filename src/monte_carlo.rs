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
use crate::error::{check_all_finite, check_len, check_not_empty, invalid, value};
use crate::sampling::{Distribution, RandomSource, sample};
use crate::summary::{McSummary, mc_summary};
use crate::{Error, Float, Model};
/// An adaptive run's summary, trial counts, and achieved numerical tolerance.
///
/// # Units
/// Summary fields and numerical tolerance use the model output unit; trial and batch counts
/// are dimensionless integers.
/// # Domain
/// Successful adaptive runs have finite summary fields and a finite nonnegative tolerance.
/// Counts describe the completed trials and batches. Direct construction is unchecked.
/// # Examples
/// ```
/// let summary = ricemath_gum::McSummary { mean: 0.0_f64, standard_uncertainty: 1.0,
///     symmetric_low: -2.0, symmetric_high: 2.0, shortest_low: -2.0, shortest_high: 2.0 };
/// let result = ricemath_gum::McResult { summary, trials: 20000, batches: 2,
///     numerical_tolerance: 0.5 };
/// assert_eq!(result.batches, 2);
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/monte_carlo.yaml`.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct McResult<T> {
    /// Summary of all completed trials.
    /// Contract: [`McResult`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McResult#citation] for source, locator and read status, and
    /// [McResult#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::monte_carlo::McResult<f64>| record.summary;
    /// ```
    pub summary: McSummary<T>,
    /// Number of completed trials.
    /// Contract: [`McResult`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McResult#citation] for source, locator and read status, and
    /// [McResult#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::monte_carlo::McResult<f64>| record.trials;
    /// ```
    pub trials: usize,
    /// Number of completed batches.
    /// Contract: [`McResult`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McResult#citation] for source, locator and read status, and
    /// [McResult#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::monte_carlo::McResult<f64>| record.batches;
    /// ```
    pub batches: usize,
    /// Tolerance derived from the uncertainty and requested significant digits.
    /// Contract: [`McResult`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [McResult#citation] for source, locator and read status, and
    /// [McResult#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::monte_carlo::McResult<f64>| record.numerical_tolerance;
    /// ```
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
/// Finds the uncertainty of a result by running your model on a number of random inputs that you choose.
///
/// Propagates independent inputs through `model` for `values.len()` trials.
///
/// # Usage
///
/// Use to propagate distributions with a trial count you choose (`values.len()`).
/// Use `monte_carlo_adaptive` to stop on numerical stability instead.
/// `inputs` is non-empty, `x` has its length, `p` is in `(0, 1)`; parameters use input units.
/// You supply the random source. `f32` and `f64` are supported.
/// Too few `values` for `p` is an error; `values` is left sorted.
///
/// # Validation order
/// Checks nonempty `inputs`, `x` length, then finite `p` in `(0, 1)`.
/// Distribution fields are validated when sampled. Model and sampling errors can leave
/// `rng`, `x` and `values` changed; final summary checks and sorts the values.
///
/// # Errors
///
/// [`Error::InvalidInput`]: empty `inputs`; `x` of another length; `p` outside `(0, 1)`; a bad
/// distribution parameter; too few or too many `values` for the summary.
/// [`Error::NoConvergence`]: the gamma sampler of a t input exceeds its limit.
/// [`Error::NoValue`]: a sample, model value or summary value is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::{monte_carlo_fixed, Distribution, Model, RandomSource, Scalar};
/// struct Counter(u64);
/// impl RandomSource for Counter {
///     fn next_u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); self.0 }
/// }
/// struct First;
/// impl Model<f64> for First { fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S { x[0] } }
/// let s = monte_carlo_fixed(&First, &[Distribution::Rectangular { lower: 0.0, upper: 1.0 }],
///     &mut Counter(0), 0.95, &mut [0.0], &mut [0.0; 1000])?;
/// // A broad statistical bound on the uniform mean (over ten standard errors).
/// assert!((s.mean - 0.5).abs() < 0.1);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/monte_carlo.yaml`.
/// # Precision
/// Computes in `T`; the summary rank `floor(p M + 1/2)` is computed in f64 from `p`.
/// # How it fits
///
/// Use [`monte_carlo_adaptive`] when you do not know how many trials you need. It calls [`sample`] and [`mc_summary`]. Compare the result with [`uncertainty_budget`](crate::uncertainty_budget). See the [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method).
///
/// # See also
///
/// - [`monte_carlo_adaptive`]: chooses the number of trials.
/// - [`mc_summary`]: summarizes values you already have.
/// - [`uncertainty_budget`](crate::uncertainty_budget): first-order GUM method.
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
/// The element `i * n + j` of a row-major slice (0 outside it).
fn at<T: Float>(s: &[T], n: usize, i: usize, j: usize) -> T {
    s.get(i * n + j).copied().unwrap_or(T::ZERO)
}
/// Sets the element `i * n + j` of a row-major slice.
fn put<T: Float>(s: &mut [T], n: usize, i: usize, j: usize, x: T) {
    if let Some(e) = s.get_mut(i * n + j) {
        *e = x;
    }
}
/// Lower Cholesky factor of `v` (row-major, `n` by `n`) into `l`; a pivot within
/// `n eps max v_ii` of zero gives a zero column.
fn cholesky<T: Float>(v: &[T], n: usize, l: &mut [T]) -> Result<(), Error> {
    let top = (0..n).fold(T::ZERO, |m, i| m.max(at(v, n, i, i)));
    let count = u32::try_from(n).map_err(|_| invalid("mean", "too long"))?;
    let tol = T::from_u32(count) * T::EPSILON * top;
    for j in 0..n {
        let mut pivot = at(v, n, j, j);
        for k in 0..j {
            pivot = pivot - at(l, n, j, k) * at(l, n, j, k);
        }
        if pivot < -tol {
            return Err(Error::NoValue {
                reason: "the covariance matrix is not positive semidefinite",
            });
        }
        let zero = pivot <= tol;
        let root = if zero { T::ZERO } else { pivot.sqrt() };
        put(l, n, j, j, root);
        for i in j + 1..n {
            let mut s = at(v, n, i, j);
            for k in 0..j {
                s = s - at(l, n, i, k) * at(l, n, j, k);
            }
            put(l, n, i, j, if zero { T::ZERO } else { s / root });
        }
        for i in 0..j {
            put(l, n, i, j, T::ZERO);
        }
    }
    Ok(())
}
/// Propagates normal inputs with covariance matrix `v` (multivariate normal by a Cholesky
/// factor) through `model` for `values.len()` trials.
///
/// `mean` has `n` values, `v` is `n * n` values row by row (symmetric bit for bit, diagonal at
/// least 0), `work` has at least `n * n + 2 * n` values.
/// # Usage
/// Use to propagate correlated normal inputs with a trial count you choose (`values.len()`).
/// You supply the random source; `values` is left sorted.
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/mc_correlated.yaml`.
/// # Precision
/// Computes in `T`; the summary rank `floor(p M + 1/2)` is computed in f64 from `p`.
/// # See also
/// - [`monte_carlo_fixed`]: independent inputs, each with its own distribution.
/// - [`monte_carlo_adaptive`]: chooses the number of trials for independent inputs.
/// - [`output_covariance`](crate::combine::output_covariance): first-order propagation of a
///   covariance matrix.
/// # Validation order
/// Checks `mean` (nonempty, finite), `v` (shape, finite, bitwise symmetric,
/// nonnegative diagonal), `p` in `(0, 1)`, then `work` capacity. Cholesky and sampling
/// follow; work, random state and generated values may change before a later error.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for an empty or nonfinite `mean`, a `v` of the wrong length,
/// nonfinite, not symmetric or with a negative diagonal, an invalid `p`, a short `work`, or too
/// few values for the summary. A matrix that is not positive semidefinite (a pivot below
/// `-n eps max v_ii`) and nonfinite model results give [`Error::NoValue`].
/// # Examples
/// ```
/// use ricemath_gum::{Model, Scalar, sampling::RandomSource, monte_carlo::monte_carlo_fixed_correlated};
/// struct Counter(u64);
/// impl RandomSource for Counter {
///     fn next_u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15); self.0 }
/// }
/// struct Sum;
/// impl Model<f64> for Sum { fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S { x[0] + x[1] } }
/// let s = monte_carlo_fixed_correlated(&Sum, &[1.0, 2.0], &[1.0, 0.5, 0.5, 1.0],
///     &mut Counter(0), 0.95, &mut [0.0; 8], &mut [0.0; 2000])?;
/// // A broad statistical bound on the mean 3 (u is about 1.7).
/// assert!((s.mean - 3.0).abs() < 0.5);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
pub fn monte_carlo_fixed_correlated<T: Float, M: Model<T>, R: RandomSource>(
    model: &M,
    mean: &[T],
    v: &[T],
    rng: &mut R,
    p: T,
    work: &mut [T],
    values: &mut [T],
) -> Result<McSummary<T>, Error> {
    check_not_empty("mean", mean)?;
    check_all_finite("mean", mean)?;
    let n = mean.len();
    let nn = n.checked_mul(n).ok_or_else(|| invalid("v", "too long"))?;
    check_len("v", v, nn)?;
    check_all_finite("v", v)?;
    for i in 0..n {
        for j in 0..i {
            if at(v, n, i, j).to_f64().to_bits() != at(v, n, j, i).to_f64().to_bits() {
                return Err(invalid("v", "must be symmetric"));
            }
        }
    }
    if (0..n).any(|i| at(v, n, i, i) < T::ZERO) {
        return Err(invalid("v", "the diagonal must be at least 0"));
    }
    if !p.is_finite() || p <= T::ZERO || p >= T::ONE {
        return Err(invalid("p", "must be finite and in (0, 1)"));
    }
    if work.len() < nn + 2 * n {
        return Err(invalid("work", "must hold n * n + 2 n values"));
    }
    let (l, rest) = work.split_at_mut(nn);
    cholesky(v, n, l)?;
    let (z, x) = rest.split_at_mut(n);
    let x = x.get_mut(..n).ok_or_else(|| invalid("work", "too short"))?;
    let unit = Distribution::Normal {
        mean: T::ZERO,
        standard_deviation: T::ONE,
    };
    for y in values.iter_mut() {
        for slot in z.iter_mut() {
            *slot = sample(&unit, rng)?;
        }
        for (i, slot) in x.iter_mut().enumerate() {
            let mut s = mean.get(i).copied().unwrap_or(T::ZERO);
            for (k, zk) in z.iter().enumerate().take(i + 1) {
                s = s + at(l, n, i, k) * *zk;
            }
            *slot = s;
        }
        *y = value(model.eval(x))?;
    }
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
    while Float::powi(ten, e) > u.to_f64() {
        e -= 1;
    }
    while Float::powi(ten, e + 1) <= u.to_f64() {
        e += 1;
    }
    let digits = i32::try_from(digits).map_err(|_| invalid("significant_digits", "too large"))?;
    Ok(T::from_f64(0.5 * Float::powi(ten, e - digits + 1)))
}
/// Finds the uncertainty of a result by running your model on batches of random inputs until the answer is stable.
///
/// Propagates independent inputs until the four batch statistics meet the stop rule.
///
/// # Usage
///
/// Use when results must be stable to `significant_digits` (1 to 15) of the uncertainty.
/// Use `monte_carlo_fixed` for a set trial count. Inputs and `p` follow the same rules.
/// At least two batches of at least 10 000 trials run: size `values` for many batches.
/// Asking for many digits can fill the buffer. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks nonempty `inputs`, `x` length, finite `p` in `(0, 1)`, then
/// `significant_digits` in `1..=15`. Capacity and sampling checks follow. Errors may
/// leave `rng`, `x` and completed `values` changed; unused value capacity is retained.
///
/// # Errors
///
/// [`Error::InvalidInput`]: as [`monte_carlo_fixed`], or `significant_digits` outside `1..=15`.
/// [`Error::NoConvergence`]: `values` cannot hold another batch, or the gamma sampler fails.
/// [`Error::NoValue`]: a sample, model value or statistic is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::{monte_carlo_adaptive, Distribution, Model, RandomSource, Scalar};
/// struct Counter(u64);
/// impl RandomSource for Counter {
///     fn next_u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(1); self.0 }
/// }
/// struct Constant;
/// impl Model<f64> for Constant { fn eval<S: Scalar<f64>>(&self, _: &[S]) -> S { S::constant(2.0) } }
/// let mut values = [0.0; 20_000];
/// let r = monte_carlo_adaptive(&Constant,
///     &[Distribution::Normal { mean: 0.0, standard_deviation: 1.0 }],
///     &mut Counter(0), 0.95, 2, &mut [0.0], &mut values)?;
/// // The constant model has zero statistical error and zero numerical tolerance.
/// assert!((r.summary.mean - 2.0).abs() <= r.numerical_tolerance);
/// assert_eq!(r.batches, 2);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/monte_carlo.yaml`.
/// # Precision
/// Computes in `T`; the summary rank and the numerical tolerance are computed in f64 and the
/// tolerance is rounded to `T` once.
/// # How it fits
///
/// Use [`monte_carlo_fixed`] for a set number of trials. It calls [`sample`] and [`mc_summary`]. Compare the result with [`uncertainty_budget`](crate::uncertainty_budget). See the [Monte Carlo method](https://en.wikipedia.org/wiki/Monte_Carlo_method).
///
/// # See also
///
/// - [`monte_carlo_fixed`]: fixed number of trials.
/// - [`mc_summary`]: summarizes values you already have.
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
        let stats = [
            s.mean,
            s.standard_uncertainty,
            s.symmetric_low,
            s.symmetric_high,
        ];
        for ((mean, square), q) in means.iter_mut().zip(&mut squares).zip(stats) {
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

#[cfg(test)]
mod mutant_tests {
    use super::{cholesky, sum, tolerance};
    use crate::Float;
    #[test]
    fn exact_cholesky_factor_and_zero_pivot_boundary() {
        // This integer Gram matrix has the exact lower factor shown below.
        let covariance = [4.0, 4.0, 6.0, 4.0, 13.0, 12.0, 6.0, 12.0, 29.0];
        let mut factor = [99.0_f64; 9];
        cholesky(&covariance, 3, &mut factor).unwrap();
        for (actual, expected) in factor
            .into_iter()
            .zip([2.0_f64, 0.0, 0.0, 2.0, 3.0, 0.0, 3.0, 2.0, 4.0])
        {
            assert_eq!(actual.to_bits(), expected.to_bits());
        }
        // A non-square pivot distinguishes taking a root from recomputing v/root.
        cholesky(&[2.0_f64], 1, &mut factor[..1]).unwrap();
        assert_eq!(factor[0].to_bits(), Float::sqrt(2.0_f64).to_bits());
        cholesky(&[0.25_f64], 1, &mut factor[..1]).unwrap();
        assert_eq!(factor[0].to_bits(), 0.5_f64.to_bits());
        let tol = 2.0 * f64::EPSILON;
        cholesky(&[1.0, 1.0, 1.0, 1.0 - tol], 2, &mut factor[..4]).unwrap();
        assert_eq!(factor[3].to_bits(), 0.0_f64.to_bits());
        cholesky(&[4.0, 4.0, 4.0, 4.0 - 4.0 * tol], 2, &mut factor[..4]).unwrap();
        assert_eq!(factor[3].to_bits(), 0.0_f64.to_bits());
    }
    #[test]
    fn compensated_sum_preserves_small_exact_residuals() {
        let large = Float::powi(2.0_f64, 54);
        for terms in [
            [large, 1.0, -large],
            [1.0, large, -large],
            [-large, 1.0, large],
        ] {
            assert_eq!(sum(terms.into_iter()).to_bits(), 1.0_f64.to_bits());
        }
        assert_eq!(
            sum([large, 1.0, 1.0, -large].into_iter()).to_bits(),
            2.0_f64.to_bits()
        );
    }
    #[test]
    fn tolerance_at_exact_decimal_orders() {
        // Translation leaves the sample deviation (one) unchanged.
        assert_eq!(
            tolerance(&[9.0_f64, 10.0, 11.0], 1).unwrap().to_bits(),
            0.5_f64.to_bits()
        );
        // The sample standard deviation of [-a, 0, a] is exactly a.
        for (a, expected) in [
            (0.01_f64, 0.005_f64),
            (0.1, 0.05),
            (1.0, 0.5),
            (10.0, 5.0),
            (100.0, 50.0),
            (0.25, 0.05),
        ] {
            let got = tolerance(&[-a, 0.0, a], 1).unwrap();
            assert!(Float::abs(got - expected) <= 2.0 * f64::EPSILON * expected);
        }
    }
    #[test]
    fn batch_tail_equality_is_unreachable() {
        // Check the nearest representable p and its neighbors at every reachable m.
        // Other p values give products farther from 100 by monotonicity.
        for m in (10_000..u32::MAX).step_by(10_000) {
            let count = f64::from(m);
            let p = (1.0 - 100.0 / count).to_bits();
            for bits in p - 1..=p + 1 {
                assert_ne!(
                    (count * (1.0 - f64::from_bits(bits))).to_bits(),
                    100.0_f64.to_bits()
                );
            }
            let count: f32 = Float::from_u32(m);
            let p = (1.0 - 100.0 / count).to_bits();
            for bits in p - 1..=p + 1 {
                assert_ne!(
                    (count * (1.0 - f32::from_bits(bits))).to_bits(),
                    100.0_f32.to_bits()
                );
            }
        }
    }
}
