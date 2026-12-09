//! Boundary tests for the facts that make the mutants of
//! `docs/mutants/10-coverage-student-t.md` equivalent. Each test uses an input exactly at
//! the boundary that a mutated comparison would move, and an expected value from exact
//! mathematics (symmetry, `t = 0`, `p = 1/2`, the limits of `m`).
#![cfg(test)]

use ricemath_gum::coverage::coverage_region_factor;
use ricemath_gum::{normal_quantile, student_t_cdf, student_t_quantile};

/// `student_t.rs:227` (`t > 0`): at `t = +0` and `t = -0` the result is exactly 1/2.
#[test]
fn student_t_cdf_at_signed_zero_is_exactly_one_half() {
    for nu in [0.5_f64, 1.0, 3.0, 1.0e6] {
        for t in [0.0_f64, -0.0] {
            assert_eq!(student_t_cdf(t, nu).unwrap().to_bits(), 0.5_f64.to_bits());
        }
    }
    for nu in [0.5_f32, 1.0, 3.0, 1.0e6] {
        for t in [0.0_f32, -0.0] {
            assert_eq!(student_t_cdf(t, nu).unwrap().to_bits(), 0.5_f32.to_bits());
        }
    }
}

/// `student_t.rs:224` (`t < 0` for infinite `t`): the limits are exactly 0 and 1.
#[test]
fn student_t_cdf_at_infinity_is_exactly_zero_or_one() {
    for nu in [0.5_f64, 4.0] {
        let low = student_t_cdf(f64::NEG_INFINITY, nu).unwrap();
        let high = student_t_cdf(f64::INFINITY, nu).unwrap();
        assert_eq!(low.to_bits(), 0.0_f64.to_bits());
        assert_eq!(high.to_bits(), 1.0_f64.to_bits());
    }
}

/// `normal.rs:125` and `student_t.rs:311`: `p = 1/2` returns exactly 0, and the quantile
/// is odd about `p = 1/2` (`p = 1/4` and `3/4` are exact in both types).
#[test]
fn quantiles_at_and_around_one_half() {
    let zero = normal_quantile(0.5_f64).unwrap();
    assert_eq!(zero.to_bits(), 0.0_f64.to_bits());
    let zero = normal_quantile(0.5_f32).unwrap();
    assert_eq!(zero.to_bits(), 0.0_f32.to_bits());
    let zero = student_t_quantile(0.5_f64, 3.0).unwrap();
    assert_eq!(zero.to_bits(), 0.0_f64.to_bits());
    let low = normal_quantile(0.25_f64).unwrap();
    let high = normal_quantile(0.75_f64).unwrap();
    assert!(low < 0.0);
    assert_eq!((-low).to_bits(), high.to_bits());
    let low = student_t_quantile(0.25_f64, 3.0).unwrap();
    let high = student_t_quantile(0.75_f64, 3.0).unwrap();
    assert!(low < 0.0);
    assert_eq!((-low).to_bits(), high.to_bits());
}

/// `student_t.rs:284`: the bracket reaches the largest value of the type and reports
/// `NoValue` instead of running on. For `nu = 1/2` the tail falls like `t^(-1/2)`, and
/// `p = 1e-10` gives `|t|` near `1e19`, so `p = 1e-30` gives `|t|` near `1e59`, above `f32::MAX`.
#[test]
fn student_t_quantile_bracket_stops_at_type_max() {
    let near = student_t_quantile(1.0e-10_f32, 0.5).unwrap();
    assert!(near.is_finite() && near < -1.0e18);
    let result = student_t_quantile(1.0e-30_f32, 0.5);
    assert!(
        matches!(result, Err(ricemath_gum::Error::NoValue { .. })),
        "{result:?}"
    );
}

/// `coverage.rs:471`, `472` and `495`: at both limits of `m` (1 and 100) and at a
/// probability near 1 the bracket loop stops and the factor is finite and below 64.
#[test]
fn coverage_region_factor_at_the_limits_of_m() {
    for m in [1_u32, 2, 3, 99, 100] {
        for p in [0.5_f64, 0.95, 1.0 - 1.0e-12] {
            let k = coverage_region_factor(p, m).unwrap();
            let ok = k.is_finite() && k > 0.0 && k < 64.0;
            assert!(ok, "m = {m}, p = {p}: {k}");
        }
    }
    // For m = 1 the region is the interval |z| <= k, so k is the normal quantile of 3/4
    // at p = 1/2 (exact mathematics); allow a few ulps for the two different methods.
    let k = coverage_region_factor(0.5_f64, 1).unwrap();
    let z = normal_quantile(0.75_f64).unwrap();
    let bound = 8.0 * f64::EPSILON * z;
    assert!((k - z).abs() <= bound, "k = {k}, z = {z}");
}
