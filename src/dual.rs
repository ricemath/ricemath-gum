//! Dual numbers (value and first derivative) and the sensitivity coefficients of a
//! measurement model: exact first derivatives of the model, with no step size.
//!
//! Implements row `DUAL-SENSITIVITY`; validated by `tests/dual.rs` and `spec/dual.yaml`.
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

use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::error::{Error, check_all_finite, check_len, check_not_empty, value};
use crate::{Float, Model, Scalar};

/// A value and its first derivative with respect to one seeded direction.
///
/// # Units
/// `value` uses the expression unit; `derivative` uses that unit divided by the seeded input unit.
/// # Domain
/// All floating values can be stored, including NaN and infinities. Arithmetic follows
/// floating-point rules without returning errors; model evaluators reject nonfinite results.
/// Square root and logarithm derivatives require a positive value for finite derivatives.
/// # Examples
/// ```
/// let x = ricemath_gum::Dual { value: 3.0_f64, derivative: 1.0 };
/// assert_eq!((x * x).derivative.to_bits(), 6.0_f64.to_bits());
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/dual.yaml`.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dual<T> {
    /// The value of the expression.
    /// Contract: [`Dual`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Dual#citation] for source, locator and read status, and
    /// [Dual#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::dual::Dual<f64>| record.value;
    /// ```
    pub value: T,
    /// The derivative of the expression.
    /// Contract: [`Dual`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Dual#citation] for source, locator and read status, and
    /// [Dual#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::dual::Dual<f64>| record.derivative;
    /// ```
    pub derivative: T,
}

impl<T: Float> Add for Dual<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self {
            value: self.value + rhs.value,
            derivative: self.derivative + rhs.derivative,
        }
    }
}

impl<T: Float> Sub for Dual<T> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self {
            value: self.value - rhs.value,
            derivative: self.derivative - rhs.derivative,
        }
    }
}

/// The product rule for a pair of dual operands.
fn product<T: Float>(a: Dual<T>, b: Dual<T>) -> Dual<T> {
    Dual {
        value: a.value * b.value,
        derivative: a.derivative * b.value + a.value * b.derivative,
    }
}

impl<T: Float> Mul for Dual<T> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        product(self, rhs)
    }
}

/// The quotient rule without squaring the denominator.
fn quotient<T: Float>(a: Dual<T>, b: Dual<T>) -> Dual<T> {
    let value = a.value / b.value;
    Dual {
        value,
        derivative: (a.derivative - value * b.derivative) / b.value,
    }
}

impl<T: Float> Div for Dual<T> {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        quotient(self, rhs)
    }
}

impl<T: Float> Neg for Dual<T> {
    type Output = Self;
    fn neg(self) -> Self {
        Self {
            value: -self.value,
            derivative: -self.derivative,
        }
    }
}

impl<T: Float> Scalar<T> for Dual<T> {
    fn constant(v: T) -> Self {
        Self {
            value: v,
            derivative: T::ZERO,
        }
    }
    fn value(self) -> T {
        self.value
    }
    fn sqrt(self) -> Self {
        let value = Float::sqrt(self.value);
        Self {
            value,
            derivative: self.derivative / (T::TWO * value),
        }
    }
    fn exp(self) -> Self {
        let value = Float::exp(self.value);
        Self {
            value,
            derivative: value * self.derivative,
        }
    }
    fn ln(self) -> Self {
        Self {
            value: Float::ln(self.value),
            derivative: self.derivative / self.value,
        }
    }
    fn sin(self) -> Self {
        Self {
            value: Float::sin(self.value),
            derivative: Float::cos(self.value) * self.derivative,
        }
    }
    fn cos(self) -> Self {
        Self {
            value: Float::cos(self.value),
            derivative: -Float::sin(self.value) * self.derivative,
        }
    }
    fn powi(self, n: i32) -> Self {
        // Convert before subtracting so even i32::MIN has a representable exponent.
        let derivative = if n == 0 {
            T::ZERO
        } else {
            T::from_f64(f64::from(n))
                * Float::powf(self.value, T::from_f64(f64::from(n) - 1.0))
                * self.derivative
        };
        Self {
            value: Float::powi(self.value, n),
            derivative,
        }
    }
}

/// Evaluates a model and its exact first derivatives at the input estimates `x`.
///
/// Uses one model evaluation per input, seeding that input's derivative with one.
/// The caller supplies both buffers, each with the same length as `x`.
///
/// # Usage
///
/// Use for exact first derivatives of a model; for higher orders use `mixed_derivatives`.
/// `x` is non-empty and finite; `work` and `c` have its length.
/// `c[i]` is in output unit per unit of `x[i]`. `f32` and `f64` are supported.
/// Write the model generic over `Scalar`; a logarithm of a negative value fails.
///
/// # Validation order
/// Checks `x` (nonempty, finite), then `work` length, then `c` length.
/// Later model/derivative errors can leave work and earlier coefficients changed.
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for empty or nonfinite `x`, or a buffer with the
/// wrong length, checked in argument order. Returns [`Error::NoValue`] when a
/// model value or a sensitivity coefficient is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::{sensitivity_coefficients, Dual, Float, Model, Scalar};
/// struct Square;
/// impl<T: Float> Model<T> for Square {
///     fn eval<S: Scalar<T>>(&self, x: &[S]) -> S { x[0] * x[0] }
/// }
/// let mut work = [Dual { value: 0.0_f64, derivative: 0.0 }];
/// let mut c = [0.0_f64];
/// let y = sensitivity_coefficients(&Square, &[3.0], &mut work, &mut c)?;
/// assert_eq!(y.to_bits(), 9.0_f64.to_bits());
/// assert_eq!(c[0].to_bits(), 6.0_f64.to_bits());
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/dual.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// Call it first, then pass `c` to [`combined_standard_uncertainty`](crate::combined_standard_uncertainty). [`mixed_derivatives`](crate::mixed_derivatives) gives higher orders, and [`uncertainty_budget`](crate::uncertainty_budget) calls this function for you. The method is [automatic differentiation](https://en.wikipedia.org/wiki/Automatic_differentiation) with [dual numbers](https://en.wikipedia.org/wiki/Dual_number).
///
/// # See also
///
/// - [`mixed_derivatives`](crate::mixed_derivatives): derivatives up to third order in two inputs.
/// - [`uncertainty_budget`](crate::uncertainty_budget): uses these coefficients for a whole budget.
///
/// # References
///
/// <!-- bib:start -->
/// Method: `docs/methods/dual.md#sensitivity_coefficients`
///
/// - `JCGM (2008). JCGM 100:2008, Evaluation of measurement data: Guide to the expression of uncertainty in measurement. https://www.bipm.org/documents/20126/2071204/JCGM_100_2008_E.pdf` `5.1.3, eq. (11b) and note 1, p. 19`: see-also; read directly.
/// <!-- bib:end -->
pub fn sensitivity_coefficients<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    work: &mut [Dual<T>],
    c: &mut [T],
) -> Result<T, Error> {
    check_not_empty("x", x)?;
    check_all_finite("x", x)?;
    check_len("work", work, x.len())?;
    check_len("c", c, x.len())?;
    let mut y = T::ZERO;
    for (i, coefficient) in c.iter_mut().enumerate() {
        for (j, (slot, &estimate)) in work.iter_mut().zip(x).enumerate() {
            *slot = Dual {
                value: estimate,
                derivative: if i == j { T::ONE } else { T::ZERO },
            };
        }
        let result = model.eval(work);
        y = value(result.value)?;
        *coefficient = value(result.derivative)?;
    }
    Ok(y)
}
