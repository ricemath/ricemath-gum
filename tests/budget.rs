//! Budget replay (routes O and X) and composition properties (route P), for both types.
#![cfg(test)]

mod common;
#[path = "common/models.rs"]
mod models;

use models::TestModel;
use ricemath_gum::budget::{Budget, uncertainty_budget};
use ricemath_gum::coverage::coverage_factor;
use ricemath_gum::dual::Dual;
use ricemath_gum::{Error, Float};

fn bits<T: Float>(v: T) -> u64 {
    v.to_f64().to_bits()
}

fn replay<T: Float>() {
    let r = common::replay::<T, _>("uncertainty_budget", |variant, n, a| {
        let parts: Vec<_> = variant.split('/').collect();
        let model = TestModel::from_name(parts[0]);
        let nu = &a[2 * n..3 * n];
        let r = (parts[1] == "corr").then(|| &a[3 * n..3 * n + n * n]);
        let p = a[a.len() - 1];
        let mut work = vec![
            Dual {
                value: T::ZERO,
                derivative: T::ZERO
            };
            n
        ];
        let mut c = vec![T::ZERO; n];
        let b = uncertainty_budget(&model, &a[..n], &a[n..2 * n], nu, r, p, &mut work, &mut c)?;
        assert_eq!(
            bits(b.expanded_uncertainty),
            bits(b.coverage_factor * b.combined_standard_uncertainty)
        );
        assert_eq!(
            bits(b.coverage_factor),
            bits(coverage_factor(p, b.effective_degrees_of_freedom).unwrap())
        );
        if nu.iter().all(|v| !v.is_finite()) {
            assert_eq!(
                bits(b.coverage_factor),
                bits(coverage_factor(p, T::INFINITY).unwrap())
            );
        }
        Ok(match parts[2] {
            "y" => b.y,
            "uc" => b.combined_standard_uncertainty,
            "nu_eff" => b.effective_degrees_of_freedom,
            "k" => b.coverage_factor,
            "U" => b.expanded_uncertainty,
            other => panic!("unknown budget field: {other}"),
        })
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (34, 4, 0));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn linear<T: Float>(u: &[T], nu: &[T], r: Option<&[T]>, p: T) -> Result<Budget<T>, Error> {
    let mut work = [Dual {
        value: T::ZERO,
        derivative: T::ZERO,
    }; 3];
    let mut c = [T::ZERO; 3];
    let result = uncertainty_budget(
        &TestModel::Linear,
        &[T::ONE, T::TWO, T::from_u32(3)],
        u,
        nu,
        r,
        p,
        &mut work,
        &mut c,
    );
    for (got, want) in c.iter().zip([T::ONE, T::TWO, -T::from_u32(3)]) {
        assert_eq!(bits(*got), bits(want));
    }
    result
}

fn properties<T: Float>() {
    let p = T::from_f64(0.95);
    let nu = [T::INFINITY; 3];
    let identity = [
        T::ONE,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ONE,
        T::ZERO,
        T::ZERO,
        T::ZERO,
        T::ONE,
    ];
    for u in [
        [T::ONE; 3],
        [T::ZERO; 3],
        [T::from_f64(0.01), T::from_u32(5), T::ZERO],
    ] {
        let independent = linear(&u, &nu, None, p).unwrap();
        let correlated = linear(&u, &nu, Some(&identity), p).unwrap();
        let uc = independent.combined_standard_uncertainty;
        assert!(
            (uc - correlated.combined_standard_uncertainty).abs()
                <= T::from_u32(16) * T::EPSILON * uc
        );
        assert_eq!(
            bits(independent.effective_degrees_of_freedom),
            bits(T::INFINITY)
        );
        assert_eq!(
            bits(correlated.coverage_factor),
            bits(coverage_factor(p, T::INFINITY).unwrap())
        );
    }
    for i in 0..3 {
        let mut finite = nu;
        finite[i] = T::from_u32(10);
        assert!(matches!(
            linear(&[T::ONE; 3], &finite, Some(&identity), p),
            Err(Error::InvalidInput { name: "nu", .. })
        ));
    }
    assert!(matches!(
        linear(&[T::ZERO; 3], &[T::ONE; 3], None, p),
        Err(Error::NoValue { .. })
    ));
    for bad in [T::ZERO, -T::ONE, T::NAN, -T::INFINITY] {
        assert!(matches!(
            linear(&[T::ONE; 3], &[bad; 3], None, p),
            Err(Error::InvalidInput { name: "nu", .. })
        ));
    }
    assert!(matches!(
        linear(&[T::ONE; 3], &nu[..2], None, p),
        Err(Error::InvalidInput { name: "nu", .. })
    ));
    for bad in [T::ZERO, T::ONE, T::NAN, T::INFINITY] {
        assert!(matches!(
            linear(&[T::ONE; 3], &nu, None, bad),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
    assert!(matches!(
        linear(&[-T::ONE; 3], &[T::ZERO; 3], None, T::ZERO),
        Err(Error::InvalidInput { name: "u", .. })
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
