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
fn single_precision_oracle_neighborhoods() {
    for line in include_str!("data/coverage_region_f32.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"coverage_region_factor") || fields.get(3) != Some(&"-") {
            continue;
        }
        let p: f32 = fields[1].parse().unwrap();
        let m: u32 = fields[2].parse().unwrap();
        let oracle: f32 = fields[4].parse().unwrap();
        let actual = coverage_region_factor(p, m).unwrap();
        assert!(
            actual.to_bits().abs_diff(oracle.to_bits()) <= 16,
            "{line}: {actual}"
        );
    }
}

#[test]
fn correctly_rounded_twenty_output_reference() {
    // This case has an exactly rounded result, so a tolerance must not hide a
    // change to its last bit. The reference still comes from the O fixture.
    let line = include_str!("data/coverage_region.tsv")
        .lines()
        .find(|line| line.starts_with("coverage_region_factor\t0.6827\t20\t-\t"))
        .unwrap();
    let fields: Vec<_> = line.split('\t').collect();
    let p: f64 = fields[1].parse().unwrap();
    let reference: f64 = fields[4].parse().unwrap();
    assert_eq!(
        coverage_region_factor(p, 20).unwrap().to_bits(),
        reference.to_bits()
    );
}

#[test]
fn correctly_rounded_single_precision_references() {
    let mut checked = 0;
    for line in include_str!("data/coverage_region_f32.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"coverage_region_factor") || fields.get(3) != Some(&"-") {
            continue;
        }
        let p: f32 = fields[1].parse().unwrap();
        let m: u32 = fields[2].parse().unwrap();
        let exact_case = match m {
            1 => [0.5_f32.to_bits(), 0.6827_f32.to_bits()].contains(&p.to_bits()),
            5 => p.to_bits() == 0.5_f32.to_bits(),
            10 => p.to_bits() == 0.6827_f32.to_bits(),
            100 => p.to_bits() == 0.99_f32.to_bits(),
            _ => false,
        };
        if exact_case {
            let reference: f32 = fields[4].parse().unwrap();
            assert_eq!(
                coverage_region_factor(p, m).unwrap().to_bits(),
                reference.to_bits(),
                "{line}"
            );
            checked += 1;
        }
    }
    assert_eq!(checked, 5);
}

#[test]
fn exponential_probability_bounds_the_radius() {
    // For two outputs, these probabilities are already covered by radii 1
    // and 1/2. Check the upper bound even though an exact-residual baseline
    // defect can underestimate the second radius.
    for radius in [1.0_f64, 0.5] {
        let p = 1.0 - libm::exp(-radius * radius / 2.0);
        assert!(coverage_region_factor(p, 2).unwrap() <= radius);
    }
}

#[test]
fn one_output_normal_identity_preserves_bits() {
    // The independent normal inverse agrees exactly here; the fixture replay
    // above validates that reference algorithm separately from the region solver.
    for p in [36.0_f64 / 1024.0, 32_898.0 / 65_536.0] {
        assert_eq!(
            coverage_region_factor(p, 1).unwrap().to_bits(),
            coverage_factor(p, f64::INFINITY).unwrap().to_bits()
        );
    }
}
