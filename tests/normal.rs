//! Normal distribution replay (routes O and X) and identities (route P), for both types.
#![cfg(test)]

mod common;

use ricemath_gum::normal::{normal_cdf, normal_quantile};
use ricemath_gum::{Error, Float};

fn replay<T: Float>() -> [(usize, usize, usize); 2] {
    let r = common::replay::<T, _>("normal_cdf", |_, _, a| normal_cdf(a[0]));
    let cdf = (r.rows, r.error_rows, r.x_rows);
    let r = common::replay::<T, _>("normal_quantile", |_, _, a| normal_quantile(a[0]));
    [cdf, (r.rows, r.error_rows, r.x_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), [(24, 1, 21), (31, 5, 26)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), [(22, 1, 19), (28, 5, 23)]);
}

fn identities<T: Float>(last_k: i32) {
    assert_eq!(
        normal_cdf(T::ZERO).unwrap().to_f64().to_bits(),
        0.5_f64.to_bits()
    );
    assert_eq!(
        normal_quantile(T::HALF).unwrap().to_f64().to_bits(),
        0.0_f64.to_bits()
    );
    for z in [0.1, 1.0, 3.0, 6.0] {
        let z = T::from_f64(z);
        let sum = normal_cdf(z).unwrap() + normal_cdf(-z).unwrap();
        assert!((sum - T::ONE).abs() <= T::from_u32(4) * T::EPSILON);
    }
    for k in 2..=last_k {
        let p = T::TWO.powi(-k);
        let upper = normal_quantile(T::ONE - p).unwrap();
        let lower = -normal_quantile(p).unwrap();
        assert_eq!(upper.to_f64().to_bits(), lower.to_f64().to_bits());
    }
    assert_eq!(
        normal_cdf(-T::INFINITY).unwrap().to_f64().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        normal_cdf(T::INFINITY).unwrap().to_f64().to_bits(),
        1.0_f64.to_bits()
    );
    assert!(matches!(
        normal_cdf(T::NAN),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    for p in [T::ZERO, T::ONE, -T::ONE, T::NAN, T::INFINITY, -T::INFINITY] {
        assert!(matches!(
            normal_quantile(p),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
}

#[test]
fn properties_f64() {
    identities::<f64>(40);
    for z in [-30.0_f64, -8.0, -2.0, -0.5] {
        let back = normal_quantile(normal_cdf(z).unwrap()).unwrap();
        assert!((back - z).abs() <= 1e-12 * z.abs());
    }
    assert!(normal_cdf(-37.0_f64).unwrap() > 0.0);
}

#[test]
fn properties_f32() {
    identities::<f32>(20);
    for z in [-8.0_f32, -2.0, -0.5] {
        let back = normal_quantile(normal_cdf(z).unwrap()).unwrap();
        assert!((back - z).abs() <= 1e-5 * z.abs());
    }
}

fn monotonic<T: Float>() {
    let mut previous_cdf = T::ZERO;
    let mut previous_quantile = -T::INFINITY;
    for i in 1..100_u32 {
        let p = T::from_u32(i) / T::from_u32(100);
        let z = T::from_u32(i) / T::from_u32(5) - T::from_u32(10);
        let cdf = normal_cdf(z).unwrap();
        let quantile = normal_quantile(p).unwrap();
        assert!(cdf >= previous_cdf);
        assert!(quantile > previous_quantile);
        previous_cdf = cdf;
        previous_quantile = quantile;
    }
}

#[test]
fn monotonic_both_types() {
    monotonic::<f64>();
    monotonic::<f32>();
}
