//! Coverage replay (routes O and X) and properties (route P), for both types.
#![cfg(test)]

mod common;

use ricemath_gum::coverage::{coverage_factor, coverage_probability, expanded_uncertainty};
use ricemath_gum::{Error, Float};

fn replay_factor<T: Float>() {
    let r = common::replay::<T, _>("coverage_factor", |_, _, a| coverage_factor(a[0], a[1]));
    assert_eq!((r.rows, r.error_rows, r.x_rows), (127, 7, 120));
}

fn replay_expanded<T: Float>() {
    let r = common::replay::<T, _>("expanded_uncertainty", |_, _, a| {
        expanded_uncertainty(a[0], a[1], a[2])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 5, 24));
}

fn replay_probability<T: Float>() {
    let r = common::replay::<T, _>("coverage_probability", |_, _, a| {
        coverage_probability(a[0], a[1])
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (75, 4, 70));
}

#[test]
fn replay_factor_f64() {
    replay_factor::<f64>();
}

#[test]
fn replay_factor_f32() {
    replay_factor::<f32>();
}

#[test]
fn replay_expanded_f64() {
    replay_expanded::<f64>();
}

#[test]
fn replay_expanded_f32() {
    replay_expanded::<f32>();
}

#[test]
fn replay_probability_f64() {
    replay_probability::<f64>();
}

#[test]
fn replay_probability_f32() {
    replay_probability::<f32>();
}

fn properties<T: Float>(bound: T) {
    for p in [0.9, 0.95, 0.99] {
        let p = T::from_f64(p);
        for nu in [T::TWO, T::from_u32(10), T::INFINITY] {
            let k = coverage_factor(p, nu).unwrap();
            let back = coverage_probability(k, nu).unwrap();
            assert!((back - p).abs() <= bound);
            for u in [T::ZERO, T::from_f64(0.37), T::from_u32(2500)] {
                assert_eq!(
                    expanded_uncertainty(u, p, nu).unwrap().to_f64().to_bits(),
                    (k * u).to_f64().to_bits()
                );
            }
        }
    }
    let p = T::from_f64(0.95);
    let mut previous = T::INFINITY;
    for nu in [1.0, 2.0, 5.0, 10.0, 100.0, f64::INFINITY] {
        let k = coverage_factor(p, T::from_f64(nu)).unwrap();
        assert!(k < previous);
        previous = k;
    }
    let near = coverage_factor(p, T::from_u32(1_000_000)).unwrap();
    assert!((near - previous).abs() <= T::from_f64(3e-6) + bound);
    for nu in [T::from_u32(5), T::INFINITY] {
        assert_eq!(
            coverage_probability(T::INFINITY, nu)
                .unwrap()
                .to_f64()
                .to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            coverage_probability(T::ZERO, nu)
                .unwrap()
                .to_f64()
                .to_bits(),
            0.0_f64.to_bits()
        );
    }
}

#[test]
fn properties_f64() {
    properties::<f64>(1e-12);
}

#[test]
fn properties_f32() {
    properties::<f32>(1e-6);
}

fn invalid_inputs<T: Float>() {
    let p = T::from_f64(0.95);
    for bad in [T::ZERO, -T::ONE, T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        assert!(matches!(
            coverage_factor(bad, T::ZERO),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    for bad in [T::ZERO, -T::ONE, T::NAN, -T::INFINITY] {
        assert!(matches!(
            coverage_factor(p, bad),
            Err(Error::InvalidInput { name: "nu", .. })
        ));
        assert!(matches!(
            coverage_probability(T::INFINITY, bad),
            Err(Error::InvalidInput { name: "nu", .. })
        ));
    }
}

fn invalid_uncertainty_and_factor<T: Float>() {
    let p = T::from_f64(0.95);
    for bad in [-T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        assert!(matches!(
            expanded_uncertainty(bad, T::ZERO, T::ZERO),
            Err(Error::InvalidInput { name: "u_c", .. })
        ));
    }
    for bad in [-T::ONE, T::NAN, -T::INFINITY] {
        assert!(matches!(
            coverage_probability(bad, T::ZERO),
            Err(Error::InvalidInput { name: "k", .. })
        ));
    }
    assert!(matches!(
        expanded_uncertainty(T::ZERO, T::ONE, T::ZERO),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        expanded_uncertainty(T::ZERO, p, T::ZERO),
        Err(Error::InvalidInput { name: "nu", .. })
    ));
    assert!(matches!(
        expanded_uncertainty(T::MAX, p, T::INFINITY),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn validation_both_types() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
    invalid_uncertainty_and_factor::<f64>();
    invalid_uncertainty_and_factor::<f32>();
}
