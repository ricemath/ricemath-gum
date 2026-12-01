//! Normal distribution replay (routes O and X) and identities (route P), for both types.
#![cfg(test)]

mod common;

use ricemath_gum::student_t::{student_t_cdf, student_t_quantile};
use ricemath_gum::{Error, Float};

fn replay<T: Float>() -> [(usize, usize, usize); 2] {
    let r = common::replay::<T, _>("student_t_cdf", |_, _, a| student_t_cdf(a[0], a[1]));
    let cdf = (r.rows, r.error_rows, r.x_rows);
    let r = common::replay::<T, _>("student_t_quantile", |_, _, a| {
        student_t_quantile(a[0], a[1])
    });
    [cdf, (r.rows, r.error_rows, r.x_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), [(265, 5, 258), (216, 6, 210)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), [(253, 5, 246), (216, 6, 210)]);
}

fn properties<T: Float>(factor: f64, last: i32) {
    let cdf = |t, nu| {
        student_t_cdf(T::from_f64(t), T::from_f64(nu))
            .unwrap()
            .to_f64()
    };
    for nu in [0.5, 1.0, 3.0, 1e6] {
        assert_eq!(cdf(0.0, nu).to_bits(), 0.5_f64.to_bits());
    }
    for t in [-50.0, -1.0, 0.3, 2.0] {
        let expected = 0.5 + libm::atan(t) / core::f64::consts::PI;
        assert!((cdf(t, 1.0) - expected).abs() <= 1e-13 * factor * expected.abs());
    }
    for t in [-3.0, -0.5, 0.5, 3.0] {
        let expected = 0.5 + t / (2.0 * libm::sqrt(2.0 + t * t));
        assert!((cdf(t, 2.0) - expected).abs() <= 1e-13 * factor * expected.abs());
    }
    for nu in [1.5, 4.0, 30.0] {
        for t in [0.2, 1.5, 7.0] {
            assert!((cdf(t, nu) + cdf(-t, nu) - 1.0).abs() <= 8.0 * T::EPSILON.to_f64());
        }
    }
    for nu in [0.7, 3.0, 25.0] {
        for t in [-40.0, -3.0, -0.25] {
            let p = student_t_cdf(T::from_f64(t), T::from_f64(nu)).unwrap();
            let back = student_t_quantile(p, T::from_f64(nu)).unwrap().to_f64();
            assert!((back - t).abs() <= 1e-11 * factor * t.abs());
        }
        for k in 2..=last {
            let p = T::TWO.powi(-k);
            let a = student_t_quantile(p, T::from_f64(nu)).unwrap();
            let b = student_t_quantile(T::ONE - p, T::from_f64(nu)).unwrap();
            assert_eq!((-a).to_f64().to_bits(), b.to_f64().to_bits());
        }
    }
    let normal = libm::erfc(-1.5 / libm::sqrt(2.0)) / 2.0;
    assert!((cdf(1.5, 1e7) - normal).abs() <= 1e-7 * factor);
    assert!(matches!(
        student_t_cdf(T::ZERO, T::INFINITY),
        Err(Error::InvalidInput { name: "nu", .. })
    ));
    assert!(matches!(
        student_t_quantile(T::HALF, T::INFINITY),
        Err(Error::InvalidInput { name: "nu", .. })
    ));
}
#[test]
fn properties_f64() {
    properties::<f64>(1.0, 30);
}
#[test]
fn properties_f32() {
    properties::<f32>(1e6, 24);
}
