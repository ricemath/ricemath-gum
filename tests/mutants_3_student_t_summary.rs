//! Boundary regressions for Student t and Monte Carlo summary mutations.
#![cfg(test)]
mod common;

use ricemath_gum::student_t::{student_t_cdf, student_t_quantile};
use ricemath_gum::summary::{gum_validation, mc_coverage_region_factor, mc_summary, type_a_correlation};
use ricemath_gum::Error;

#[test]
fn exactly_one_constant_observation_series() {
    for (x, y) in [([1.0_f64, 1.0], [1.0, 3.0]), ([1.0, 3.0], [1.0, 1.0])] {
        assert_eq!(type_a_correlation(&x, &y), Err(Error::NoValue {
            reason: "a mean has zero uncertainty",
        }));
    }
}

#[test]
fn decimal_exponents_with_multiple_digits() {
    for (u, expected) in [(1e-12_f64, 5e-14_f64), (1e12, 5e10)] {
        let result = gum_validation(0.0, 0.0, 0.0, 0.0, u, 2).unwrap();
        assert_eq!(result.delta.to_bits(), expected.to_bits());
        assert!(result.passed);
    }
}

#[test]
fn empirical_rank_zero_is_rejected() {
    assert!(matches!(mc_coverage_region_factor(
        &[0.0_f64, 2.0], 1, &[1.0], &[2.0], 0.1, &mut [0.0; 3]
    ), Err(Error::InvalidInput { name: "values", .. })));
}

#[test]
fn smallest_valid_interval_and_equal_upper_rank() {
    let result = mc_summary(&mut [0.0_f64, 1.0, 2.0], 1.0 / 3.0).unwrap();
    assert_eq!(result.symmetric_low.to_bits(), 0.0_f64.to_bits());
    assert_eq!(result.symmetric_high.to_bits(), 1.0_f64.to_bits());
    let result = mc_summary(&mut [0.0_f64, 1.0, 2.0, 3.0], 0.75).unwrap();
    assert_eq!(result.symmetric_high.to_bits(), 3.0_f64.to_bits());
}

#[test]
fn cauchy_quantile_bracket_boundaries() {
    // The Cauchy quartiles are exactly +/-1; the upper endpoint must not be
    // treated as an overflowing bracket when its tail equals the target.
    for (p, expected) in [(0.25_f64, -1.0_f64), (0.75, 1.0)] {
        let actual = student_t_quantile(p, 1.0).unwrap();
        assert!((actual - expected).abs() <= 8.0 * f64::EPSILON);
    }
    assert_eq!(student_t_cdf(0.0_f64, 1.0).unwrap().to_bits(), 0.5_f64.to_bits());
    let r = common::replay::<f64, _>("student_t_quantile", |_, _, a| student_t_quantile(a[0], a[1]));
    assert!(r.rows > 0);
}

#[test]
fn student_oracle_accuracy() {
    for line in include_str!("fixtures/values.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if !matches!(fields.first(), Some(&"student_t_cdf" | &"student_t_quantile"))
            || fields.get(4) != Some(&"-") { continue; }
        let args: Vec<f64> = fields[3].split(',').map(|s| s.parse().unwrap()).collect();
        let expected: f64 = fields[6].parse().unwrap();
        let result = if fields[0] == "student_t_cdf" {
            student_t_cdf(args[0], args[1])
        } else { student_t_quantile(args[0], args[1]) }.unwrap();
        let distance = result.to_bits().abs_diff(expected.to_bits());
        if fields[0] == "student_t_quantile" && distance == 0 { println!("{line}"); }
        assert!((result - expected).abs() <= 256.0 * f64::EPSILON * expected.abs().max(1.0));
    }
}

#[test]
fn quantile_overflow_reports_no_value() {
    assert!(matches!(student_t_quantile(1e-200_f64, 0.5),
        Err(Error::NoValue { reason: "quantile overflows" })));
    assert!(matches!(student_t_quantile(1e-30_f32, 0.5),
        Err(Error::NoValue { reason: "quantile overflows" })));
}
