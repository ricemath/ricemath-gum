//! The summary of the model values of a Monte Carlo run (JCGM 101): the estimate, the
//! standard uncertainty, the probabilistically symmetric coverage interval and the shortest
//! coverage interval.
//!
//! Status: planned. Row `MC-SUMMARY` writes this module and its test file `tests/summary.rs`,
//! and sets `status: implemented` in `spec/summary.yaml`. Nothing else is in this file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct McSummary<T> { pub mean: T, pub standard_uncertainty: T, pub symmetric_low: T,
//!     pub symmetric_high: T, pub shortest_low: T, pub shortest_high: T }
//! pub fn mc_summary<T: Float>(values: &mut [T], p: T) -> Result<McSummary<T>, Error>
//! ```
//!
//! Inputs: `values` finite (name `"values"`); `p` finite in `(0, 1)` (`"p"`). The function
//! sorts `values` ascending in place (`sort_unstable_by` with a total order; no allocation).
//! With `M` values (1-based order statistics `y_(1) <= ... <= y_(M)`):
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
//! Integer to float conversions: `T::from_u32` (an `M` above `u32::MAX` is
//! `Error::InvalidInput` `"values"`); no `as` cast.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function `mc_summary`,
//! variant `<set>/<field>` with the fields `mean`, `u`, `sym_low`, `sym_high`, `short_low`,
//! `short_high`. A set `e<M>` or `ties`: the arguments are the `M` values (column `n`), then
//! `p`. A set `g<M>` (golden): the arguments are `M`, `a`, `b`, `p` and the test makes the
//! values: for `k = 0 .. M - 1` in f64: `x = (k + 1) * 0.6180339887498949`,
//! `w = x - floor(x)`, `v = a + b * ((w * w) * w)`, then `T::from_f64(v)`. The interval ends
//! are exact (scale 0); mean and u have `16 eps scale`.
