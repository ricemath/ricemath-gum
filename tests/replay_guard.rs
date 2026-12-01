//! Proof that the replay helper of `tests/common/` rejects wrong results: a result off by
//! more than the bound of a row, a missing error, a wrong error name, and the textbook sum of
//! squares (it overflows in the hard rows). Each check runs the helper and expects its panic.
#![cfg(test)]

mod common;

use core::panic::AssertUnwindSafe;
use std::panic::catch_unwind;

use ricemath_gum::combine::combined_standard_uncertainty;
use ricemath_gum::{Error, Float};

fn fails<F: FnOnce() -> common::Report>(f: F) -> bool {
    catch_unwind(AssertUnwindSafe(f)).is_err()
}

fn textbook<T: Float>(c: &[T], u: &[T]) -> T {
    let s = c
        .iter()
        .zip(u)
        .fold(T::ZERO, |s, (ci, ui)| s + (*ci * *ui) * (*ci * *ui));
    s.sqrt()
}

#[test]
fn the_correct_function_passes() {
    let r = common::replay::<f64, _>("combined_standard_uncertainty", |_, n, a| {
        combined_standard_uncertainty(&a[..n], &a[n..])
    });
    assert!(r.worst <= 16.0);
}

#[test]
fn a_small_error_fails() {
    assert!(fails(|| common::replay::<f64, _>(
        "combined_standard_uncertainty",
        |_, n, a| combined_standard_uncertainty(&a[..n], &a[n..]).map(|v| v * (1.0 + 1e-13))
    )));
    assert!(fails(|| common::replay::<f32, _>(
        "combined_standard_uncertainty",
        |_, n, a| combined_standard_uncertainty(&a[..n], &a[n..]).map(|v| v * (1.0 + 1e-5))
    )));
}

#[test]
fn a_missing_or_wrong_error_fails() {
    assert!(fails(|| common::replay::<f64, _>(
        "combined_standard_uncertainty",
        |_, n, a| Ok(combined_standard_uncertainty(&a[..n], &a[n..]).unwrap_or(0.0))
    )));
    assert!(fails(|| common::replay::<f64, _>(
        "combined_standard_uncertainty",
        |_, n, a| combined_standard_uncertainty(&a[..n], &a[n..]).map_err(|_| {
            Error::InvalidInput {
                name: "wrong",
                reason: "x",
            }
        })
    )));
}

#[test]
fn the_textbook_form_fails_the_hard_rows() {
    let checked = |c: &[f64], u: &[f64]| {
        combined_standard_uncertainty(c, u)?;
        Ok(textbook(c, u))
    };
    assert!(fails(|| common::replay::<f64, _>(
        "combined_standard_uncertainty",
        |_, n, a| checked(&a[..n], &a[n..])
    )));
}

#[test]
fn a_function_without_rows_fails() {
    assert!(fails(|| common::replay::<f64, _>(
        "no_such_function",
        |_, _, _| Ok(0.0)
    )));
}
