//! Exact boundary regressions for the coverage and distribution mutation audit.
#![cfg(test)]
mod common;

use ricemath_gum::{Error, normal_quantile, student_t_cdf, student_t_quantile};

#[test]
fn normal_median_neighbors_have_opposite_signs() {
    // Given the adjacent probabilities on each side of the median, when
    // inverted, then monotonicity and symmetry place their roots around zero.
    for p in [
        f64::from_bits(0.5_f64.to_bits() - 1),
        0.5,
        f64::from_bits(0.5_f64.to_bits() + 1),
    ] {
        let q = normal_quantile(p).unwrap();
        assert!(q.is_finite());
        assert_eq!(q.total_cmp(&0.0), p.total_cmp(&0.5));
    }
    let report = common::replay::<f64, _>("normal_quantile", |_, _, a| normal_quantile(a[0]));
    assert!(report.rows > 0);
}

#[test]
fn student_cauchy_at_unit_radius_has_exact_quartiles() {
    // Given nu = 1, integration of 1/(pi*(1+t*t)) gives F(±1)=1/4,3/4.
    // Here log_ratio is exactly zero, exercising the log-tail branch boundary.
    for (t, expected) in [(-1.0_f64, 0.25_f64), (1.0, 0.75)] {
        assert!((student_t_cdf(t, 1.0).unwrap() - expected).abs() <= f64::EPSILON);
    }
}

#[test]
fn coverage_rank_equal_to_sample_count_reports_the_same_error() {
    // Given four samples and p close enough to one to round the count to four,
    // then no symmetric interval rank exists: r is zero, not a valid index.
    let mut samples = [0.0_f64, 1.0, 2.0, 3.0];
    assert!(matches!(
        ricemath_gum::mc_summary(&mut samples, 0.9375),
        Err(Error::InvalidInput {
            name: "values",
            reason: "too few values for p"
        })
    ));
}

#[test]
fn student_quantile_clamp_distinguishes_representable_and_overflowing_tails() {
    // Given nu = 1/2, these two tails lie on opposite sides of the f32 range.
    assert!(student_t_quantile(1e-10_f32, 0.5).unwrap().is_finite());
    assert!(matches!(
        student_t_quantile(1e-30_f32, 0.5),
        Err(Error::NoValue { .. })
    ));
}
