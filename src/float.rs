//! The float trait of the crate: the operations that the methods need, for `f32` and `f64`.
//!
//! Design point G2 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it. In a module that also imports
/// [`crate::Scalar`], call these methods by their path (`Float::sqrt(x)`), because both traits
/// have methods of the same names.
///
/// # Units
/// The trait is unit-neutral. Callers supply compatible units for sums, dimensionless
/// arguments for logarithms/exponentials, and radians for trigonometric functions.
/// # Domain
/// All f32/f64 bit patterns are representable, including signed zero, NaN and infinities.
/// Arithmetic methods return values without validation or errors. For finite real results,
/// sqrt needs a nonnegative argument and ln a positive argument; overflow can produce infinity.
/// # Examples
/// ```
/// use ricemath_gum::Float;
/// fn root<T: Float>(x: T) -> T { x.sqrt() }
/// assert_eq!(root(4.0_f64).to_bits(), 2.0_f64.to_bits());
/// ```
///
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// Implemented for `f32` and `f64` only; each method computes in the implementing type, through
/// `libm`. `from_f64` rounds once and `to_f64` is exact.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::ZERO;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::ZERO;
    /// ```
    const ZERO: Self;
    /// 1.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::ONE;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::ONE;
    /// ```
    const ONE: Self;
    /// 2.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::TWO;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::TWO;
    /// ```
    const TWO: Self;
    /// 1/2.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::HALF;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::HALF;
    /// ```
    const HALF: Self;
    /// The circle constant pi.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::PI;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::PI;
    /// ```
    const PI: Self;
    /// A quiet NaN.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::NAN;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::NAN;
    /// ```
    const NAN: Self;
    /// Positive infinity (an infinite number of degrees of freedom).
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::INFINITY;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::INFINITY;
    /// ```
    const INFINITY: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::EPSILON;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::EPSILON;
    /// ```
    const EPSILON: Self;
    /// The largest finite value.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::MAX;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::MAX;
    /// ```
    const MAX: Self;
    /// The smallest positive normal value.
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::MIN_POSITIVE;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::MIN_POSITIVE;
    /// ```
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    ///
    /// ```
    /// use ricemath_gum::Float;
    /// let _value = <f64 as Float>::MANTISSA_DIGITS;
    /// ```
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::MANTISSA_DIGITS;
    /// ```
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::from_f64;
    /// ```
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::to_f64;
    /// ```
    fn to_f64(self) -> f64;
    /// The value nearest to the integer `n` (exact for `f64`; exact for `f32` up to `2^24`).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::from_u32;
    /// ```
    fn from_u32(n: u32) -> Self;
    /// The absolute value (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::abs;
    /// ```
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::min;
    /// ```
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::max;
    /// ```
    fn max(self, other: Self) -> Self;
    /// The largest integer value not above `self` (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::floor;
    /// ```
    fn floor(self) -> Self;
    /// The square root (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::sqrt;
    /// ```
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::exp;
    /// ```
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::exp_m1;
    /// ```
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::ln;
    /// ```
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::ln_1p;
    /// ```
    fn ln_1p(self) -> Self;
    /// The sine (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::sin;
    /// ```
    fn sin(self) -> Self;
    /// The cosine (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::cos;
    /// ```
    fn cos(self) -> Self;
    /// `self` raised to the integer power `n` (libm `pow`).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::powi;
    /// ```
    fn powi(self, n: i32) -> Self;
    /// `self` raised to the power `y` (libm `pow`).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::powf;
    /// ```
    fn powf(self, y: Self) -> Self;
    /// The error function (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::erf;
    /// ```
    fn erf(self) -> Self;
    /// The complementary error function `1 - erf(self)`, exact also for a large `self` (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::erfc;
    /// ```
    fn erfc(self) -> Self;
    /// The natural logarithm of the absolute value of the gamma function (libm).
    #[must_use]
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::ln_gamma;
    /// ```
    fn ln_gamma(self) -> Self;
    /// True for NaN.
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::is_nan;
    /// ```
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    /// Contract: [`Float`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Float#citation] for source, locator and read status, and
    /// [Float#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = <f64 as ricemath_gum::Float>::is_finite;
    /// ```
    fn is_finite(self) -> bool;
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the conversion to f32 rounds to nearest on purpose"
)]
fn f32_from_f64(v: f64) -> f32 {
    v as f32
}

fn f32_to_f64(v: f32) -> f64 {
    f64::from(v)
}

fn f32_from_u32(n: u32) -> f32 {
    f32_from_f64(f64::from(n))
}

fn f64_from_f64(v: f64) -> f64 {
    v
}

fn f64_to_f64(v: f64) -> f64 {
    v
}

fn f64_from_u32(n: u32) -> f64 {
    f64::from(n)
}

macro_rules! impl_float {
    ($t:ident, $from:ident, $to:ident, $from_u32:ident, $abs:path, $floor:path, $sqrt:path,
     $exp:path, $expm1:path, $ln:path, $ln1p:path, $sin:path, $cos:path, $pow:path,
     $erf:path, $erfc:path, $lgamma:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$t::consts::PI;
            const NAN: Self = $t::NAN;
            const INFINITY: Self = $t::INFINITY;
            const EPSILON: Self = $t::EPSILON;
            const MAX: Self = $t::MAX;
            const MIN_POSITIVE: Self = $t::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = $t::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                $from(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                $to(self)
            }
            #[inline]
            fn from_u32(n: u32) -> Self {
                $from_u32(n)
            }
            #[inline]
            fn abs(self) -> Self {
                $abs(self)
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn floor(self) -> Self {
                $floor(self)
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn sin(self) -> Self {
                $sin(self)
            }
            #[inline]
            fn cos(self) -> Self {
                $cos(self)
            }
            #[inline]
            fn powi(self, n: i32) -> Self {
                $pow(self, $from(f64::from(n)))
            }
            #[inline]
            fn powf(self, y: Self) -> Self {
                $pow(self, y)
            }
            #[inline]
            fn erf(self) -> Self {
                $erf(self)
            }
            #[inline]
            fn erfc(self) -> Self {
                $erfc(self)
            }
            #[inline]
            fn ln_gamma(self) -> Self {
                $lgamma(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                $t::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                $t::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    f32_from_f64,
    f32_to_f64,
    f32_from_u32,
    libm::fabsf,
    libm::floorf,
    libm::sqrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf,
    libm::sinf,
    libm::cosf,
    libm::powf,
    libm::erff,
    libm::erfcf,
    libm::lgammaf
);
impl_float!(
    f64,
    f64_from_f64,
    f64_to_f64,
    f64_from_u32,
    libm::fabs,
    libm::floor,
    libm::sqrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p,
    libm::sin,
    libm::cos,
    libm::pow,
    libm::erf,
    libm::erfc,
    libm::lgamma
);

#[cfg(test)]
mod tests {
    use super::Float;

    fn same<T: Float>(a: T, b: f64) -> bool {
        a.to_f64().to_bits() == b.to_bits()
    }

    #[test]
    fn libm_functions_are_used() {
        assert!(same(Float::sqrt(4.0_f64), 2.0));
        assert!(same(Float::sqrt(9.0_f32), 3.0));
        assert!(same(Float::ln(1.0_f64), 0.0));
        assert!(same(Float::exp(0.0_f32), 1.0));
        assert!(same(Float::exp_m1(0.0_f64), 0.0));
        assert!(same(Float::ln_1p(0.0_f64), 0.0));
        assert!(same(Float::sin(0.0_f64), 0.0));
        assert!(same(Float::cos(0.0_f32), 1.0));
        assert!(same(Float::powi(2.0_f64, 10), 1024.0));
        assert!(same(Float::powi(2.0_f32, -2), 0.25));
        assert!(same(Float::powf(4.0_f64, 0.5), 2.0));
        assert!(same(Float::erf(0.0_f64), 0.0));
        assert!(same(Float::erfc(0.0_f32), 1.0));
        assert!(same(Float::ln_gamma(1.0_f64), 0.0));
        assert!(same(Float::ln_gamma(2.0_f32), 0.0));
        assert!(same(Float::floor(-1.5_f64), -2.0));
        assert!(same(Float::abs(-0.0_f64), 0.0));
        assert!(same(Float::abs(-2.5_f32), 2.5));
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert!(same(<f32 as Float>::from_f64(0.5), 0.5));
        assert!(same(<f64 as Float>::from_u32(7), 7.0));
        assert!(same(<f32 as Float>::from_u32(16_777_216), 16_777_216.0));
        assert!(same(Float::to_f64(0.25_f32), 0.25));
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(<f32 as Float>::INFINITY));
        assert!(Float::is_finite(<f64 as Float>::MAX));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert!(same(<f64 as Float>::TWO * <f64 as Float>::HALF, 1.0));
        assert!(same(<f64 as Float>::PI, core::f64::consts::PI));
        assert!(same(<f32 as Float>::EPSILON, f64::from(f32::EPSILON)));
        assert!(same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE));
        assert!(same(Float::min(1.0_f64, 2.0), 1.0));
        assert!(same(Float::max(1.0_f32, 2.0), 2.0));
        assert!(same(<f64 as Float>::ZERO + <f64 as Float>::ONE, 1.0));
    }
}
