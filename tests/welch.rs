//! Welch-Satterthwaite and Type B replay checks (routes O and X), and properties (route P).
#![cfg(test)]

mod common;

use ricemath_gum::welch::{effective_degrees_of_freedom, type_b_degrees_of_freedom};
use ricemath_gum::{Error, Float};

fn replay_all<T: Float>() -> [(usize, usize, usize); 2] {
    let r = common::replay::<T, _>("effective_degrees_of_freedom", |_, n, a| {
        let u_end = (2 * n).min(a.len());
        effective_degrees_of_freedom(&a[..n], &a[n..u_end], &a[u_end..])
    });
    let effective = (r.rows, r.error_rows, r.x_rows);
    let r = common::replay::<T, _>("type_b_degrees_of_freedom", |_, _, a| {
        type_b_degrees_of_freedom(a[0])
    });
    [effective, (r.rows, r.error_rows, r.x_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(27, 7, 17), (14, 4, 9)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(27, 7, 19), (14, 4, 9)]);
}

fn close<T: Float>(got: T, want: T, eps: u32) {
    assert!((got - want).abs() <= T::from_u32(eps) * T::EPSILON * want.abs());
}

fn properties<T: Float>() {
    let seven = T::from_u32(7);
    close(
        effective_degrees_of_freedom(&[T::TWO], &[T::HALF], &[seven]).unwrap(),
        seven,
        4,
    );
    let c = [T::ONE, -T::TWO, T::from_u32(3)];
    let u = [T::HALF, T::ONE, T::TWO];
    let nu = [T::from_u32(3), T::from_u32(8), T::from_u32(20)];
    let base = effective_degrees_of_freedom(&c, &u, &nu).unwrap();
    assert!(base >= T::from_u32(3) && base <= T::from_u32(31));
    let scale = T::from_f64(2.0_f64.powi(60));
    let scaled = c.map(|v| v * scale);
    close(
        effective_degrees_of_freedom(&scaled, &u, &nu).unwrap(),
        base,
        16,
    );
    let infinite = effective_degrees_of_freedom(&c, &u, &[T::INFINITY; 3]).unwrap();
    assert_eq!(infinite.to_f64().to_bits(), f64::INFINITY.to_bits());
    let two = type_b_degrees_of_freedom(T::HALF).unwrap();
    assert_eq!(two.to_f64().to_bits(), 2.0_f64.to_bits());
    let infinite = type_b_degrees_of_freedom(T::ZERO).unwrap();
    assert_eq!(infinite.to_f64().to_bits(), f64::INFINITY.to_bits());
    assert!(matches!(
        type_b_degrees_of_freedom(-T::HALF),
        Err(Error::InvalidInput {
            name: "relative_uncertainty",
            ..
        })
    ));
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn scaled_form_avoids_fourth_power_overflow() {
    close(
        effective_degrees_of_freedom(&[1e100_f64; 2], &[1.0; 2], &[3.0; 2]).unwrap(),
        6.0,
        16,
    );
    close(
        effective_degrees_of_freedom(&[1e30_f32; 2], &[1.0; 2], &[3.0; 2]).unwrap(),
        6.0,
        16,
    );
}

#[test]
fn input_checks_precede_arithmetic() {
    assert!(matches!(
        effective_degrees_of_freedom(&[f64::NAN], &[], &[]),
        Err(Error::InvalidInput { name: "c", .. })
    ));
    assert!(matches!(
        effective_degrees_of_freedom(&[f64::MAX], &[-1.0], &[0.0]),
        Err(Error::InvalidInput { name: "u", .. })
    ));
    assert!(matches!(
        effective_degrees_of_freedom(&[0.0_f64], &[0.0], &[f64::NAN]),
        Err(Error::InvalidInput { name: "nu", .. })
    ));
}

/// A one-term effective degree of freedom is the input degree even at subnormal values.
#[test]
fn subnormal_degrees_do_not_overflow_reciprocal() {
    for nu in [f64::from_bits(1), f64::MIN_POSITIVE] {
        let actual = effective_degrees_of_freedom(&[1.0_f64], &[1.0], &[nu]).unwrap();
        assert_eq!(actual.to_bits(), nu.to_bits());
    }
    for nu in [f32::from_bits(1), f32::MIN_POSITIVE] {
        let actual = effective_degrees_of_freedom(&[1.0_f32], &[1.0], &[nu]).unwrap();
        assert_eq!(actual.to_bits(), nu.to_bits());
    }
}
