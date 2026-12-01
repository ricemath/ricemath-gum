//! Replay and independent properties of third-order jets in both float types.
#![cfg(test)]
mod common;
#[path = "common/models.rs"]
mod models;

use models::TestModel;
use ricemath_gum::jet::{Jet, mixed_derivatives};
use ricemath_gum::{Error, Float, Model, Scalar};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("mixed_derivatives", |v, _, a| {
        let mut parts = v.split('/');
        let model = TestModel::from_name(parts.next().unwrap());
        let i = parts.next().unwrap()[1..].parse().unwrap();
        let j = parts.next().unwrap()[1..].parse().unwrap();
        let mut work = vec![
            Jet {
                coefficients: [T::ZERO; 10]
            };
            a.len()
        ];
        let d = mixed_derivatives(&model, a, i, j, &mut work)?;
        Ok(match parts.next().unwrap() {
            "value" => d.value,
            "d_i" => d.d_i,
            "d_j" => d.d_j,
            "d_ii" => d.d_ii,
            "d_ij" => d.d_ij,
            "d_jj" => d.d_jj,
            "d_iii" => d.d_iii,
            "d_iij" => d.d_iij,
            "d_ijj" => d.d_ijj,
            "d_jjj" => d.d_jjj,
            field => panic!("unknown field {field}"),
        })
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (344, 4, 0));
}

#[test]
fn replay_both_types() {
    replay::<f64>();
    replay::<f32>();
}

fn exact<T: Float>(got: T, want: f64) {
    assert_eq!(got.to_f64().to_bits(), want.to_bits());
}

fn properties<T: Float>() {
    let mut work = [Jet::constant(T::ZERO); 5];
    let x = [T::TWO, T::from_u32(3)];
    let d = mixed_derivatives(&TestModel::Product2, &x, 0, 1, &mut work[..2]).unwrap();
    exact(d.d_i, 3.0);
    exact(d.d_j, 2.0);
    exact(d.d_ij, 1.0);
    for v in [d.d_ii, d.d_jj, d.d_iii, d.d_iij, d.d_ijj, d.d_jjj] {
        exact(v, 0.0);
    }
    let d = mixed_derivatives(
        &TestModel::Square,
        &[T::from_f64(1.5)],
        0,
        0,
        &mut work[..1],
    )
    .unwrap();
    exact(d.d_i, 3.0);
    exact(d.d_ii, 2.0);
    exact(d.d_iii, 0.0);
    let mut a = Jet::constant(T::ONE);
    let mut b = a;
    a.coefficients[1] = T::ONE;
    b.coefficients[2] = T::ONE;
    for (got, want) in (a * b)
        .coefficients
        .into_iter()
        .zip([1., 1., 1., 0., 1., 0., 0., 0., 0., 0.])
    {
        exact(got, want);
    }
    assert!(matches!(
        mixed_derivatives(&TestModel::First, &x[..1], 1, 0, &mut work[..1]),
        Err(Error::InvalidInput { name: "i", .. })
    ));
    for (x, i, j, len, name) in [
        (&[][..], 0, 0, 0, "x"),
        (&x[..], 0, 2, 2, "j"),
        (&x[..], 0, 1, 1, "work"),
    ] {
        assert!(
            matches!(mixed_derivatives(&TestModel::Product2, x, i, j, &mut work[..len]),
            Err(Error::InvalidInput { name: actual, .. }) if actual == name)
        );
    }
    let mut zero = Jet::constant(T::ZERO);
    zero.coefficients[1] = T::ONE;
    for (n, want) in [
        (0, [1., 0., 0., 0.]),
        (1, [0., 1., 0., 0.]),
        (2, [0., 0., 1., 0.]),
        (3, [0., 0., 0., 1.]),
    ] {
        for (idx, expected) in [0, 1, 3, 6].into_iter().zip(want) {
            exact(zero.powi(n).coefficients[idx], expected);
        }
    }
    // Replay the independently supplied model points, also checking route X by central differences.
    let r = common::replay::<T, _>("model_value", |v, _, x| {
        let model = TestModel::from_name(v);
        let mut work = vec![Jet::constant(T::ZERO); x.len()];
        let d = mixed_derivatives(&model, x, 0, 0, &mut work)?;
        let value: T = model.eval(x);
        assert!((d.value - value).abs() <= T::from_u32(8) * T::EPSILON * value.abs());
        let mut plus: Vec<f64> = x.iter().map(|v| v.to_f64()).collect();
        let mut minus = plus.clone();
        let h = 1e-5 * plus[0].abs().max(1.0);
        plus[0] += h;
        minus[0] -= h;
        let estimate: f64 = (model.eval(&plus) - model.eval(&minus)) / (2.0 * h);
        assert!((d.d_i.to_f64() - estimate).abs() <= 1e-3 * (1.0 + estimate.abs()));
        Ok(d.value)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (29, 0, 0));
}

#[test]
fn algebra_and_model_properties() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn mixed_partials_are_symmetric() {
    let x = [100.0_f64, 0.5, 2.0];
    let mut work = [Jet::constant(0.0); 3];
    let a = mixed_derivatives(&TestModel::Decay, &x, 1, 2, &mut work).unwrap();
    let b = mixed_derivatives(&TestModel::Decay, &x, 2, 1, &mut work).unwrap();
    assert!((a.d_iij - b.d_ijj).abs() <= 1e-12 * a.d_iij.abs());
    assert!((a.d_ij - b.d_ij).abs() <= 1e-12 * a.d_ij.abs());
}
