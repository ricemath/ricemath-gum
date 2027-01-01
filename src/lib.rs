//! Measurement uncertainty by the GUM (JCGM 100) and its Monte Carlo supplement (JCGM 101),
//! for `f32` and `f64`.
//!
//! The law of propagation of uncertainty of first order (uncorrelated inputs, a correlation
//! matrix or a covariance matrix) and of second order; the sensitivity coefficients of a
//! measurement model by dual numbers (exact derivatives, no step size); the effective degrees
//! of freedom by the Welch-Satterthwaite formula; the coverage factor from the t distribution
//! and the expanded uncertainty; a complete uncertainty budget; and the propagation of
//! distributions by the Monte Carlo method with the adaptive stopping rule, with a random
//! source that the caller gives. Every fallible function returns `Result<_, Error>` (a value
//! or an [`Error`]); [`uniform_open`], the trait methods of [`Float`], [`Scalar`] and
//! [`Model`], and the arithmetic of [`Dual`] and [`Jet`] are infallible. The
//! functions are generic over the sealed trait [`Float`]; a measurement model is written once,
//! generic over [`Scalar`] (trait [`Model`]).
//!
//! The `_f32` forms take `f32`. The `_ratio` forms take integers and exact ratios ([`ExactNumber`]).
//!
//! The crate is unit-neutral: an uncertainty has the unit of its quantity, and a sensitivity
//! coefficient has the unit of the output divided by the unit of the input.
//!
//! [`Error`], [`Float`], [`Scalar`], [`Model`] and [`VERSION`] are available only at the crate
//! root. The functions and types in the `use` list below are available both at the crate root
//! and in their modules. The other public items (for example [`budget::contribution_shares`],
//! [`combine::output_covariance`], [`coverage::coverage_factor_trapezoidal`],
//! [`summary::TypeA`], [`summary::GumValidation`], [`summary::type_a_evaluation`] and
//! [`welch::type_b_rectangular`]) are available only in their modules.
//!
//! ```
//! use ricemath_gum::{
//!     effective_degrees_of_freedom, type_b_degrees_of_freedom, normal_cdf, normal_quantile,
//!     student_t_cdf, student_t_quantile, coverage_factor, expanded_uncertainty,
//!     coverage_probability, sensitivity_coefficients, mixed_derivatives,
//!     second_order_standard_uncertainty, uncertainty_budget, uniform_open, sample, mc_summary,
//!     monte_carlo_fixed, monte_carlo_adaptive, Dual, Jet, Derivatives, Budget, RandomSource,
//!     Distribution, McSummary, McResult,
//! };
//! ```
//!
//! The crate is `no_std` without the default feature `std`. It allocates nothing: a function
//! that needs room takes a slice from the caller. All transcendental math goes through
//! `libm`, so results are the same bits on every platform.
//!
//! ```
//! use ricemath_gum::combined_standard_uncertainty;
//! // y = x1 x2 at x1 = 2, x2 = 3: c = (3, 2). u(x1) = 0.1, u(x2) = 0.2.
//! let uc = combined_standard_uncertainty(&[3.0_f64, 2.0], &[0.1, 0.2]).unwrap();
//! assert!((uc - 0.5).abs() <= 4.0 * f64::EPSILON);
//! ```
#![cfg_attr(not(feature = "simd"), forbid(unsafe_code))]
#![cfg_attr(feature = "simd", deny(unsafe_code))]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod number;
mod numeric_slope;
mod scalar;
#[cfg(feature = "simd")]
#[cfg_attr(
    any(target_arch = "x86_64", target_arch = "aarch64"),
    expect(
        unsafe_code,
        reason = "SIMD kernels: std::arch intrinsics, scalar kernels are the reference"
    )
)]
mod simd;

pub mod batch;
pub mod budget;
pub mod combine;
pub mod comparison;
pub mod conformity;
pub mod coverage;
pub mod dual;
pub mod jet;
pub mod monte_carlo;
pub mod normal;
pub mod sampling;
pub mod second_order;
pub mod student_t;
pub mod summary;
pub mod welch;

#[path = "generated/uncertain_rest.rs"]
pub mod uncertain_rest;

pub use error::Error;
pub use float::Float;
pub use number::{ExactNumber, Fraction};
pub use scalar::{Model, Scalar};

// Public functions and types are also available at the crate root.
pub use combine::{
    combined_standard_uncertainty, combined_standard_uncertainty_correlated,
    combined_standard_uncertainty_correlated_ratio, combined_standard_uncertainty_covariance,
    combined_standard_uncertainty_covariance_ratio, combined_standard_uncertainty_ratio,
};

pub use budget::{Budget, uncertainty_budget};
pub use coverage::{
    coverage_factor, coverage_factor_ratio, coverage_probability, coverage_probability_ratio,
    expanded_uncertainty, expanded_uncertainty_ratio,
};
pub use dual::{Dual, sensitivity_coefficients};
pub use jet::{Derivatives, Jet, mixed_derivatives};
pub use monte_carlo::{McResult, monte_carlo_adaptive, monte_carlo_fixed};
pub use normal::{normal_cdf, normal_cdf_ratio, normal_quantile, normal_quantile_ratio};
pub use sampling::{Distribution, RandomSource, sample, uniform_open};
pub use second_order::second_order_standard_uncertainty;
pub use student_t::{
    student_t_cdf, student_t_cdf_ratio, student_t_quantile, student_t_quantile_ratio,
};
pub use summary::{McSummary, mc_summary};
pub use welch::{
    effective_degrees_of_freedom, effective_degrees_of_freedom_ratio, type_b_degrees_of_freedom,
    type_b_degrees_of_freedom_ratio,
};

/// The crate version, from `Cargo.toml`.
///
/// # Examples
/// ```
/// assert!(!ricemath_gum::VERSION.is_empty());
/// ```
///
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// N/A: the version is text, not a number of type `T`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
