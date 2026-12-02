//! Generated contribution replays (O/X) and budget identities (P), for both float types.
#![cfg(test)]
mod common;
use ricemath_gum::budget::{
    contribution_shares, relative_uncertainty_power_model, uncertainty_contributions,
};
use ricemath_gum::{Error, Float, combined_standard_uncertainty};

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
        let arrays: Vec<Vec<T>> = f[2..5]
            .iter()
            .map(|s| numbers(s).into_iter().map(T::from_f64).collect())
            .collect();
        let (c, x, u) = (&arrays[0], &arrays[1], &arrays[2]);
        let mut out = vec![T::ZERO; f[5].parse().unwrap()];
        let result = match f[0] {
            "uncertainty_contributions" => uncertainty_contributions(c, u, &mut out),
            "contribution_shares" => contribution_shares(c, u, &mut out),
            "relative_uncertainty_power_model" => relative_uncertainty_power_model(c, x, u),
            _ => panic!("unknown function"),
        };
        if f[6] == "-" {
            let mut got = vec![result.unwrap().to_f64()];
            if f[0] != "relative_uncertainty_power_model" {
                got.extend(out.iter().map(|v| v.to_f64()));
            }
            let scale = numbers(f[8]);
            let k: f64 = f[9].parse().unwrap();
            for column in [7, 10] {
                let want = numbers(f[column]);
                assert_eq!(got.len(), want.len());
                for ((g, w), s) in got.iter().zip(want).zip(&scale) {
                    assert!(
                        (g - w).abs() <= k * T::EPSILON.to_f64() * s,
                        "{line}: {g} != {w}"
                    );
                }
            }
        } else {
            match result {
                Err(Error::InvalidInput { name, .. }) => {
                    assert_eq!(f[6], format!("InvalidInput:{name}"));
                }
                Err(Error::NoValue { .. }) => assert_eq!(f[6], "NoValue"),
                other => panic!("{line}: unexpected {other:?}"),
            }
        }
        rows += 1;
    }
    assert!(rows >= 45);
}

fn properties<T: Float>() {
    let c = [-T::TWO, T::ONE, T::from_u32(3)];
    let u = [T::ONE, T::ZERO, T::TWO];
    let mut out = [T::ZERO; 3];
    let uc = uncertainty_contributions(&c, &u, &mut out).unwrap();
    let norm = out.iter().fold(T::ZERO, |s, v| s + *v * *v).sqrt();
    assert!((norm - uc).abs() <= T::from_u32(3) * T::EPSILON * uc);
    contribution_shares(&c, &u, &mut out).unwrap();
    let sum = out.iter().fold(T::ZERO, |s, v| s + *v);
    assert!((sum - T::ONE).abs() <= T::from_u32(3) * T::EPSILON);
    let x = [T::TWO, T::from_u32(3), T::from_u32(4)];
    let y = x[0] * x[1] / x[2];
    let derivatives = [y / x[0], y / x[1], -y / x[2]];
    let rel = relative_uncertainty_power_model(&[T::ONE, T::ONE, -T::ONE], &x, &u).unwrap();
    let uc = combined_standard_uncertainty(&derivatives, &u).unwrap();
    assert!((rel * y.abs() - uc).abs() <= T::from_u32(8) * T::EPSILON * uc);
    let report = common::replay::<T, _>("combined_standard_uncertainty", |_, n, a| {
        combined_standard_uncertainty(&a[..n], &a[n..])
    });
    assert!(report.rows > 0);
}

#[test]
fn generated_f64() {
    replay::<f64>(include_str!("data/contributions.tsv"));
    properties::<f64>();
}
#[test]
fn generated_f32() {
    replay::<f32>(include_str!("data/contributions_f32.tsv"));
    properties::<f32>();
}
