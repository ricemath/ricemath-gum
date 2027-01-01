//! The error type of every function, and the shared input and result checks.
//!
//! Design point G4 (`PLAN.md`). The checks are crate-internal. A function checks its inputs
//! first, in the order of its arguments (a slice element by element), and computes nothing
//! before they pass. The first input that fails is the name in the error.

use core::fmt;

use crate::float::Float;

/// Why a function gave no value.
///
/// # Units
/// Error names and reasons are text and have no measurement unit.
/// # Domain
/// All variants carry static text, without numerical parameters. Constructing an error
/// performs no validation. `InvalidInput` names the first rejected field according to the
/// called function contract; `NoValue` describes a result failure and `NoConvergence` an iteration limit.
/// # Examples
/// ```
/// let e = ricemath_gum::Error::InvalidInput { name: "p", reason: "outside domain" };
/// assert!(e.to_string().contains("p"));
/// ```
///
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// N/A: the error values hold no numbers of type `T`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// An input is not valid: NaN, infinite where a finite value is needed, outside its
    /// domain, or a slice of the wrong length.
    /// Contract: [Error]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Error#citation] for source, locator and read status, and
    /// [Error#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::error::Error| matches!(record, ricemath_gum::error::Error::InvalidInput { .. });
    /// ```
    InvalidInput {
        /// The name of the argument, as in the signature (`"c"`, `"u"`, `"r"`, `"v"`, `"nu"`,
        /// `"p"`, `"x"`, ...).
        /// Contract: [Error]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Error#citation] for source, locator and read status, and
        /// [Error#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::error::Error| { if let ricemath_gum::error::Error::InvalidInput { name, .. } = record { let _ = name; } };
        /// ```
        name: &'static str,
        /// What is wrong.
        /// Contract: [Error]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Error#citation] for source, locator and read status, and
        /// [Error#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::error::Error| { if let ricemath_gum::error::Error::InvalidInput { reason, .. } = record { let _ = reason; } };
        /// ```
        reason: &'static str,
    },
    /// The inputs are valid, but the quantity has no finite value there (for example a
    /// result above the largest value of the type, or a correlation matrix that gives a
    /// negative variance).
    /// Contract: [Error]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Error#citation] for source, locator and read status, and
    /// [Error#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::error::Error| matches!(record, ricemath_gum::error::Error::NoValue { .. });
    /// ```
    NoValue {
        /// Why.
        /// Contract: [Error]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Error#citation] for source, locator and read status, and
        /// [Error#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::error::Error| { if let ricemath_gum::error::Error::NoValue { reason, .. } = record { let _ = reason; } };
        /// ```
        reason: &'static str,
    },
    /// An iteration did not meet its stop rule within its step or trial limit.
    /// Contract: [Error]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [Error#citation] for source, locator and read status, and
    /// [Error#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::error::Error| matches!(record, ricemath_gum::error::Error::NoConvergence { .. });
    /// ```
    NoConvergence {
        /// Which iteration.
        /// Contract: [Error]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [Error#citation] for source, locator and read status, and
        /// [Error#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::error::Error| { if let ricemath_gum::error::Error::NoConvergence { reason, .. } = record { let _ = reason; } };
        /// ```
        reason: &'static str,
    },
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput { name, reason } => write!(f, "invalid input {name}: {reason}"),
            Self::NoValue { reason } => write!(f, "no value: {reason}"),
            Self::NoConvergence { reason } => write!(f, "no convergence: {reason}"),
        }
    }
}

impl core::error::Error for Error {}

/// The error of an input that is not valid.
pub(crate) fn invalid(name: &'static str, reason: &'static str) -> Error {
    Error::InvalidInput { name, reason }
}

/// Checks that a slice that gives the number of inputs `n` is not empty.
pub(crate) fn check_not_empty<T>(name: &'static str, s: &[T]) -> Result<(), Error> {
    if s.is_empty() {
        Err(invalid(name, "must hold at least one value"))
    } else {
        Ok(())
    }
}

/// Checks that a slice has the length `len`.
pub(crate) fn check_len<T>(name: &'static str, s: &[T], len: usize) -> Result<(), Error> {
    if s.len() == len {
        Ok(())
    } else {
        Err(invalid(name, "has the wrong length"))
    }
}

/// Checks that each value of a slice is finite.
pub(crate) fn check_all_finite<T: Float>(name: &'static str, s: &[T]) -> Result<(), Error> {
    if s.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(invalid(name, "each value must be finite"))
    }
}

/// Checks that each value of a slice is finite and at least 0.
pub(crate) fn check_all_non_negative<T: Float>(name: &'static str, s: &[T]) -> Result<(), Error> {
    if s.iter().all(|v| v.is_finite() && *v >= T::ZERO) {
        Ok(())
    } else {
        Err(invalid(name, "each value must be finite and at least 0"))
    }
}

/// Returns `v` when it is finite, else [`Error::NoValue`] (a result above the largest value
/// of the type).
pub(crate) fn value<T: Float>(v: T) -> Result<T, Error> {
    if v.is_finite() {
        Ok(v)
    } else {
        Err(Error::NoValue {
            reason: "the result is not a finite value of the type",
        })
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Error, check_all_finite, check_all_non_negative, check_len, check_not_empty, invalid, value,
    };

    #[test]
    fn checks() {
        assert_eq!(check_not_empty("c", &[1.0_f64]), Ok(()));
        assert!(matches!(
            check_not_empty::<f64>("c", &[]),
            Err(Error::InvalidInput { name: "c", .. })
        ));
        assert_eq!(check_len("u", &[1.0_f32, 2.0], 2), Ok(()));
        assert!(check_len("u", &[1.0_f32], 2).is_err());
        assert_eq!(check_all_finite("c", &[-1e300_f64, 0.0]), Ok(()));
        assert!(check_all_finite("c", &[f64::NAN]).is_err());
        assert!(check_all_finite("c", &[f32::INFINITY]).is_err());
        assert_eq!(check_all_non_negative("u", &[0.0_f64, 2.0]), Ok(()));
        assert!(matches!(
            check_all_non_negative("u", &[1.0_f64, -1e-300]),
            Err(Error::InvalidInput { name: "u", .. })
        ));
        assert!(check_all_non_negative("u", &[f32::NAN]).is_err());
        assert_eq!(value(0.5_f64), Ok(0.5));
        assert!(matches!(value(f64::INFINITY), Err(Error::NoValue { .. })));
        assert!(value(f32::NAN).is_err());
        assert_eq!(
            invalid("p", "x"),
            Error::InvalidInput {
                name: "p",
                reason: "x"
            }
        );
    }

    #[cfg(feature = "std")]
    #[test]
    fn errors_display() {
        use std::string::ToString;
        let e = Error::InvalidInput {
            name: "c",
            reason: "x",
        };
        assert_eq!(e.to_string(), "invalid input c: x");
        assert_eq!(Error::NoValue { reason: "r" }.to_string(), "no value: r");
        assert_eq!(
            Error::NoConvergence { reason: "r" }.to_string(),
            "no convergence: r"
        );
        let e: &dyn core::error::Error = &e;
        assert!(e.source().is_none());
    }
}
