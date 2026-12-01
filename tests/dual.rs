//! Dual sensitivities: fixture routes O and X, and exact algebra and model properties (P).
#![cfg(test)]

mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;

use ricemath_gum::dual::{Dual, sensitivity_coefficients};
use ricemath_gum::{Error, Float, Model, Scalar};

fn replay<T: Float>() {
    let r = common::replay::<T, _>("sensitivity_coefficients", |v, _, a| {
        let model = models::TestModel::from_name(v);
        let mut work = vec![Dual::constant(T::ZERO); a.len()];
        let mut c = vec![T::ZERO; a.len()];
        let y = sensitivity_coefficients(&model, a, &mut work, &mut c)?;
        let field = v.rsplit('/').next().unwrap();
        if field == "y" {
            assert_eq!(y.to_f64().to_bits(), model.eval(a).to_f64().to_bits());
            Ok(y)
        } else {
            Ok(c[field[1..].parse::<usize>().unwrap()])
        }
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (109, 3, 77));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}

#[test]
fn replay_f32() {
    replay::<f32>();
}

fn bits<T: Float>(actual: T, expected: T) {
    assert_eq!(actual.to_f64().to_bits(), expected.to_f64().to_bits());
}

fn properties<T: Float>() {
    let k = T::from_f64;
    for (model, x, expected) in [
        (
            models::TestModel::Linear,
            vec![k(1.0), k(2.0), k(3.0)],
            vec![k(1.0), k(2.0), k(-3.0)],
        ),
        (
            models::TestModel::Product2,
            vec![k(2.0), k(-3.0)],
            vec![k(-3.0), k(2.0)],
        ),
    ] {
        let mut work = vec![Dual::constant(T::ZERO); x.len()];
        let mut c = vec![T::ZERO; x.len()];
        let y = sensitivity_coefficients(&model, &x, &mut work, &mut c).unwrap();
        bits(y, model.eval(&x));
        for (&actual, expected) in c.iter().zip(expected) {
            bits(actual, expected);
        }
    }
    let a = Dual {
        value: k(2.0),
        derivative: T::ONE,
    };
    let b = Dual::constant(k(3.0));
    bits((a * b).value, k(6.0));
    bits((a * b).derivative, k(3.0));
    let reciprocal = Dual::constant(T::ONE) / a;
    bits(reciprocal.value, T::HALF);
    bits(reciprocal.derivative, k(-0.25));
    bits((a + b).derivative, T::ONE);
    bits((a - b).derivative, T::ONE);
    bits((-a).derivative, -T::ONE);
    bits(a.value(), k(2.0));
    bits(a.powi(0).value, T::ONE);
    bits(a.powi(0).derivative, T::ZERO);
    bits(a.powi(-2).derivative, k(-0.25));
    let one = Dual {
        value: T::ONE,
        derivative: T::ONE,
    };
    bits(one.powi(i32::MIN).derivative, k(f64::from(i32::MIN)));

    // Seeded random points check the sum and product rules with both active seeds.
    let mut random = rng::SplitMix64::new(42);
    for _ in 0..32 {
        let x = T::from_u32(u32::try_from(random.next() % 64).unwrap()) / k(8.0);
        let y = T::from_u32(u32::try_from(random.next() % 64).unwrap()) / k(4.0);
        let left = Dual {
            value: x,
            derivative: k(2.0),
        };
        let right = Dual {
            value: y,
            derivative: k(-3.0),
        };
        bits((left + right).value, x + y);
        bits((left + right).derivative, -T::ONE);
        bits((left * right).derivative, k(2.0) * y - k(3.0) * x);
    }
}

#[test]
fn algebra_and_coefficients() {
    properties::<f64>();
    properties::<f32>();
}

struct Root;
impl<T: Float> Model<T> for Root {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        x[0].sqrt()
    }
}

fn invalid_inputs<T: Float>() {
    let model = models::TestModel::First;
    let mut work = [Dual::constant(T::ZERO)];
    let mut c = [T::ZERO];
    for x in [&[][..], &[T::NAN], &[T::INFINITY], &[-T::INFINITY]] {
        assert!(matches!(
            sensitivity_coefficients(&model, x, &mut [], &mut []),
            Err(Error::InvalidInput { name: "x", .. })
        ));
    }
    for len in [0, 2] {
        let mut wrong_work = vec![Dual::constant(T::ZERO); len];
        let mut wrong_c = vec![T::ZERO; len];
        assert!(matches!(
            sensitivity_coefficients(&model, &[T::ONE], &mut wrong_work, &mut []),
            Err(Error::InvalidInput { name: "work", .. })
        ));
        assert!(matches!(
            sensitivity_coefficients(&model, &[T::ONE], &mut work, &mut wrong_c),
            Err(Error::InvalidInput { name: "c", .. })
        ));
    }
    assert!(matches!(
        sensitivity_coefficients(&models::TestModel::Square, &[T::MAX], &mut work, &mut c),
        Err(Error::NoValue { .. })
    ));
    // A finite value with an infinite derivative must also be rejected.
    assert!(matches!(
        sensitivity_coefficients(&Root, &[T::ZERO], &mut work, &mut c),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn errors_and_validation_order() {
    invalid_inputs::<f64>();
    invalid_inputs::<f32>();
}
