//! Boundary tests for `docs/mutants/13-coverage-student-t.md`: inputs exactly at the limits
//! that the listed mutants move. Expected values come from exact mathematics (symmetry,
//! `p = 1/2`, `t = 0`, a symmetric covariance matrix).
#![cfg(test)]

use ricemath_gum::{
    combined_standard_uncertainty_covariance, normal_quantile, student_t_cdf, student_t_quantile,
};

/// `combine.rs:46`: an off-diagonal pair that differs only below the diagonal is rejected,
/// and an exactly symmetric matrix is accepted.
#[test]
fn covariance_symmetry_is_checked_on_every_pair() {
    let c = [1.0_f64, 1.0, 1.0];
    let ok = [1.0, 0.5, 0.25, 0.5, 1.0, 0.125, 0.25, 0.125, 1.0];
    assert!(combined_standard_uncertainty_covariance(&c, &ok).is_ok());
    let mut bad = ok;
    bad[2 * 3 + 1] = 0.5;
    assert!(combined_standard_uncertainty_covariance(&c, &bad).is_err());
    let mut bad = ok;
    bad[3] = 0.75;
    assert!(combined_standard_uncertainty_covariance(&c, &bad).is_err());
}

/// `student_t.rs:224` and `227`: the cdf is exactly 1/2 at 0 and the two tails add to 1.
#[test]
fn student_t_cdf_symmetry_bits() {
    for nu in [1.0_f64, 2.5, 30.0] {
        assert_eq!(
            student_t_cdf(0.0_f64, nu).unwrap().to_bits(),
            0.5_f64.to_bits()
        );
        let a = student_t_cdf(-1.5_f64, nu).unwrap();
        let b = student_t_cdf(1.5_f64, nu).unwrap();
        assert!((a + b - 1.0).abs() <= 4.0 * f64::EPSILON);
    }
}

/// `normal.rs:125`, `137`, `148` and `student_t.rs:284`, `311`: quantiles are odd about 1/2,
/// and invalid limits return an error.
#[test]
fn quantile_oddness_and_limits() {
    for p in [0.25_f64, 0.125, 1.0e-3] {
        let lo = normal_quantile(p).unwrap();
        let hi = normal_quantile(1.0 - p).unwrap();
        assert!(lo < 0.0 && (lo + hi).abs() <= 8.0 * f64::EPSILON * hi);
        let lo = student_t_quantile(p, 5.0).unwrap();
        let hi = student_t_quantile(1.0 - p, 5.0).unwrap();
        assert!(lo < 0.0 && (lo + hi).abs() <= 8.0 * f64::EPSILON * hi);
    }
    assert!(normal_quantile(0.0_f64).is_err());
    assert!(normal_quantile(1.0_f64).is_err());
    assert!(student_t_quantile(0.0_f64, 3.0).is_err());
    assert!(student_t_quantile(1.0_f64, 3.0).is_err());
}
