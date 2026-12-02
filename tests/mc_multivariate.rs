//! Independent Monte Carlo multivariate oracle replays and coverage properties.
#![cfg(test)]
mod common;
use ricemath_gum::summary::{mc_coverage_region_factor, mc_multivariate_summary, mc_summary};
use ricemath_gum::{Error, Float};

fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .filter(|v| *v != "-")
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let m: usize = f[1].parse().unwrap();
        let (y, mut e, mut c) = (numbers::<T>(f[2]), numbers::<T>(f[3]), numbers::<T>(f[4]));
        let original: Vec<_> = y.iter().map(|v| v.to_f64().to_bits()).collect();
        let mut work = vec![T::NAN; f[6].parse().unwrap()];
        let mut got = Vec::new();
        let result = if f[7] == "-" {
            let (mut mean, mut cov) = (vec![T::ZERO; m], vec![T::ZERO; m * m]);
            mc_multivariate_summary(&y, m, &mut mean, &mut cov).unwrap();
            got.extend(mean);
            got.extend(cov);
            for p in numbers::<T>(f[5]) {
                got.push(mc_coverage_region_factor(&y, m, &e, &c, p, &mut work).unwrap());
            }
            Ok(())
        } else if f[0] == "mc_multivariate_summary" {
            mc_multivariate_summary(&y, m, &mut e, &mut c)
        } else {
            for p in numbers::<T>(f[5]) {
                let error = mc_coverage_region_factor(&y, m, &e, &c, p, &mut work).unwrap_err();
                match error {
                    Error::InvalidInput { name, .. } => {
                        assert_eq!(f[7], format!("InvalidInput:{name}"));
                    }
                    Error::NoValue { .. } => assert_eq!(f[7], "NoValue"),
                    other => panic!("unexpected {other:?}"),
                }
            }
            rows += 1;
            continue;
        };
        if f[7] == "-" {
            for column in [8, 11] {
                let want = numbers::<f64>(f[column]);
                let scale = numbers::<f64>(f[9]);
                assert_eq!(got.len(), want.len());
                for ((g, w), s) in got.iter().zip(want).zip(scale) {
                    assert!(
                        (g.to_f64() - w).abs()
                            <= f[10].parse::<f64>().unwrap() * T::EPSILON.to_f64() * s,
                        "{line}: {g} != {w}"
                    );
                }
            }
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if f[7] == format!("InvalidInput:{name}"))
            );
        }
        assert_eq!(
            original,
            y.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>()
        );
        rows += 1;
    }
    assert_eq!(rows, 36);
}
fn properties<T: Float>() {
    let mut y: Vec<_> = (0..40).map(T::from_u32).collect();
    let (mut e, mut c) = ([T::ZERO], [T::ZERO]);
    mc_multivariate_summary(&y, 1, &mut e, &mut c).unwrap();
    let s = mc_summary(&mut y, T::HALF).unwrap();
    assert!((e[0] - s.mean).abs() <= T::from_u32(16) * T::EPSILON * s.mean.abs());
    assert!(
        (c[0] - s.standard_uncertainty * s.standard_uncertainty).abs()
            <= T::from_u32(16) * T::EPSILON * c[0]
    );
    let mut previous = T::ZERO;
    for (p, q) in [(0.1, 4), (0.5, 20), (0.95, 38), (0.999, 40)] {
        let k =
            mc_coverage_region_factor(&y, 1, &e, &c, T::from_f64(p), &mut [T::NAN; 41]).unwrap();
        assert!(k >= previous);
        let bound = k * k * (T::ONE + T::from_u32(8) * T::EPSILON);
        assert!(
            y.iter()
                .filter(|v| (**v - e[0]) * (**v - e[0]) / c[0] <= bound)
                .count()
                >= q
        );
        previous = k;
    }
    assert!(
        common::replay::<T, _>("combined_standard_uncertainty", |_, n, a| {
            ricemath_gum::combined_standard_uncertainty(&a[..n], &a[n..])
        })
        .rows
            > 0
    );
}
#[test]
fn generated_f64() {
    replay::<f64>(include_str!("data/mc_multivariate.tsv"));
    properties::<f64>();
}
#[test]
fn generated_f32() {
    replay::<f32>(include_str!("data/mc_multivariate_f32.tsv"));
    properties::<f32>();
}
