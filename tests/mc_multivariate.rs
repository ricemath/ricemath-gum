//! O/X fixture replay and P scalar reduction, monotonicity and containment.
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
fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let columns: Vec<_> = line.split('\t').collect();
        for case in 0..columns[1].split('|').count() {
            let f: Vec<_> = columns
                .iter()
                .map(|v| v.split('|').nth(case).unwrap_or(v))
                .collect();
            let (y, e, c) = (numbers::<T>(f[2]), numbers::<T>(f[3]), numbers::<T>(f[4]));
            let original: Vec<_> = y.iter().map(|v| v.to_f64().to_bits()).collect();
            let result = (|| -> Result<Vec<T>, Error> {
                let m = f[1].parse().unwrap();
                let mut got = Vec::new();
                if f[0] == "mc_multivariate_summary" {
                    let (mut mean, mut cov) = (e.clone(), c.clone());
                    summary(&y, m, &mut mean, &mut cov)?;
                    got.extend(mean);
                    got.extend(cov);
                }
                for p in numbers::<T>(f[5]) {
                    got.push(region(
                        &y,
                        m,
                        &e,
                        &c,
                        p,
                        &mut vec![T::NAN; f[6].parse().unwrap()],
                    )?);
                }
                Ok(got)
            })();
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[7], format!("InvalidInput:{name}"))
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[7], "NoValue"),
                Err(other) => panic!("unexpected {other:?}"),
                Ok(got) => {
                    assert_eq!(f[7], "-");
                    for column in [8, 11] {
                        let want = numbers::<f64>(f[column]);
                        assert_eq!(got.len(), want.len());
                        for ((g, w), s) in got.iter().zip(want).zip(numbers::<f64>(f[9])) {
                            assert!(
                                (g.to_f64() - w).abs()
                                    <= f[10].parse::<f64>().unwrap() * T::EPSILON.to_f64() * s
                            );
                        }
                    }
                }
            }
            assert_eq!(
                original,
                y.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>()
            );
            rows += 1;
        }
    }
    assert_eq!(rows, 39);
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
    let covariance = [T::TWO, T::ONE, T::ONE, T::TWO];
    let mut previous = T::ZERO;
    for (p, q) in [(0.1, 4), (0.5, 20), (0.95, 38), (0.999, 40)] {
        let k = region(
            &v,
            2,
            &[T::ZERO; 2],
            &covariance,
            T::from_f64(p),
            &mut [T::NAN; 44],
        )
        .unwrap();
        assert!(k >= previous);
        // [d, -d/2] C^-1 [d, -d/2]^t = 7 d^2 / 6 for C = [[2,1],[1,2]].
        let bound = k * k * (T::ONE + T::from_u32(8) * T::EPSILON);
        assert!(
            y.iter()
                .filter(|d| T::from_f64(7.0 / 6.0) * **d * **d <= bound)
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
