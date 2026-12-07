//! Tests that kill the mutants not caught in `src/jet.rs`, `src/summary.rs` and `src/welch.rs`.
//! See `docs/mutants/6-jet-summary.md`.

use ricemath_gum::{Jet, Scalar};

/// The jet `a + s` (a value `a` with a unit step in direction `s`).
fn seed(a: f64) -> Jet<f64> {
    let mut jet = Jet::<f64>::constant(a);
    jet.coefficients[1] = 1.0;
    jet
}

/// `sqrt(a + s)` = `sqrt(a) + s / (2 sqrt(a)) - s^2 / (8 a^(3/2)) + s^3 / (16 a^(5/2)) + ...`.
/// At `a = 4` every coefficient is an exact binary fraction: `2, 1/4, -1/64, 1/512`.
/// The `s^3` coefficient divides by `2 a`; at `a = 4` the sum `2 + a` is 6, not 8.
#[test]
fn jet_sqrt_third_order_coefficient_is_exact_at_four() {
    let out = seed(4.0).sqrt();
    let c = out.coefficients;
    assert_eq!(c[0].to_bits(), 2.0_f64.to_bits());
    assert_eq!(c[1].to_bits(), 0.25_f64.to_bits());
    assert_eq!(c[3].to_bits(), (-1.0_f64 / 64.0).to_bits());
    assert_eq!(c[6].to_bits(), (1.0_f64 / 512.0).to_bits());
    // No `t` direction: all coefficients with a `t` factor are zero.
    for index in [2, 4, 5, 7, 8, 9] {
        assert_eq!(c[index].to_bits(), 0.0_f64.to_bits(), "index {index}");
    }
}

/// At `a = 1/4`: `sqrt = 1/2`, coefficients `1, -1, 2` for `s, s^2, s^3`
/// (`1 / (16 a^(5/2))` = `1 / (16 / 32)` = 2). Here `2 a = 1/2` and `2 + a = 9/4`.
#[test]
fn jet_sqrt_third_order_coefficient_is_exact_at_one_quarter() {
    let c = seed(0.25).sqrt().coefficients;
    assert_eq!(c[0].to_bits(), 0.5_f64.to_bits());
    assert_eq!(c[1].to_bits(), 1.0_f64.to_bits());
    assert_eq!(c[3].to_bits(), (-1.0_f64).to_bits());
    assert_eq!(c[6].to_bits(), 2.0_f64.to_bits());
}

/// The same identity in `f32`: at `a = 4` the `s^3` coefficient is `1/512`.
#[test]
fn jet_sqrt_third_order_coefficient_f32() {
    let mut jet = Jet::<f32>::constant(4.0);
    jet.coefficients[2] = 1.0;
    let c = jet.sqrt().coefficients;
    assert_eq!(c[0].to_bits(), 2.0_f32.to_bits());
    assert_eq!(c[2].to_bits(), 0.25_f32.to_bits());
    assert_eq!(c[5].to_bits(), (-1.0_f32 / 64.0).to_bits());
    assert_eq!(c[9].to_bits(), (1.0_f32 / 512.0).to_bits());
}
