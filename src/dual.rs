//! Dual numbers (value and first derivative) and the sensitivity coefficients of a
//! measurement model: exact first derivatives of the model, with no step size.
//!
//! Status: planned. Row `DUAL-SENSITIVITY` writes this module and its test file
//! `tests/dual.rs`, and sets `status: implemented` in `spec/dual.yaml`. Nothing else is in this
//! file yet.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! pub struct Dual<T> { pub value: T, pub derivative: T }
//! impl<T: Float> Add, Sub, Mul, Div, Neg for Dual<T> (Output = Dual<T>)
//! impl<T: Float> Scalar<T> for Dual<T>
//! pub fn sensitivity_coefficients<T: Float, M: Model<T>>(model: &M, x: &[T], work: &mut [Dual<T>], c: &mut [T]) -> Result<T, Error>
//! ```
//!
//! The rules of the dual numbers: `(a, a') + (b, b') = (a + b, a' + b')`,
//! `(a, a') (b, b') = (a b, a' b + a b')`, `(a, a') / (b, b') = (a / b, (a' b - a b') / b^2)`
//! (write it as `(a' - (a / b) b') / b`), `constant(v) = (v, 0)`, and for a function `g`:
//! `g((a, a')) = (g(a), g'(a) a')` with `sqrt' = 1 / (2 sqrt)`, `exp' = exp`, `ln' = 1 / a`,
//! `sin' = cos`, `cos' = -sin`, `powi(n)' = n a^(n - 1)` (`n = 0`: derivative 0). The value
//! part of every operation is the same operation of `T` (`crate::Float`), so the value of a
//! model in dual numbers is the same bits as its value in `T`.
//!
//! `sensitivity_coefficients`: inputs: `x` not empty, each value finite (name `"x"`); `work`
//! of length `n` (`"work"`); `c` of length `n` (`"c"`). For each `i`: fill `work` with
//! `(x_j, 0)`, set `work[i] = (x_i, 1)`, evaluate the model, and write the derivative part to
//! `c[i]`. Return the value part (`y`, the same in every evaluation). A value or a
//! coefficient that is not finite gives `Error::NoValue` (for example a logarithm of a negative
//! number, or a division by zero).
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, function
//! `sensitivity_coefficients`. The variant is `<model>/<point>/y` (the returned value) or
//! `<model>/<point>/c<i>` (coefficient `i`), with the models of `tests/common/models.rs`
//! (`TestModel::from_name`); the arguments are `x`, column `n` its length. Route X of the
//! rows is the complex-step derivative of the same model in numpy.
