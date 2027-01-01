//! The law of propagation of uncertainty with the second-order terms, for uncorrelated inputs
//! with symmetric (normal) distributions.
//!
//! The specification is in `spec/second_order.yaml` and the tests are in `tests/second_order.rs`.
//! The derivatives come from `crate::jet::mixed_derivatives`.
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

use crate::error::{
    Error, check_all_finite, check_all_non_negative, check_len, check_not_empty, value,
};
use crate::jet::{Jet, mixed_derivatives};
use crate::{Float, Model};

/// Tells you how uncertain a result is when the model bends a lot, so that the first-order formula can be too small.
///
/// Combined standard uncertainty with the second-order terms for uncorrelated normal inputs:
/// `u_c^2 = sum_i c_i^2 u_i^2 + sum_i sum_j (f_ij^2 / 2 + c_i f_ijj) u_i^2 u_j^2`.
///
/// `c_i = df/dx_i`, `f_ij = d²f / dx_i dx_j` and `f_ijj = d³f / dx_i dx_j²`. Both sums run
/// over every index, including `i = j`. `x` holds the input estimates (length `n`), `u` their
/// standard uncertainties and `work` one jet per input.
///
/// Checks run in argument order before any model call. Each pair `(i, j)` is one
/// `mixed_derivatives` call. The first-order sum uses `d_i` from the pair `i = j`. The
/// second-order sum uses `d_i`, `d_ij` and `d_ijj` from that pair. Both sums run in the order
/// of `i`, then `j`.
///
/// # Usage
///
/// Use for a clearly nonlinear model with independent normal inputs.
/// For a linear model use `combined_standard_uncertainty`.
/// `x` and `u >= 0` share each input's unit; `x`, `u`, `work` have equal length `n >= 1`.
/// Correlated inputs are not handled; cost is `n^2` model calls. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks `x` (nonempty, finite), then `u` (length, finite, nonnegative), then
/// `work` length. Derivative evaluation may change work before a later result error.
///
/// # Errors
///
/// [`Error::InvalidInput`] when `x` is empty or holds a non-finite value (name `"x"`), when
/// `u` has a length other than `n` or a value that is not finite and at least 0 (name `"u"`),
/// or when `work` has a length other than `n` (name `"work"`). [`Error::NoValue`] when a
/// derivative is not finite, when the variance total is negative, or when the square root is
/// not a finite value of the type.
///
/// # Examples
///
/// ```
/// use ricemath_gum::{second_order_standard_uncertainty, Float, Jet, Model, Scalar};
/// struct Product;
/// impl<T: Float> Model<T> for Product {
///     fn eval<S: Scalar<T>>(&self, x: &[S]) -> S { x[0] * x[1] }
/// }
/// let mut work = [Jet { coefficients: [0.0_f64; 10] }; 2];
/// // y = x0 x1 at (0, 0) with u = (0.5, 2): the second-order law gives u_c = 1.
/// let uc = second_order_standard_uncertainty(&Product, &[0.0, 0.0], &[0.5, 2.0], &mut work)?;
/// assert!((uc - 1.0).abs() <= 4.0 * f64::EPSILON);
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/second_order.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// Use it in place of [`combined_standard_uncertainty`](crate::combined_standard_uncertainty) for a model that bends a lot. It calls [`mixed_derivatives`]. [`monte_carlo_adaptive`](crate::monte_carlo_adaptive) is another way to check such a model.
///
/// # See also
///
/// - [`combined_standard_uncertainty`](crate::combined_standard_uncertainty): first order, from coefficients.
/// - [`mixed_derivatives`]: the derivatives used here.
/// - [`monte_carlo_adaptive`](crate::monte_carlo_adaptive): propagates full distributions.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/second_order.md#second_order_standard_uncertainty`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.1.2, note following eq. (10), p. 19`: formula; read directly.
/// <!-- bib:end -->
pub fn second_order_standard_uncertainty<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    u: &[T],
    work: &mut [Jet<T>],
) -> Result<T, Error> {
    check_not_empty("x", x)?;
    check_all_finite("x", x)?;
    check_len("u", u, x.len())?;
    check_all_non_negative("u", u)?;
    check_len("work", work, x.len())?;
    let mut first = T::ZERO;
    let mut second = T::ZERO;
    for (i, ui) in u.iter().enumerate() {
        let ui2 = *ui * *ui;
        let mut c_i = T::ZERO;
        for (j, uj) in u.iter().enumerate() {
            let d = mixed_derivatives(model, x, i, j, work)?;
            if i == j {
                c_i = d.d_i;
            }
            let slope = d.d_ij;
            let uj2 = *uj * *uj;
            second = second + (slope * slope / T::TWO + d.d_i * d.d_ijj) * ui2 * uj2;
        }
        first = first + c_i * c_i * ui2;
    }
    let total = first + second;
    if total < T::ZERO {
        return Err(Error::NoValue {
            reason: "the second-order variance is negative",
        });
    }
    value(Float::sqrt(total))
}
