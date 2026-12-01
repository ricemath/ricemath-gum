//! Tests of the law of propagation of uncertainty of first order (seed): the replay of every
//! fixture row with the routes O and X, and properties of the three functions (route P).
#![cfg(test)]

mod common;

use ricemath_gum::combine::{
    combined_standard_uncertainty, combined_standard_uncertainty_correlated,
    combined_standard_uncertainty_covariance,
};
use ricemath_gum::{Error, Float};

fn counts(r: common::Report) -> (usize, usize, usize) {
    (r.rows, r.error_rows, r.x_rows)
}

fn replay_all<T: Float>() -> [(usize, usize, usize); 3] {
    [
        counts(common::replay::<T, _>(
            "combined_standard_uncertainty",
            |_, n, a| combined_standard_uncertainty(&a[..n], &a[n..]),
        )),
        counts(common::replay::<T, _>(
            "combined_standard_uncertainty_correlated",
            |_, n, a| {
                let u_end = (2 * n).min(a.len());
                combined_standard_uncertainty_correlated(&a[..n], &a[n..u_end], &a[u_end..])
            },
        )),
        counts(common::replay::<T, _>(
            "combined_standard_uncertainty_covariance",
            |_, n, a| combined_standard_uncertainty_covariance(&a[..n], &a[n..]),
        )),
    ]
}

#[test]
fn replay_f64() {
    assert_eq!(replay_all::<f64>(), [(34, 7, 25), (28, 8, 19), (25, 6, 19)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay_all::<f32>(), [(34, 7, 27), (28, 8, 20), (25, 6, 19)]);
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

const C: [f64; 4] = [1.5, -2.0, 0.25, 3.0];
const U: [f64; 4] = [0.1, 0.02, 4.0, 0.5];

/// Route P: the result does not depend on the order of the inputs, and a scale of all
/// coefficients by `s` scales the result by `|s|`.
#[test]
fn order_and_scale() {
    let base = combined_standard_uncertainty(&C, &U).unwrap();
    let rc = [C[3], C[1], C[0], C[2]];
    let ru = [U[3], U[1], U[0], U[2]];
    let swapped = combined_standard_uncertainty(&rc, &ru).unwrap();
    assert!(rel(swapped, base) <= 4.0 * f64::EPSILON);
    let sc: Vec<f64> = C.iter().map(|c| -8.0 * c).collect();
    let scaled = combined_standard_uncertainty(&sc, &U).unwrap();
    assert!(rel(scaled, 8.0 * base) <= 4.0 * f64::EPSILON);
}

/// Route P: the identity correlation matrix gives the uncorrelated result, and the covariance
/// matrix `u_i u_j r_ij` gives the correlated result.
#[test]
fn three_forms_agree() {
    let n = C.len();
    let mut eye = vec![0.0; n * n];
    for i in 0..n {
        eye[i * n + i] = 1.0;
    }
    let base = combined_standard_uncertainty(&C, &U).unwrap();
    let with_eye = combined_standard_uncertainty_correlated(&C, &U, &eye).unwrap();
    assert!(rel(with_eye, base) <= 8.0 * f64::EPSILON);
    let r = [
        1.0, 0.3, -0.2, 0.0, 0.3, 1.0, 0.1, 0.4, -0.2, 0.1, 1.0, -0.5, 0.0, 0.4, -0.5, 1.0,
    ];
    let mut v = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            v[i * n + j] = U[i] * U[j] * r[i * n + j];
        }
    }
    let corr = combined_standard_uncertainty_correlated(&C, &U, &r).unwrap();
    let cov = combined_standard_uncertainty_covariance(&C, &v).unwrap();
    assert!(rel(cov, corr) <= 64.0 * f64::EPSILON, "{cov} {corr}");
}

/// Route P: full positive correlation adds the contributions linearly; a difference of two
/// fully correlated equal contributions is 0.
#[test]
fn full_correlation() {
    let one = [1.0_f64; 4];
    let lin = combined_standard_uncertainty_correlated(&[2.0, 3.0], &[1.0, 1.0], &one).unwrap();
    assert!(rel(lin, 5.0) <= 4.0 * f64::EPSILON);
    let zero = combined_standard_uncertainty_correlated(&[1.0, -1.0], &[0.5, 0.5], &one).unwrap();
    assert!(zero.abs() <= f64::EPSILON);
}

/// Route P: the stable form has no overflow where the textbook sum of squares overflows, and
/// f32 agrees with f64.
#[test]
fn no_overflow_and_f32_agrees() {
    let big = combined_standard_uncertainty(&[1e200_f64, 1e200], &[3.0, 4.0]).unwrap();
    assert!(rel(big, 5e200) <= 4.0 * f64::EPSILON);
    let big32 = combined_standard_uncertainty(&[1e30_f32, 1e30], &[3.0, 4.0]).unwrap();
    assert!(rel(f64::from(big32), 5e30) <= 1e-6);
    let c32: Vec<f32> = C.iter().map(|&c| <f32 as Float>::from_f64(c)).collect();
    let u32v: Vec<f32> = U.iter().map(|&u| <f32 as Float>::from_f64(u)).collect();
    let r32 = combined_standard_uncertainty(&c32, &u32v).unwrap();
    let r64 = combined_standard_uncertainty(&C, &U).unwrap();
    assert!(rel(f64::from(r32), r64) <= 1e-6);
    assert!(matches!(
        combined_standard_uncertainty(&[1.0_f64], &[f64::NAN]),
        Err(Error::InvalidInput { name: "u", .. })
    ));
}
