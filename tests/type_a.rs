//! Type A fixture replays (O/X) and observation identities (P), for both float types.
#![cfg(test)]
mod common;
use ricemath_gum::summary::{type_a_correlation, type_a_covariance_of_means, type_a_evaluation};
use ricemath_gum::{Error, Float};

fn numbers(s: &str) -> Vec<f64> {
    if s == "-" {
        Vec::new()
    } else {
        s.split(',').map(|v| v.parse().unwrap()).collect()
    }
}
fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let x: Vec<T> = numbers(f[2]).into_iter().map(T::from_f64).collect();
        let y: Vec<T> = numbers(f[3]).into_iter().map(T::from_f64).collect();
        let original: Vec<_> = x.iter().map(|v| v.to_f64().to_bits()).collect();
        let result = match f[0] {
            "type_a_evaluation" => type_a_evaluation(&x).map(|s| {
                vec![
                    s.mean,
                    s.standard_deviation,
                    s.standard_uncertainty,
                    s.degrees_of_freedom,
                ]
            }),
            "type_a_covariance_of_means" => type_a_covariance_of_means(&x, &y).map(|v| vec![v]),
            "type_a_correlation" => type_a_correlation(&x, &y).map(|v| vec![v]),
            _ => panic!("unknown function"),
        };
        assert_eq!(
            original,
            x.iter().map(|v| v.to_f64().to_bits()).collect::<Vec<_>>()
        );
        if f[4] == "-" {
            let got = result.unwrap();
            let scales = numbers(f[6]);
            let k: f64 = f[7].parse().unwrap();
            for column in [5, 8] {
                let want = numbers(f[column]);
                assert_eq!(got.len(), want.len());
                for ((g, w), scale) in got.iter().zip(want).zip(&scales) {
                    assert!(
                        (g.to_f64() - w).abs() <= k * T::EPSILON.to_f64() * scale,
                        "{line}: {g} != {w}"
                    );
                }
            }
        } else {
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[4], format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[4], "NoValue"),
                other => panic!("{line}: unexpected {other:?}"),
            }
        }
        rows += 1;
    }
    assert!(rows >= 70);
}
fn properties<T: Float>() {
    let constant = type_a_evaluation(&[T::from_u32(7); 5]).unwrap();
    assert_eq!(
        constant.standard_deviation.to_f64().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        constant.standard_uncertainty.to_f64().to_bits(),
        0.0_f64.to_bits()
    );
    let x = [T::from_u32(3), -T::ONE, T::TWO, T::ZERO, T::ONE];
    let y = x.map(|v| -v);
    for (other, expected) in [(&x, T::ONE), (&y, -T::ONE)] {
        let r = type_a_correlation(&x, other).unwrap();
        assert!((r - expected).abs() <= T::from_u32(8) * T::EPSILON);
        assert!(r.abs() <= T::ONE);
    }
    let report = common::replay::<T, _>("combined_standard_uncertainty", |_, n, a| {
        ricemath_gum::combined_standard_uncertainty(&a[..n], &a[n..])
    });
    assert!(report.rows > 0);
}
#[test]
fn generated_f64() {
    replay::<f64>(include_str!("data/type_a.tsv"));
    properties::<f64>();
}
#[test]
fn generated_f32() {
    replay::<f32>(include_str!("data/type_a_f32.tsv"));
    properties::<f32>();
}
