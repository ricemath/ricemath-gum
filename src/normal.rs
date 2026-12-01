//! The standard normal distribution: the distribution function and the quantile.
//!
//! Status: planned. Row `NORMAL-DISTRIBUTION` writes this module and its test file
//! `tests/normal.rs`, and sets `status: implemented` in `spec/normal.yaml`. Nothing else is in
//! this file yet.
//!
//! Functions to write (keep each signature exactly; the spec file holds the formula, the
//! input rules, the citations and the routes):
//!
//! ```text
//! pub fn normal_cdf<T: Float>(z: T) -> Result<T, Error>
//! pub fn normal_quantile<T: Float>(p: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`; one argument, variant `-`
//! or a case name.
//!
//! `normal_cdf(z)`: `Phi(z) = erfc(-z / sqrt(2)) / 2`. `z` must not be NaN (name `"z"`);
//! `-inf` gives 0 and `+inf` gives 1. Method: `HALF * erfc(-z * FRAC_1_SQRT_2)` with
//! `FRAC_1_SQRT_2` the value of the type nearest to `1 / sqrt(2)` (one rounding of the
//! argument; the scale of each fixture row holds the rounding of the argument). Do not use
//! `1 - Phi(-z)` or `(1 + erf(z / sqrt(2))) / 2` for `z < 0`: they cancel in the lower tail.
//!
//! `normal_quantile(p)`: the `x` with `Phi(x) = p`. `p` must be finite and in `(0, 1)` (name
//! `"p"`). Method: work in the smaller tail. `q = p` when `p <= 1/2`, else `q = 1 - p` (exact
//! for `p >= 1/2`); find `x <= 0` with `Phi(x) = q`, and return `x` (`p <= 1/2`) or `-x`.
//! `p = 1/2` gives 0. Start from `x0 = -sqrt(-2 ln q)` (or a better start of your own) and
//! make Newton steps on `g(x) = ln(Phi(x)) - ln(q)` with `g'(x) = phi(x) / Phi(x)` (`phi` the
//! density `exp(-x^2 / 2) / sqrt(2 pi)`), with a bracket `[lo, 0]` that each step keeps (a
//! step outside the bracket is a bisection step). Stop when a step is at most
//! `4 EPSILON |x|`, at most 100 steps (`Error::NoConvergence` after that). Use
//! `crate::Float::erfc` for `Phi` (no other crate). The tolerance of each row is
//! `256 eps scale` with `scale = |x| + p / phi(x)` (the condition of the root).
