//! Jets: truncated Taylor polynomials in two directions up to the third order, and the
//! partial derivatives of a measurement model up to the third order in two inputs. They give
//! the second-order terms of the law of propagation of uncertainty (`crate::second_order`).
//!
//! Row `JET-DERIVATIVES`; validated by `tests/jet.rs` and specified in `spec/jet.yaml`.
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

use crate::error::{check_all_finite, check_len, check_not_empty, invalid};
use crate::{Error, Float, Model, Scalar};
use core::ops::{Add, Div, Mul, Neg, Sub};

/// A third-order Taylor polynomial in two directions, with factorial-scaled coefficients.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jet<T> {
    /// Coefficients in the order `1, s, t, s², st, t², s³, s²t, st², t³`.
    pub coefficients: [T; 10],
}

impl<T: Float> Jet<T> {
    fn product(self, rhs: Self) -> Self {
        const POWERS: [(u32, u32); 10] = [
            (0, 0),
            (1, 0),
            (0, 1),
            (2, 0),
            (1, 1),
            (0, 2),
            (3, 0),
            (2, 1),
            (1, 2),
            (0, 3),
        ];
        let mut out = Self::constant(T::ZERO);
        for ((a, b), left) in POWERS.iter().zip(self.coefficients) {
            for ((c, d), right) in POWERS.iter().zip(rhs.coefficients) {
                if let Some((_, value)) = POWERS
                    .iter()
                    .zip(out.coefficients.iter_mut())
                    .find(|((s, t), _)| *s == a + c && *t == b + d)
                {
                    *value = *value + left * right;
                }
            }
        }
        out
    }

    // The arguments are g(a), g'(a), g''(a)/2, and g'''(a)/6.
    fn compose(mut self, value: T, first: T, second: T, third: T) -> Self {
        if let Some(a) = self.coefficients.first_mut() {
            *a = T::ZERO;
        }
        let square = self * self;
        let cube = square * self;
        let mut out = Self::constant(value);
        for (((out, d), d2), d3) in out
            .coefficients
            .iter_mut()
            .zip(self.coefficients)
            .zip(square.coefficients)
            .zip(cube.coefficients)
            .skip(1)
        {
            *out = first * d + second * d2 + third * d3;
        }
        out
    }

    fn reciprocal(self) -> Self {
        let r = T::ONE / self.value();
        self.compose(r, -r * r, r * r * r, -r * r * r * r)
    }
}

impl<T: Float> Add for Jet<T> {
    type Output = Self;
    fn add(mut self, rhs: Self) -> Self {
        for (a, b) in self.coefficients.iter_mut().zip(rhs.coefficients) {
            *a = *a + b;
        }
        self
    }
}
impl<T: Float> Sub for Jet<T> {
    type Output = Self;
    fn sub(mut self, rhs: Self) -> Self {
        for (a, b) in self.coefficients.iter_mut().zip(rhs.coefficients) {
            *a = *a - b;
        }
        self
    }
}
impl<T: Float> Mul for Jet<T> {
    type Output = Self;
    fn mul(self, rhs: Self) -> Self {
        self.product(rhs)
    }
}
impl<T: Float> Div for Jet<T> {
    type Output = Self;
    fn div(self, rhs: Self) -> Self {
        self.product(rhs.reciprocal())
    }
}
impl<T: Float> Neg for Jet<T> {
    type Output = Self;
    fn neg(mut self) -> Self {
        for a in &mut self.coefficients {
            *a = -*a;
        }
        self
    }
}
impl<T: Float> Scalar<T> for Jet<T> {
    fn constant(v: T) -> Self {
        let mut coefficients = [T::ZERO; 10];
        if let Some(a) = coefficients.first_mut() {
            *a = v;
        }
        Self { coefficients }
    }
    fn value(self) -> T {
        self.coefficients.first().copied().unwrap_or(T::NAN)
    }
    fn sqrt(self) -> Self {
        let a = self.value();
        let v = a.sqrt();
        let first = T::HALF / v;
        let second = -first / (T::from_u32(4) * a);
        self.compose(v, first, second, -second / (T::TWO * a))
    }
    fn exp(self) -> Self {
        let v = self.value().exp();
        self.compose(v, v, v * T::HALF, v / T::from_u32(6))
    }
    fn ln(self) -> Self {
        let a = self.value();
        let r = T::ONE / a;
        self.compose(a.ln(), r, -r * r * T::HALF, r * r * r / T::from_u32(3))
    }
    fn sin(self) -> Self {
        let a = self.value();
        self.compose(
            a.sin(),
            a.cos(),
            -a.sin() * T::HALF,
            -a.cos() / T::from_u32(6),
        )
    }
    fn cos(self) -> Self {
        let a = self.value();
        self.compose(
            a.cos(),
            -a.sin(),
            -a.cos() * T::HALF,
            a.sin() / T::from_u32(6),
        )
    }
    fn powi(self, n: i32) -> Self {
        if n == 0 {
            return Self::constant(T::ONE);
        }
        let a = self.value();
        let k = T::from_f64(f64::from(n));
        let derivative = |order: u32| {
            if n >= 0 && i64::from(n) < i64::from(order) {
                return T::ZERO;
            }
            let factor = (0..order).fold(T::ONE, |v, j| v * (k - T::from_u32(j)));
            factor * a.powf(T::from_f64(f64::from(n) - f64::from(order)))
        };
        self.compose(
            a.powi(n),
            derivative(1),
            derivative(2) * T::HALF,
            derivative(3) / T::from_u32(6),
        )
    }
}

/// A model value and its partial derivatives through order three in inputs `i` and `j`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Derivatives<T> {
    /// The model value.
    pub value: T,
    /// First derivative in input `i`.
    pub d_i: T,
    /// First derivative in input `j`.
    pub d_j: T,
    /// Second derivative in input `i`.
    pub d_ii: T,
    /// Mixed second derivative.
    pub d_ij: T,
    /// Second derivative in input `j`.
    pub d_jj: T,
    /// Third derivative in input `i`.
    pub d_iii: T,
    /// Third derivative, twice in `i` and once in `j`.
    pub d_iij: T,
    /// Third derivative, once in `i` and twice in `j`.
    pub d_ijj: T,
    /// Third derivative in input `j`.
    pub d_jjj: T,
}

/// Evaluate a model once in jets to obtain its derivatives in two input directions.
///
/// # Errors
/// Returns [`Error::InvalidInput`] for empty or non-finite `x`, out-of-range `i` or `j`,
/// or `work` whose length differs from `x`. Returns [`Error::NoValue`] for a non-finite field.
///
/// # Example
/// ```
/// use ricemath_gum::{Float, Model, Scalar};
/// struct Square;
/// impl<T: Float> Model<T> for Square {
///     fn eval<S: Scalar<T>>(&self, x: &[S]) -> S { x[0] * x[0] }
/// }
/// let mut work = [ricemath_gum::jet::Jet { coefficients: [0.0_f64; 10] }];
/// let d = ricemath_gum::jet::mixed_derivatives(&Square, &[1.5], 0, 0, &mut work)?;
/// assert_eq!(d.d_ii.to_bits(), 2.0_f64.to_bits());
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
pub fn mixed_derivatives<T: Float, M: Model<T>>(
    model: &M,
    x: &[T],
    i: usize,
    j: usize,
    work: &mut [Jet<T>],
) -> Result<Derivatives<T>, Error> {
    check_not_empty("x", x)?;
    check_all_finite("x", x)?;
    if i >= x.len() {
        return Err(invalid("i", "must be less than the input length"));
    }
    if j >= x.len() {
        return Err(invalid("j", "must be less than the input length"));
    }
    check_len("work", work, x.len())?;
    for (k, (jet, v)) in work.iter_mut().zip(x).enumerate() {
        *jet = Jet::constant(*v);
        for (degree, coefficient) in jet.coefficients.iter_mut().enumerate().skip(1).take(2) {
            if (degree == 1 && k == i) || (degree == 2 && k == j) {
                *coefficient = T::ONE;
            }
        }
    }
    let mut coefficients = model.eval(work).coefficients;
    for (v, factor) in coefficients.iter_mut().zip([1, 1, 1, 2, 1, 2, 6, 2, 2, 6]) {
        *v = *v * T::from_u32(factor);
        if !v.is_finite() {
            return Err(Error::NoValue {
                reason: "a derivative field is not finite",
            });
        }
    }
    let [
        value,
        d_i,
        d_j,
        d_ii,
        d_ij,
        d_jj,
        d_iii,
        d_iij,
        d_ijj,
        d_jjj,
    ] = coefficients;
    Ok(Derivatives {
        value,
        d_i,
        d_j,
        d_ii,
        d_ij,
        d_jj,
        d_iii,
        d_iij,
        d_ijj,
        d_jjj,
    })
}
