//! Independent O/X fixture replays and scalar/multivariate coverage properties.
#![cfg(test)]
mod common;
use ricemath_gum::summary::{
    mc_coverage_region_factor as region, mc_multivariate_summary as summary, mc_summary,
};
use ricemath_gum::{Error, Float};
fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .filter(|v| *v != "-")
        .map(|v| T::from_f64(v.parse().unwrap()))
        .collect()
}
fn evaluate<T: Float>(f: &[&str]) -> Result<Vec<T>, Error> {
    let m = f[1].parse().unwrap();
    let (y, mut e, mut c) = (numbers::<T>(f[2]), numbers::<T>(f[3]), numbers::<T>(f[4]));
    let original: Vec<_> = y.iter().map(|v| v.to_f64().to_bits()).collect();
    let mut work = vec![T::NAN; f[6].parse().unwrap()];
    let mut got = Vec::new();
    if f[0] == "mc_multivariate_summary" {
        let (mut mean, mut cov) = (e.clone(), c.clone());
        summary(&y, m, &mut mean, &mut cov)?;
        got.extend(mean);
        got.extend(cov);
    }
    if f[7] == "-" || f[0] == "mc_coverage_region_factor" {
        for p in numbers::<T>(f[5]) {
            let result = region(&y, m, &e, &c, p, &mut work);
            if f[7] != "-" {
                check_error(result.unwrap_err(), f[7]);
            } else {
                got.push(result?);
            }
        }
    }
    assert_eq!(
        original,
        y.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>()
    );
    Ok(got)
}
fn check_error(error: Error, expected: &str) {
    match error {
        Error::InvalidInput { name, .. } => assert_eq!(expected, format!("InvalidInput:{name}")),
        Error::NoValue { .. } => assert_eq!(expected, "NoValue"),
        other => panic!("unexpected {other:?}"),
    }
}
fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let grouped: Vec<_> = line.split('\t').collect();
        for case in 0..grouped[1].split('|').count() {
            let f: Vec<_> = grouped
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    if i == 0 {
                        *v
                    } else {
                        v.split('|').nth(case).unwrap()
                    }
                })
                .collect();
            match evaluate::<T>(&f) {
                Err(error) => check_error(error, f[7]),
                Ok(got) if f[7] == "-" => {
                    for column in [8, 11] {
                        let want = numbers::<f64>(f[column]);
                        assert_eq!(got.len(), want.len());
                        for ((g, w), s) in got.iter().zip(want).zip(numbers::<f64>(f[9])) {
                            assert!(
                                (g.to_f64() - w).abs()
                                    <= f[10].parse::<f64>().unwrap() * T::EPSILON.to_f64() * s,
                                "{line}: {g} != {w}"
                            );
                        }
                    }
                }
                Ok(_) => assert_eq!(f[0], "mc_coverage_region_factor"),
            }
            rows += 1;
        }
    }
    assert_eq!(rows, 36);
}
fn properties<T: Float>() {
    let mut y: Vec<_> = (0..40).map(T::from_u32).collect();
    let (mut e, mut c) = ([T::ZERO], [T::ZERO]);
    summary(&y, 1, &mut e, &mut c).unwrap();
    let s = mc_summary(&mut y, T::HALF).unwrap();
    assert!((e[0] - s.mean).abs() <= T::from_u32(16) * T::EPSILON * s.mean.abs());
    assert!(
        (c[0] - s.standard_uncertainty * s.standard_uncertainty).abs()
            <= T::from_u32(16) * T::EPSILON * c[0]
    );
    let v: Vec<_> = y.iter().flat_map(|v| [*v, -*v / T::TWO]).collect();
    let mut previous = [T::ZERO; 2];
    for (p, q) in [(0.1, 4), (0.5, 20), (0.95, 38), (0.999, 40)] {
        for (i, m, values, estimate, covariance) in [
            (0, 1, &y[..], &e[..], &c[..]),
            (
                1,
                2,
                &v[..],
                &[T::ZERO; 2][..],
                &[T::TWO, T::ONE, T::ONE, T::TWO][..],
            ),
        ] {
            let k = region(
                values,
                m,
                estimate,
                covariance,
                T::from_f64(p),
                &mut vec![T::NAN; m * m + 40],
            )
            .unwrap();
            assert!(k >= previous[i]);
            let bound = k * k * (T::ONE + T::from_u32(8) * T::EPSILON);
            let count = values
                .chunks_exact(m)
                .filter(|row| {
                    let d = row[0] - estimate[0];
                    let square = if m == 1 {
                        d * d / c[0]
                    } else {
                        T::from_f64(7.0 / 6.0) * d * d
                    };
                    square <= bound
                })
                .count();
            assert!(count >= q);
            previous[i] = k;
        }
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
