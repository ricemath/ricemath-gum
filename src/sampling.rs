//! Random samples of the input distributions of the Monte Carlo method (JCGM 101) from a
//! random source that the caller gives.
//!
//! Status: planned. Row `SAMPLING` writes this module and its test file `tests/sampling.rs`,
//! and sets `status: implemented` in `spec/sampling.yaml`. Nothing else is in this file yet.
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
