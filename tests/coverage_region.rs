//! Coverage region factor and probability for m outputs: generated O/X rows and route P properties.
#![cfg(test)]
mod common;
use ricemath_gum::coverage::{
    coverage_factor, coverage_region_factor, coverage_region_probability,
};
use ricemath_gum::{Error, Float};

fn replay<T: Float>(data: &str) {
    let eps = T::EPSILON.to_f64();
    let (mut ok, mut errors) = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let arg = T::from_f64(f[1].parse().unwrap());
        let m: u32 = f[2].parse().unwrap();
        let result = match f[0] {
            "coverage_region_factor" => coverage_region_factor(arg, m),
            "coverage_region_probability" => coverage_region_probability(arg, m),
            other => panic!("unknown function {other}"),
        };
        if f[3] != "-" {
            errors += 1;
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => assert_eq!(name, f[3], "{line}"),
                other => panic!("unexpected {other}: {line}"),
            }
            continue;
        }
        ok += 1;
        let (o, scale, k): (f64, f64, f64) = (
            f[4].parse().unwrap(),
            f[6].parse().unwrap(),
            f[7].parse().unwrap(),
        );
        let y = result.unwrap().to_f64();
        assert!((y - o).abs() <= k * eps * scale, "{line}: got {y}");
        let x: f64 = f[5].parse().unwrap();
        assert!(
            (y - x).abs() <= k * eps * scale + (x - o).abs(),
            "X: {line}: got {y}"
        );
    }
    assert!(ok >= 100 && errors >= 8);
}

#[test]
fn generated_rows_f64() {
    replay::<f64>(include_str!("data/coverage_region.tsv"));
}

#[test]
fn generated_rows_f32() {
    replay::<f32>(include_str!("data/coverage_region_f32.tsv"));
}

#[test]
fn m1_equals_normal_factor() {
    // Replay the one-output reference through the shared O/X validation helper.
    let report = common::replay::<f64, _>("coverage_factor", |_, _, a| coverage_factor(a[0], a[1]));
    assert!(report.x_rows > 0);
    for p in [0.5_f64, 0.6827, 0.95, 0.999] {
        let a = coverage_region_factor(p, 1).unwrap();
        let b = coverage_factor(p, f64::INFINITY).unwrap();
        assert!((a - b).abs() <= 1e-12 * b, "p {p}");
    }
}

#[test]
fn m2_closed_form() {
    for p in [0.5_f64, 0.9, 0.99] {
        let a = coverage_region_factor(p, 2).unwrap();
        let b = (-2.0 * (1.0 - p).ln()).sqrt();
        assert!((a - b).abs() <= 1e-12 * b, "p {p}");
    }
}

#[test]
fn factor_and_probability_are_inverse() {
    for m in [1_u32, 2, 3, 7, 10, 50, 100] {
        for p in [0.1_f64, 0.5, 0.9, 0.99] {
            let k = coverage_region_factor(p, m).unwrap();
            let back = coverage_region_probability(k, m).unwrap();
            assert!((back - p).abs() <= 1e-10, "m {m} p {p}");
        }
    }
}

#[test]
fn factor_rises_with_m_and_p() {
    let mut last_row = vec![0.0_f64; 4];
    for m in 1..=20_u32 {
        let mut last = 0.0;
        for (i, p) in [0.5_f64, 0.9, 0.95, 0.99].into_iter().enumerate() {
            let k = coverage_region_factor(p, m).unwrap();
            assert!(k > last && k > last_row[i], "m {m} p {p}");
            last = k;
            last_row[i] = k;
        }
    }
}

#[test]
fn boundaries() {
    assert!(coverage_region_probability(0.0_f64, 3).unwrap().abs() <= 0.0);
    assert!((coverage_region_probability(f64::INFINITY, 3).unwrap() - 1.0).abs() <= 0.0);
    assert!(matches!(
        coverage_region_factor(f64::NAN, 0),
        Err(Error::InvalidInput { name: "p", .. })
    ));
    assert!(matches!(
        coverage_region_probability(-1.0_f64, 0),
        Err(Error::InvalidInput { name: "k", .. })
    ));
}
