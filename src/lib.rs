//! Measurement uncertainty by the GUM (JCGM 100) and its Monte Carlo supplement (JCGM 101),
//! for `f32` and `f64`.
//!
//! The law of propagation of uncertainty of first order (uncorrelated inputs, a correlation
//! matrix or a covariance matrix) and of second order; the sensitivity coefficients of a
//! measurement model by dual numbers (exact derivatives, no step size); the effective degrees
//! of freedom by the Welch-Satterthwaite formula; the coverage factor from the t distribution
//! and the expanded uncertainty; a complete uncertainty budget; and the propagation of
//! distributions by the Monte Carlo method with the adaptive stopping rule, with a random
//! source that the caller gives. Every function returns a value or an [`Error`]. The
//! functions are generic over the sealed trait [`Float`]; a measurement model is written once,
//! generic over [`Scalar`] (trait [`Model`]).
//!
//! The crate is unit-neutral: an uncertainty has the unit of its quantity, and a sensitivity
//! coefficient has the unit of the output divided by the unit of the input.
//!
//! This crate is at its start: `PLAN.md` in the repository lists the rows that build it.
//! Today the module [`combine`] is written. Each other function module holds the description
//! of the functions that a row writes; functions are called by their module path, for example
//! `ricemath_gum::welch::effective_degrees_of_freedom`.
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
#![forbid(unsafe_code)]
#![cfg_attr(not(feature = "std"), no_std)]

mod error;
mod float;
mod scalar;

pub mod budget;
pub mod combine;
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

pub use error::Error;
pub use float::Float;
pub use scalar::{Model, Scalar};

// Root-level re-exports of the functions. A function row adds nothing here: the report row of
// release 0.1 adds the re-exports of the functions and types that the other rows wrote.
pub use combine::{
    combined_standard_uncertainty, combined_standard_uncertainty_correlated,
    combined_standard_uncertainty_covariance,
};

/// The crate version, from `Cargo.toml`.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

#[cfg(test)]
mod tests {
    #[test]
    fn version_is_set() {
        assert_eq!(super::VERSION.split('.').count(), 3);
    }
}
