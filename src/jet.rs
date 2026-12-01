//! Jets: truncated Taylor polynomials in two directions up to the third order, and the
//! partial derivatives of a measurement model up to the third order in two inputs. They give
//! the second-order terms of the law of propagation of uncertainty (`crate::second_order`).
//!
//! Status: planned. Row `JET-DERIVATIVES` writes this module and its test file
//! `tests/jet.rs`, and sets `status: implemented` in `spec/jet.yaml`. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Jet<T> { pub coefficients: [T; 10] }
//! impl<T: Float> Add, Sub, Mul, Div, Neg for Jet<T> (Output = Jet<T>)
//! impl<T: Float> Scalar<T> for Jet<T>
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Derivatives<T> { pub value: T, pub d_i: T, pub d_j: T, pub d_ii: T, pub d_ij: T,
//!     pub d_jj: T, pub d_iii: T, pub d_iij: T, pub d_ijj: T, pub d_jjj: T }
//! pub fn mixed_derivatives<T: Float, M: Model<T>>(model: &M, x: &[T], i: usize, j: usize, work: &mut [Jet<T>]) -> Result<Derivatives<T>, Error>
//! ```
//!
//! A jet holds the Taylor coefficients of `f(x + s e_i + t e_j)` in the order
//! `1, s, t, s^2, s t, t^2, s^3, s^2 t, s t^2, t^3` (the coefficient of `s^a t^b` is the
//! partial derivative divided by `a! b!`). Addition is by coefficient; the product is the
//! product of the two polynomials truncated after the third order; a function `g` of a jet
//! `A = a0 + D` (`D` the part without the constant) is
//! `g(a0) + g'(a0) D + g''(a0) D^2 / 2 + g'''(a0) D^3 / 6` with the jet products `D^2`, `D^3`;
//! the reciprocal uses `g(a) = 1 / a` and `A / B = A * (1 / B)`. Write `g`, `g'`, `g''`,
//! `g'''` of `sqrt`, `exp`, `ln`, `sin`, `cos`, `powi(n)` and the reciprocal through
//! `crate::Float`. `constant(v)` has only the first coefficient.
//!
//! `mixed_derivatives`: inputs: `x` not empty, finite (`"x"`); `i < n` (`"i"`); `j < n`
//! (`"j"`); `work` of length `n` (`"work"`). Fill `work` with constant jets of `x`, add the
//! direction `s` to input `i` and `t` to input `j` (the same input when `i == j`: then every
//! field is a derivative along that input), evaluate the model once, and turn the
//! coefficients into the partial derivatives (multiply by `a! b!`). A field that is not
//! finite gives `Error::NoValue`.
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `mixed_derivatives`, variant `<model>/i<i>/j<j>/<field>` (fields `value`, `d_i`, `d_j`,
//! `d_ii`, `d_ij`, `d_jj`, `d_iii`, `d_iij`, `d_ijj`, `d_jjj`), the models of
//! `tests/common/models.rs`; the arguments are `x`, column `n` its length.
