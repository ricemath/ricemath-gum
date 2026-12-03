//! Coverage solver regressions against independent oracle values and exact identities.
#![cfg(test)]
mod common;

use ricemath_gum::coverage::{coverage_factor, coverage_region_factor};

#[test]
fn strict_oracle_neighborhoods() {
    // The solver is expected to stay within a few representable values of the
    // independently generated oracle, including at large dimensions.
    for line in include_str!("data/coverage_region.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"coverage_region_factor") || fields.get(3) != Some(&"-") {
            continue;
        }
        let p: f64 = fields[1].parse().unwrap();
        let m: u32 = fields[2].parse().unwrap();
        let oracle: f64 = fields[4].parse().unwrap();
        let actual = coverage_region_factor(p, m).unwrap();
        let bound = if m >= 50 { 10 } else { 4 };
        assert!(
            actual.to_bits().abs_diff(oracle.to_bits()) <= bound,
            "{line}: {actual}"
        );
    }
    let report = common::replay::<f64, _>("coverage_factor", |_, _, a| coverage_factor(a[0], a[1]));
    assert!(report.x_rows > 0);
}

#[test]
fn two_output_extreme_probabilities() {
    // For two outputs the squared radius is exponential. This exact identity
    // is independent of the finite gamma sum and the iterative solver.
    for p in [1e-6, 0.25, 0.75, 1.0 - f64::EPSILON] {
        let expected = (-2.0 * (-p).ln_1p()).sqrt();
        let actual = coverage_region_factor(p, 2).unwrap();
        assert!(
            (actual - expected).abs() <= 2e-8 * expected,
            "p={p}: {actual} vs {expected}"
        );
    }
}

#[test]
fn single_output_extreme_probabilities() {
    for p in [1e-6_f64, 0.01, 0.25, 0.75, 1.0 - f64::EPSILON] {
        let expected = coverage_factor(p, f64::INFINITY).unwrap();
        let actual = coverage_region_factor(p, 1).unwrap();
        assert!(
            (actual - expected).abs() <= 1e-8 * expected,
            "p={p}: {actual} vs {expected}"
        );
    }
}

#[test]
fn two_output_rounding_across_the_domain() {
    for numerator in 1..1000 {
        let p = f64::from(numerator) / 1000.0;
        let expected = (-2.0 * (-p).ln_1p()).sqrt();
        let actual = coverage_region_factor(p, 2).unwrap();
        // Allow cancellation of 1-p at the small end, then a few rounding units.
        let bound = 8.0 * f64::EPSILON / p;
        assert!(
            (actual - expected).abs() <= bound * expected,
            "p={p}: {actual} vs {expected}"
        );
    }
}

#[test]
fn two_output_single_precision() {
    for numerator in 1..1000 {
        let p = f32::from(u16::try_from(numerator).unwrap()) / 1000.0;
        let expected = (-2.0 * (-f64::from(p)).ln_1p()).sqrt();
        let actual = f64::from(coverage_region_factor(p, 2).unwrap());
        let bound = 8.0 * f64::from(f32::EPSILON / p);
        assert!(
            (actual - expected).abs() <= bound * expected,
            "p={p}: {actual} vs {expected}"
        );
    }
}
