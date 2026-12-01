//! The law of propagation of uncertainty with the second-order terms, for uncorrelated inputs
//! with symmetric (normal) distributions.
//!
//! Status: planned. Row `SECOND-ORDER` writes this module and its test file
//! `tests/second_order.rs`, and sets `status: implemented` in `spec/second_order.yaml`.
//! Nothing else is in this file yet. It calls `crate::jet` (row `JET-DERIVATIVES`).
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn second_order_standard_uncertainty<T: Float, M: Model<T>>(model: &M, x: &[T], u: &[T], work: &mut [Jet<T>]) -> Result<T, Error>
//! ```
//!
//! Formula: `u_c^2 = sum_i c_i^2 u_i^2 + sum_i sum_j (f_ij^2 / 2 + c_i f_ijj) u_i^2 u_j^2`
//! with `c_i = df/dx_i`, `f_ij = d^2 f / dx_i dx_j`, `f_ijj = d^3 f / dx_i dx_j^2`; both sums
//! run over every `i` and every `j` (also `i = j`). Inputs, in this order: `x` not empty,
//! finite (`"x"`); `u` of length `n`, finite and at least 0 (`"u"`); `work` of length `n`
//! (`"work"`). Method: for each pair `(i, j)` call `crate::jet::mixed_derivatives` once (it
//! gives `d_i`, `d_ij`, `d_ijj`); sum the first-order part and the second-order part each in
//! the order of `i`, then `j`; a negative total gives `Error::NoValue` (the second-order terms
//! of a model can be negative); the result is the square root through `crate::error::value`.
//! `n^2` model evaluations.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `second_order_standard_uncertainty`, variant `<model>` (the models of
//! `tests/common/models.rs`); the arguments are `x` (column `n` values), then `u`. Route X:
//! the exact standard deviation of the models `product2`, `square`, `linear` and `first` with
//! normal inputs, where the second-order law is exact.
