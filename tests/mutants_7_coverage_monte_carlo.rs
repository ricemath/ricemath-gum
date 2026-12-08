//! Checks of the reachability facts behind the equivalent mutants of
//! `docs/mutants/7-coverage-monte-carlo.md`: the bracket of `coverage_region_factor` ends after a
//! few doublings for every valid `p` and `m`, so its doubling limit is never reached.
#![cfg(test)]
mod common;

use ricemath_gum::coverage::{
    coverage_factor, coverage_region_factor, coverage_region_probability,
};

#[test]
fn coverage_factor_fixture_rows_still_replay() {
    // The one-output factor shares the module of the region solver; replay its oracle rows.
    let report = common::replay::<f64, _>("coverage_factor", |_, _, a| coverage_factor(a[0], a[1]));
    assert!(report.rows > 0);
}

#[test]
fn region_probability_at_radius_64_rounds_to_one() {
    // At k = 64 the tail is below half an ulp of one for every m, in f64 and in f32, so a bracket
    // that starts at hi = 1 stops by hi = 64 (six doublings) for every q = 1 - p > 0.
    for m in 1..=100_u32 {
        let p64 = coverage_region_probability(64.0_f64, m).unwrap();
        assert_eq!(p64.to_bits(), 1.0_f64.to_bits(), "f64 m = {m}");
        let p32 = coverage_region_probability(64.0_f32, m).unwrap();
        assert_eq!(p32.to_bits(), 1.0_f32.to_bits(), "f32 m = {m}");
    }
}

#[test]
fn region_factor_at_largest_probability_below_one_is_finite_and_bracketed() {
    // The largest p below one gives the smallest q, so the longest bracket search.
    let p64 = f64::from_bits(1.0_f64.to_bits() - 1);
    let p32 = f32::from_bits(1.0_f32.to_bits() - 1);
    for m in [1_u32, 2, 3, 50, 99, 100] {
        let k64 = coverage_region_factor(p64, m).unwrap();
        assert!(
            k64.is_finite() && k64 > 0.0 && k64 <= 64.0,
            "f64 m = {m}: {k64}"
        );
        let k32 = coverage_region_factor(p32, m).unwrap();
        assert!(
            k32.is_finite() && k32 > 0.0 && k32 <= 64.0,
            "f32 m = {m}: {k32}"
        );
    }
}
