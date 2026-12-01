//! Replay and route P checks of the second-order combined standard uncertainty.
#![cfg(test)]
mod common;
#[path = "common/models.rs"]
mod models;

use ricemath_gum::jet::Jet;
use ricemath_gum::second_order::second_order_standard_uncertainty;
use ricemath_gum::{Error, Float};

fn replay_rows<T: Float>() {
    let r = common::replay::<T, _>("second_order_standard_uncertainty", |v, n, a| {
        let model = models::TestModel::from_name(v);
        let mut work = vec![
            Jet {
                coefficients: [T::ZERO; 10],
            };
            n
        ];
        second_order_standard_uncertainty(&model, &a[..n], &a[n..], &mut work)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (15, 3, 6));
}

#[test]
fn replay_both_types() {
    replay_rows::<f64>();
    replay_rows::<f32>();
}

fn route_p<T: Float>() {
    let mut work = [Jet {
        coefficients: [T::ZERO; 10],
    }; 3];
    let linear_x = [T::ONE, T::TWO, T::from_u32(3)];
    let linear_u = [T::from_f64(0.1), T::from_f64(0.2), T::from_f64(0.3)];
    let got = second_order_standard_uncertainty(
        &models::TestModel::Linear,
        &linear_x,
        &linear_u,
        &mut work,
    )
    .unwrap();
    let coefficients = [T::ONE, T::TWO, -T::from_u32(3)];
    let first_order =
        ricemath_gum::combined_standard_uncertainty(&coefficients, &linear_u).unwrap();
    assert!((got - first_order).abs() <= T::from_u32(16) * T::EPSILON * first_order.abs());

    let zeros = [T::ZERO, T::ZERO];
    let product_u = [T::from_f64(0.5), T::TWO];
    let got = second_order_standard_uncertainty(
        &models::TestModel::Product2,
        &zeros,
        &product_u,
        &mut work[..2],
    )
    .unwrap();
    assert!((got - T::ONE).abs() <= T::from_u32(4) * T::EPSILON);

    let point = [T::TWO, -T::from_u32(3)];
    let wide = [T::from_f64(0.1), T::from_f64(0.4)];
    let got = second_order_standard_uncertainty(
        &models::TestModel::Product2,
        &point,
        &wide,
        &mut work[..2],
    )
    .unwrap();
    let floor = T::from_f64((9.0 * 0.01 + 4.0 * 0.16).sqrt());
    assert!(got >= floor);

    let wrong_u = second_order_standard_uncertainty(
        &models::TestModel::Linear,
        &linear_x,
        &linear_u[..2],
        &mut work,
    );
    assert!(matches!(
        wrong_u,
        Err(Error::InvalidInput { name: "u", .. })
    ));

    let negative_input = [-T::ONE, T::TWO, T::ONE];
    let no_value = second_order_standard_uncertainty(
        &models::TestModel::LogRatio,
        &negative_input,
        &linear_u,
        &mut work,
    );
    assert!(matches!(no_value, Err(Error::NoValue { .. })));
}

#[test]
fn route_p_both_types() {
    route_p::<f64>();
    route_p::<f32>();
}
