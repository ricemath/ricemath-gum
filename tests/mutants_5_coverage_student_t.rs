//! Boundary regressions for mutants in second_order.rs and student_t.rs (row 5).
#![cfg(test)]

use ricemath_gum::jet::Jet;
use ricemath_gum::second_order::second_order_standard_uncertainty;
use ricemath_gum::{Error, Float, Model, Scalar, student_t_cdf};

/// f(x) = x.
struct Identity;
impl<T: Float> Model<T> for Identity {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        x[0]
    }
}

/// f(x) = x - x^3: at x = 0 the first derivative is 1 and the third is -6.
struct Cubic;
impl<T: Float> Model<T> for Cubic {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        x[0] - x[0] * x[0] * x[0]
    }
}

fn work<T: Float>() -> [Jet<T>; 1] {
    [Jet {
        coefficients: [T::ZERO; 10],
    }]
}

fn zero_total_is_a_value<T: Float>() {
    // u = 0 gives a total variance of exactly 0: the result is 0, not an error.
    let got = second_order_standard_uncertainty(&Identity, &[T::ONE], &[T::ZERO], &mut work::<T>());
    assert_eq!(got.map(|v| v.to_f64().to_bits()), Ok(0.0_f64.to_bits()));
}

fn negative_total_is_named<T: Float>() {
    // At x = 0 with u = 2: first-order term 4, second-order term 16 * f' * f''' < -4.
    let got = second_order_standard_uncertainty(&Cubic, &[T::ZERO], &[T::TWO], &mut work::<T>());
    assert_eq!(
        got,
        Err(Error::NoValue {
            reason: "the second-order variance is negative",
        })
    );
}

#[test]
fn second_order_total_boundaries() {
    zero_total_is_a_value::<f64>();
    zero_total_is_a_value::<f32>();
    negative_total_is_named::<f64>();
    negative_total_is_named::<f32>();
}

fn cdf_at_zero_is_one_half<T: Float>() {
    // The t distribution is symmetric about 0, so F(0) = 1/2 exactly for every nu.
    for nu in [1.0, 2.5, 30.0, 1.0e6] {
        for t in [T::ZERO, -T::ZERO] {
            let p = student_t_cdf(t, T::from_f64(nu)).unwrap();
            assert_eq!(p.to_f64().to_bits(), 0.5_f64.to_bits(), "nu={nu}");
        }
    }
}

#[test]
fn scratch_sweep() {
    use ricemath_gum::{normal_quantile, student_t_quantile};
    let mut h: u64 = 0;
    let mut errs = 0;
    for i in 1..20000_u32 {
        let p = f64::from(i) / 20000.0;
        for v in [normal_quantile(p), normal_quantile(p * 1e-200), student_t_quantile(p, 3.0), student_t_quantile(p, 0.7), student_t_cdf(p * 40.0 - 20.0, 2.5)] {
            match v { Ok(x) => h = h.rotate_left(5) ^ x.to_bits(), Err(_) => errs += 1 }
        }
        let pf = i as f32 / 20000.0;
        for v in [normal_quantile(pf), student_t_quantile(pf, 3.0), student_t_cdf(pf * 40.0 - 20.0, 2.5_f32)] {
            match v { Ok(x) => h = h.rotate_left(5) ^ u64::from(x.to_bits()), Err(_) => errs += 1 }
        }
    }
    println!("SWEEP {h:x} {errs}");
}

#[test]
fn student_t_cdf_at_zero() {
    cdf_at_zero_is_one_half::<f64>();
    cdf_at_zero_is_one_half::<f32>();
}
