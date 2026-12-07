//! The measurement model and the number trait it is written in.
//!
//! Design point G5 (`PLAN.md`). A caller writes the measurement model `Y = f(X1, ..., XN)`
//! once, generic over [`Scalar`]. The crate evaluates it with plain values (`f32` or `f64`,
//! for the estimate and the Monte Carlo trials), with dual numbers (`crate::dual`, exact
//! first derivatives: the sensitivity coefficients) and with jets (`crate::jet`, exact
//! derivatives up to the third order: the second-order terms of the GUM). No step size is
//! chosen and no difference quotient is formed.
//!
//! ```
//! use ricemath_gum::{Float, Model, Scalar};
//!
//! /// `P = V^2 / R`: the power in a resistor.
//! struct Power;
//!
//! impl<T: Float> Model<T> for Power {
//!     fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
//!         match x {
//!             [v, r] => v.powi(2) / *r,
//!             _ => S::constant(T::NAN),
//!         }
//!     }
//! }
//!
//! let p: f64 = Power.eval(&[2.0_f64, 4.0]);
//! assert!((p - 1.0).abs() < 1e-15);
//! ```

use core::fmt::Debug;
use core::ops::{Add, Div, Mul, Neg, Sub};

use crate::float::Float;

/// A number type in which a measurement model is written: the plain float type `T`, or a
/// type that carries derivatives with respect to the inputs of the model.
///
/// The operations are those of an ordinary real number. A model that needs a constant
/// writes `S::constant(v)`. A function that is not in this list cannot be used in a model
/// (write it from these, for example `tan(x) = sin(x) / cos(x)`).
///
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
pub trait Scalar<T: Float>:
    Copy
    + Debug
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
{
    /// A constant: its derivatives are 0.
    #[must_use]
    fn constant(v: T) -> Self;
    /// The value (the derivatives are dropped).
    fn value(self) -> T;
    /// The square root.
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self`.
    #[must_use]
    fn exp(self) -> Self;
    /// The natural logarithm.
    #[must_use]
    fn ln(self) -> Self;
    /// The sine.
    #[must_use]
    fn sin(self) -> Self;
    /// The cosine.
    #[must_use]
    fn cos(self) -> Self;
    /// `self` raised to the integer power `n`.
    #[must_use]
    fn powi(self, n: i32) -> Self;
}

impl<T: Float> Scalar<T> for T {
    #[inline]
    fn constant(v: T) -> Self {
        v
    }
    #[inline]
    fn value(self) -> T {
        self
    }
    #[inline]
    fn sqrt(self) -> Self {
        Float::sqrt(self)
    }
    #[inline]
    fn exp(self) -> Self {
        Float::exp(self)
    }
    #[inline]
    fn ln(self) -> Self {
        Float::ln(self)
    }
    #[inline]
    fn sin(self) -> Self {
        Float::sin(self)
    }
    #[inline]
    fn cos(self) -> Self {
        Float::cos(self)
    }
    #[inline]
    fn powi(self, n: i32) -> Self {
        Float::powi(self, n)
    }
}

/// A measurement model `Y = f(X1, ..., XN)` with `N` inputs and one output.
///
/// `eval` gets the `N` input values in a slice and returns the output. It must give the
/// same result for every [`Scalar`] type (write it once, generic over `S`). A slice of
/// the wrong length is the caller's error: the functions of the crate always pass a slice
/// of the length of their input estimates. A model may return NaN for an input outside its
/// domain; the functions then return an error.
///
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
pub trait Model<T: Float> {
    /// The output of the model at the inputs `x`.
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S;
}

#[cfg(test)]
mod tests {
    use super::{Model, Scalar};
    use crate::float::Float;

    struct Mixed;

    impl<T: Float> Model<T> for Mixed {
        fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
            match x {
                [a, b] => {
                    (a.exp() + b.ln() - a.sin() * b.cos()) / a.sqrt()
                        + S::constant(T::TWO) * b.powi(3)
                        - (-*a)
                }
                _ => S::constant(T::NAN),
            }
        }
    }

    fn mixed(a: f64, b: f64) -> f64 {
        (libm::exp(a) + libm::log(b) - libm::sin(a) * libm::cos(b)) / libm::sqrt(a)
            + 2.0 * libm::pow(b, 3.0)
            + a
    }

    #[test]
    fn plain_values_use_the_float_operations() {
        let y: f64 = Mixed.eval(&[0.7_f64, 1.3]);
        assert_eq!(y.to_bits(), mixed(0.7, 1.3).to_bits());
        let y: f32 = Mixed.eval(&[0.5_f32, 2.0]);
        assert!(Float::is_finite(y));
        let c = <f32 as Scalar<f32>>::constant(3.5);
        assert_eq!(<f32 as Scalar<f32>>::value(c).to_bits(), 3.5_f32.to_bits());
        let nan: f64 = Mixed.eval(&[1.0_f64]);
        assert!(nan.is_nan());
    }
}
