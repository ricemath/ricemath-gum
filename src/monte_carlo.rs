//! The propagation of distributions by the Monte Carlo method (JCGM 101): a fixed number of
//! trials, and the adaptive procedure that stops when the results are stable to a requested
//! number of significant digits.
//!
//! Status: planned. Row `MONTE-CARLO` writes this module and its test file
//! `tests/monte_carlo.rs`, and sets `status: implemented` in `spec/monte_carlo.yaml`. Nothing
//! else is in this file yet. It calls `crate::sampling` and `crate::summary` (rows `SAMPLING`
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
