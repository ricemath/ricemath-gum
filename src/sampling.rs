//! Random samples of the input distributions of the Monte Carlo method (JCGM 101) from a
//! random source that the caller gives.
//!
//! Implemented by row `SAMPLING`, with replay tests in `tests/sampling.rs` and the
//! specification in `spec/sampling.yaml`.
//!
//! Items to write (keep each signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub trait RandomSource { fn next_u64(&mut self) -> u64; }
//! #[derive(Clone, Copy, Debug, PartialEq)]
//! #[non_exhaustive]
//! pub enum Distribution<T> {
//!     Normal { mean: T, standard_deviation: T },
//!     Rectangular { lower: T, upper: T },
//!     Triangular { lower: T, mode: T, upper: T },
//!     Arcsine { lower: T, upper: T },
//!     StudentT { mean: T, scale: T, degrees_of_freedom: T },
//! }
//! pub fn uniform_open<T: Float>(bits: u64) -> T
//! pub fn sample<T: Float, R: RandomSource>(distribution: &Distribution<T>, rng: &mut R) -> Result<T, Error>
//! ```
//!
//! The crate has no generator of its own: the caller implements `RandomSource` (a generator
//! of 64 uniform random bits for each call). The results depend only on the bits, so a run is
//! the same bits on every platform.
//!
//! `uniform_open(bits)`: a value in `(0, 1)`, never 0 or 1: `f64`:
//! `((bits >> 12) + 1/2) / 2^52`; `f32`: `((bits >> 41) + 1/2) / 2^23` (the top
//! `MANTISSA_DIGITS - 1` bits, so that the value is exact: no rounding). The smallest value is
//! `2^-53` (`f32`: `2^-24`) and the largest is `1 - 2^-53` (`f32`: `1 - 2^-24`).
//! Write it without a cast that loses bits (clippy `cast_precision_loss` is a gate error):
//! split the integer into parts below `2^32` (`u32` from a shifted and masked `u64` is exact),
//! convert with `T::from_u32` and combine with exact multiplications by powers of 2.
//!
//! `sample`: checks of the parameters, in the order of the fields, each finite (names as the
//! fields: `"mean"`, `"standard_deviation"`, `"lower"`, `"upper"`, `"mode"`, `"scale"`,
//! `"degrees_of_freedom"`): `standard_deviation >= 0`; `upper > lower` (`"upper"`);
//! `lower <= mode <= upper` (`"mode"`); `scale >= 0`; `degrees_of_freedom > 0`. Then the
//! method below, with `U` = `uniform_open(rng.next_u64())` (one call each time `U` appears,
//! in the order written; keep the operation order: the fixture rows replay the same draws):
//!
//! ```text
//! standard normal Z:  u1 = U; u2 = U; r = sqrt(-(2 ln u1)); Z = r cos((2 PI) u2)
//! Normal:       mean + standard_deviation Z
//! Rectangular:  lower + (upper - lower) U
//! Triangular:   u = U; fc = (mode - lower) / (upper - lower);
//!               u < fc:  lower + sqrt((u (upper - lower)) (mode - lower))
//!               else:    upper - sqrt(((1 - u) (upper - lower)) (upper - mode))
//! Arcsine:      u = U; mid = HALF (lower + upper);
//!               half = HALF (upper - lower); mid + half sin(PI (u - HALF))
//! StudentT:     nu = degrees_of_freedom; z = Z; g = 2 G(HALF nu); t = z / sqrt(g / nu);
//!               mean + scale t
//! G(alpha), gamma with shape alpha and scale 1 (Marsaglia and Tsang):
//!   alpha < 1:  g = G(alpha + 1); u = U; g u^(1 / alpha)   (powf)
//!   else:       d = alpha - 1 / 3; c = 1 / sqrt(9 d)
//!               repeat at most 1000 times: z = Z; v = 1 + c z; v <= 0: next round;
//!                 v = (v v) v; u = U;
//!                 ln u < (((HALF z) z + d) - d v) + d ln v: return d v
//!               after 1000 rounds: Error::NoConvergence
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`. `uniform_open`: variant
//! `b<bits>` (the decimal `u64`), no arguments, exact. `sample`: variant
//! `<distribution>/<set>/s<seed>/i<index>` with `<distribution>` one of `normal`,
//! `rectangular`, `triangular`, `arcsine`, `student_t`; the arguments are the fields in the
//! order above; the value is sample number `index` (from 0) of the generator
//! `tests/common/rng.rs` with that seed (draw `index + 1` samples with one generator, keep
//! the last). The test implements `RandomSource` for `SplitMix64` with `next`.

use crate::error::{check_all_finite, check_all_non_negative, invalid, value};
use crate::{Error, Float};

/// A caller's source of uniformly distributed 64-bit words.
///
/// # Units
/// Random words are dimensionless integers.
/// # Domain
/// Every u64 word is accepted, including zero and `u64::MAX`. Implementations supply
/// uniformly distributed words for statistical use; this trait performs no validation and
/// returns no errors. Calling `next_u64` can change the source state.
/// # Examples
/// ```
/// use ricemath_gum::RandomSource;
/// struct Words(u64);
/// impl RandomSource for Words {
///     fn next_u64(&mut self) -> u64 { self.0 = self.0.wrapping_add(1); self.0 }
/// }
/// assert_eq!(Words(0).next_u64(), 1);
/// ```
///
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none. The citations of the spec are in `spec/sampling.yaml`.
/// # Precision
/// N/A: the source returns `u64` words, not values of `T`.
pub trait RandomSource {
    /// Returns the next word of random bits.
    /// Contract: [`RandomSource`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [RandomSource#citation] for source, locator and read status, and
    /// [RandomSource#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |source: &mut dyn ricemath_gum::RandomSource| source.next_u64();
    /// ```
    fn next_u64(&mut self) -> u64;
}

/// An input distribution, with parameters in the units of the input quantity.
///
/// # Units
/// Locations, scales, bounds and modes use the input quantity unit; degrees of freedom
/// are dimensionless.
/// # Domain
/// Construction is unchecked. [`sample`] requires finite parameters; normal deviation and
/// Student-t scale are nonnegative, Student-t degrees of freedom are positive, upper bounds
/// exceed lower bounds, and a triangular mode lies between its bounds. Infinities are rejected.
/// Parameter errors are reported in the field order of each variant; see [`sample`].
/// # Examples
/// ```
/// let law = ricemath_gum::Distribution::Rectangular { lower: -1.0_f64, upper: 1.0 };
/// assert!(matches!(law, ricemath_gum::Distribution::Rectangular { .. }));
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/sampling.yaml`.
/// # Precision
/// The fields and operations use the number type `T` of the item; no f64 coefficient is used.
#[derive(Clone, Copy, Debug, PartialEq)]
#[non_exhaustive]
pub enum Distribution<T> {
    /// A normal distribution.
    /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Distribution#citation] for source, locator and read status, and
    /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| matches!(record, ricemath_gum::sampling::Distribution::Normal { .. });
    /// ```
    Normal {
        /// The mean.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Normal { mean, .. } = record { let _ = mean; } };
        /// ```
        mean: T,
        /// The nonnegative standard deviation.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Normal { standard_deviation, .. } = record { let _ = standard_deviation; } };
        /// ```
        standard_deviation: T,
    },
    /// A uniform distribution between two bounds.
    /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Distribution#citation] for source, locator and read status, and
    /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| matches!(record, ricemath_gum::sampling::Distribution::Rectangular { .. });
    /// ```
    Rectangular {
        /// The lower bound.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Rectangular { lower, .. } = record { let _ = lower; } };
        /// ```
        lower: T,
        /// The upper bound, strictly above the lower bound.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Rectangular { upper, .. } = record { let _ = upper; } };
        /// ```
        upper: T,
    },
    /// A triangular distribution with its peak at the mode.
    /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Distribution#citation] for source, locator and read status, and
    /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| matches!(record, ricemath_gum::sampling::Distribution::Triangular { .. });
    /// ```
    Triangular {
        /// The lower bound.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Triangular { lower, .. } = record { let _ = lower; } };
        /// ```
        lower: T,
        /// The mode, between the bounds inclusive.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Triangular { mode, .. } = record { let _ = mode; } };
        /// ```
        mode: T,
        /// The upper bound, strictly above the lower bound.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Triangular { upper, .. } = record { let _ = upper; } };
        /// ```
        upper: T,
    },
    /// An arcsine distribution between two bounds.
    /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Distribution#citation] for source, locator and read status, and
    /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| matches!(record, ricemath_gum::sampling::Distribution::Arcsine { .. });
    /// ```
    Arcsine {
        /// The lower bound.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Arcsine { lower, .. } = record { let _ = lower; } };
        /// ```
        lower: T,
        /// The upper bound, strictly above the lower bound.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::Arcsine { upper, .. } = record { let _ = upper; } };
        /// ```
        upper: T,
    },
    /// A location and scale transform of a Student t variate.
    /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Distribution#citation] for source, locator and read status, and
    /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| matches!(record, ricemath_gum::sampling::Distribution::StudentT { .. });
    /// ```
    StudentT {
        /// The location parameter (the mean when it exists).
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::StudentT { mean, .. } = record { let _ = mean; } };
        /// ```
        mean: T,
        /// The nonnegative scale parameter.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::StudentT { scale, .. } = record { let _ = scale; } };
        /// ```
        scale: T,
        /// The finite, positive degrees of freedom.
        /// Contract: [`Distribution`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Distribution#citation] for source, locator and read status, and
        /// [Distribution#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::sampling::Distribution<f64>| { if let ricemath_gum::sampling::Distribution::StudentT { degrees_of_freedom, .. } = record { let _ = degrees_of_freedom; } };
        /// ```
        degrees_of_freedom: T,
    },
}

/// Turns 64 random bits into a random number strictly between 0 and 1.
///
/// Maps the highest significand bits to an exact value strictly between 0 and 1.
///
/// # Usage
///
/// Use to map 64 uniform random bits to `(0, 1)`; for a distribution use `sample`.
/// Every `u64` is valid. Only the top 52 bits (`f64`) or 23 bits (`f32`) are used.
/// The result is never 0 or 1: `f64` spans `2^-53` to `1 - 2^-53`, `f32` `2^-24` to `1 - 2^-24`.
/// A counter or small integers are not random bits: small ones give values near 0.
///
/// # Examples
///
/// ```
/// use ricemath_gum::uniform_open;
/// let u: f64 = uniform_open(0);
/// assert_eq!(u, f64::EPSILON / 2.0);
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/sampling.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// [`sample`] calls it to draw from a distribution. Your [random source](https://en.wikipedia.org/wiki/Pseudorandom_number_generator) gives the bits.
///
/// # See also
///
/// - [`sample`]: draws from a distribution.
/// - [`RandomSource`]: the caller's source of the bits.
#[must_use]
pub fn uniform_open<T: Float>(bits: u64) -> T {
    let shifted = bits >> (65 - T::MANTISSA_DIGITS);
    // Each conversion is exact: the mask and shift bound the integer parts.
    let low = T::from_u32(u32::try_from(shifted & 0xffff_ffff).unwrap_or(0));
    let high = T::from_u32(u32::try_from(shifted >> 32).unwrap_or(0));
    let factor = if T::MANTISSA_DIGITS == 53 {
        T::from_f64(1.0 / 4_503_599_627_370_496.0)
    } else {
        T::from_f64(1.0 / 8_388_608.0)
    };
    (high * T::from_f64(4_294_967_296.0) + low + T::HALF) * factor
}

fn normal<T: Float, R: RandomSource>(rng: &mut R) -> T {
    let u1 = uniform_open::<T>(rng.next_u64());
    let u2 = uniform_open::<T>(rng.next_u64());
    let r = (-(T::TWO * u1.ln())).sqrt();
    r * ((T::TWO * T::PI) * u2).cos()
}

fn gamma<T: Float, R: RandomSource>(alpha: T, rng: &mut R) -> Result<T, Error> {
    if alpha < T::ONE {
        let g = gamma(alpha + T::ONE, rng)?;
        let u = uniform_open::<T>(rng.next_u64());
        return Ok(g * u.powf(T::ONE / alpha));
    }
    let d = alpha - T::ONE / T::from_u32(3);
    let c = T::ONE / (T::from_u32(9) * d).sqrt();
    for _ in 0..1000 {
        let z = normal::<T, _>(rng);
        let v = T::ONE + c * z;
        if v <= T::ZERO {
            continue;
        }
        let v = (v * v) * v;
        let u = uniform_open::<T>(rng.next_u64());
        if u.ln() < (((T::HALF * z) * z + d) - d * v) + d * v.ln() {
            return Ok(d * v);
        }
    }
    Err(Error::NoConvergence {
        reason: "gamma sampler exceeded 1000 rounds",
    })
}

fn bounds<T: Float>(lower: T, upper: T) -> Result<(), Error> {
    check_all_finite("upper", &[upper])?;
    if upper <= lower {
        return Err(invalid("upper", "must be greater than lower"));
    }
    Ok(())
}

/// Draws one random value from a distribution that you describe.
///
/// Draws one sample using the methods and draw order documented by this module.
///
/// # Usage
///
/// Use for one draw from a `Distribution`; to propagate use `monte_carlo_fixed`.
/// Parameters are finite and in the input unit; `standard_deviation`, `scale >= 0`.
/// `upper > lower`; `mode` within them; `degrees_of_freedom > 0`, dimensionless.
/// `standard_deviation` is not a variance. `f32` and `f64` are supported.
///
/// # Validation order
/// Checks distribution fields in variant declaration order; each field is finite,
/// with nonnegative normal deviation and t scale, positive t degrees of freedom, ordered
/// bounds, and an in-bounds triangular mode. Parameter errors precede random draws.
/// Sampling advances `rng`; later `NoValue` or `NoConvergence` errors do not restore it.
///
/// # Errors
///
/// [`Error::InvalidInput`], named by field: a parameter not finite or out of its range above.
/// [`Error::NoConvergence`]: the gamma sampler (t distribution) exceeds 1000 rounds.
/// [`Error::NoValue`]: the sample is not finite.
///
/// # Examples
///
/// ```
/// use ricemath_gum::{sample, Distribution, RandomSource};
/// struct Counter(u64);
/// impl RandomSource for Counter {
///     fn next_u64(&mut self) -> u64 {
///         self.0 = self.0.wrapping_add(1);
///         self.0
///     }
/// }
/// let d = Distribution::Rectangular { lower: 2.0_f64, upper: 5.0 };
/// let x = sample(&d, &mut Counter(0))?;
/// assert!((2.0..=5.0).contains(&x));
/// # Ok::<(), ricemath_gum::Error>(())
/// ```
///
/// # Citation
/// Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the
/// spec are in `spec/sampling.yaml`.
/// # Precision
/// Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once.
/// No published f64-coefficient formula is used.
/// # How it fits
///
/// It uses [`uniform_open`] for its random numbers. [`monte_carlo_fixed`](crate::monte_carlo_fixed) and [`monte_carlo_adaptive`](crate::monte_carlo_adaptive) call it once for each input in each trial. The normal draw uses the [Box-Muller transform](https://en.wikipedia.org/wiki/Box%E2%80%93Muller_transform).
///
/// # See also
///
/// - [`uniform_open`]: the uniform value from raw bits.
/// - [`monte_carlo_fixed`](crate::monte_carlo_fixed): many draws through a model.
pub fn sample<T: Float, R: RandomSource>(
    distribution: &Distribution<T>,
    rng: &mut R,
) -> Result<T, Error> {
    let result = match *distribution {
        Distribution::Normal {
            mean,
            standard_deviation,
        } => {
            check_all_finite("mean", &[mean])?;
            check_all_non_negative("standard_deviation", &[standard_deviation])?;
            mean + standard_deviation * normal::<T, _>(rng)
        }
        Distribution::Rectangular { lower, upper } | Distribution::Arcsine { lower, upper } => {
            check_all_finite("lower", &[lower])?;
            bounds(lower, upper)?;
            let u = uniform_open::<T>(rng.next_u64());
            if matches!(distribution, Distribution::Rectangular { .. }) {
                lower + (upper - lower) * u
            } else {
                let mid = T::HALF * (lower + upper);
                let half = T::HALF * (upper - lower);
                mid + half * (T::PI * (u - T::HALF)).sin()
            }
        }
        Distribution::Triangular { lower, mode, upper } => {
            check_all_finite("lower", &[lower])?;
            check_all_finite("mode", &[mode])?;
            if mode < lower || mode > upper {
                return Err(invalid("mode", "must lie between lower and upper"));
            }
            bounds(lower, upper)?;
            let u = uniform_open::<T>(rng.next_u64());
            let fc = (mode - lower) / (upper - lower);
            if u < fc {
                lower + ((u * (upper - lower)) * (mode - lower)).sqrt()
            } else {
                upper - (((T::ONE - u) * (upper - lower)) * (upper - mode)).sqrt()
            }
        }
        Distribution::StudentT {
            mean,
            scale,
            degrees_of_freedom: nu,
        } => {
            check_all_finite("mean", &[mean])?;
            check_all_non_negative("scale", &[scale])?;
            check_all_finite("degrees_of_freedom", &[nu])?;
            if nu <= T::ZERO {
                return Err(invalid("degrees_of_freedom", "must be positive"));
            }
            let z = normal::<T, _>(rng);
            let g = T::TWO * gamma(T::HALF * nu, rng)?;
            let t = z / (g / nu).sqrt();
            mean + scale * t
        }
    };
    value(result)
}

#[cfg(test)]
mod mutant_tests {
    use super::{RandomSource, gamma};

    struct Counting(u64);
    impl RandomSource for Counting {
        fn next_u64(&mut self) -> u64 {
            self.0 += 1;
            0
        }
    }

    #[test]
    fn unit_gamma_uses_direct_rejection_without_shape_boost() {
        let mut rng = Counting(0);
        assert!(gamma(1.0_f64, &mut rng).unwrap() > 0.0);
        assert_eq!(rng.0, 3);
    }
    struct AcceptanceWords(usize);
    impl RandomSource for AcceptanceWords {
        fn next_u64(&mut self) -> u64 {
            let word = [
                638_990_273_332_314_844,
                7_543_584_200_517_133_485,
                4_668_979_370_327_539_712,
            ]
            .get(self.0)
            .copied()
            .unwrap_or(0);
            self.0 += 1;
            word
        }
    }

    #[test]
    fn gamma_rejects_equal_log_acceptance_threshold() {
        // These raw words put ln(u) exactly on the f32 acceptance threshold.
        // Equality must reject the first candidate, consuming another round.
        let mut rng = AcceptanceWords(0);
        assert!(gamma(1.0_f32, &mut rng).unwrap() > 0.0);
        assert_eq!(rng.0, 6);
    }
}
