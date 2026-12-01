//! Multivariate propagation: generated O/X bounds and route P properties.
#![cfg(test)]
use ricemath_gum::combine::{
    combined_standard_uncertainty_covariance, output_correlation, output_covariance,
};
use ricemath_gum::{Error, Float};
fn replay<T: Float>(data: &str) {
    let mut errors = 0;
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let n: usize = fields[1].parse().unwrap();
        let mut args = fields[2].split(',');
        let entry: usize = args.next().unwrap().parse().unwrap();
        let m: usize = args.next().unwrap().parse().unwrap();
        let a: Vec<T> = args.map(|s| T::from_f64(s.parse().unwrap())).collect();
        let mut out = vec![T::ZERO; m * m];
        let result = if fields[0] == "output_covariance" {
            output_covariance(&a[..n], m, &a[n..], &mut out)
        } else {
            output_correlation(&a, m, &mut out)
        };
        if fields[3] != "-" {
            errors += 1;
            match result.unwrap_err() {
                Error::InvalidInput { name, .. } => assert_eq!(name, fields[3], "{line}"),
                Error::NoValue { .. } => assert_eq!(fields[3], "NoValue", "{line}"),
                other => panic!("unexpected {other}: {line}"),
            }
            continue;
        }
        result.unwrap();
        let number = |i: usize| fields[i].parse::<f64>().unwrap();
        let (o, scale, k, x) = (number(4), number(5), number(6), number(7));
        assert!(
            (out[entry].to_f64() - o).abs() <= k * T::EPSILON.to_f64() * scale,
            "{line}: {:?}",
            out[entry]
        );
        assert!((out[entry].to_f64() - x).abs() <= 1e-6 * scale, "X: {line}");
        for i in 0..m {
            for j in 0..m {
                assert_eq!(
                    out[i * m + j].to_f64().to_bits(),
                    out[j * m + i].to_f64().to_bits()
                );
            }
        }
    }
    assert_eq!(errors, 8);
}
#[test]
fn generated_bounds_and_errors() {
    replay::<f64>(include_str!("data/multivariate.tsv"));
    replay::<f32>(include_str!("data/multivariate_f32.tsv"));
}
fn properties<T: Float>() {
    let c = [1.5, -2.0, 0.25, 3.0].map(T::from_f64);
    let v = [4.0, -1.0, -1.0, 9.0].map(T::from_f64);
    let mut out = [T::ZERO; 4];
    output_covariance(&c, 2, &v, &mut out).unwrap();
    for i in 0..2 {
        let uc = combined_standard_uncertainty_covariance(&c[2 * i..2 * i + 2], &v).unwrap();
        assert!((out[3 * i] - uc * uc).abs() <= T::from_f64(8.0) * T::EPSILON * out[3 * i]);
        let mut single = [T::ZERO];
        output_covariance(&c[2 * i..2 * i + 2], 1, &v, &mut single).unwrap();
        assert!((single[0] - uc * uc).abs() <= T::from_f64(8.0) * T::EPSILON * single[0]);
    }
    let mut r = [T::ZERO; 4];
    output_correlation(&out, 2, &mut r).unwrap();
    assert_eq!(r[0].to_f64().to_bits(), 1.0_f64.to_bits());
    assert_eq!(r[3].to_f64().to_bits(), 1.0_f64.to_bits());
    assert!(r.iter().all(|x| x.abs() <= T::ONE));
    assert_eq!(r[1].to_f64().to_bits(), r[2].to_f64().to_bits());
}
#[test]
fn scalar_equivalence_and_correlation() {
    properties::<f64>();
    properties::<f32>();
}
#[test]
fn boundaries_and_validation_order() {
    let mut out = [0.0_f64; 4];
    for (c, m, v, name) in [
        (&[f64::NAN][..], 0, &[][..], "m"),
        (&[1.0][..], 1, &[f64::INFINITY][..], "v"),
        (&[1.0][..], 1, &[1.0][..], "out"),
    ] {
        assert!(
            matches!(output_covariance(c, m, v, &mut out), Err(Error::InvalidInput { name: got, .. }) if got == name)
        );
    }
    for (u, m, name) in [
        (&[][..], 0, "m"),
        (&[1.0][..], usize::MAX, "u_y"),
        (&[1.0, 0.0, 1.0, 1.0][..], 2, "u_y"),
        (&[f64::NAN][..], 1, "u_y"),
        (&[1.0][..], 1, "out"),
    ] {
        assert!(
            matches!(output_correlation(u, m, &mut out), Err(Error::InvalidInput { name: got, .. }) if got == name)
        );
    }
    for result in [
        output_correlation(&[-1.0], 1, &mut out[..1]),
        output_covariance(&[1.0, -1.0], 1, &[1.0, 2.0, 2.0, 1.0], &mut out[..1]),
        output_covariance(&[f64::MAX], 1, &[1.0], &mut out[..1]),
    ] { assert!(matches!(result, Err(Error::NoValue { .. }))); }
    output_covariance(&[1.0, -1.0], 1, &[1.0, 2.0, 2.0, 1.0], &mut out[..1]),
        Err(Error::NoValue { .. })
    ));
    assert!(matches!(
        output_covariance(&[f64::MAX], 1, &[1.0], &mut out[..1]),
        Err(Error::NoValue { .. })
    ));
    output_covariance(&[1.0, -1.0], 1, &[1.0, 1.0, 1.0, 1.0], &mut out[..1]).unwrap();
    assert!(out[0].abs() <= f64::MIN_POSITIVE);
    output_covariance(&[0.0, 0.0], 1, &[1.0, 0.0, 0.0, 1.0], &mut out[..1]).unwrap();
    assert!(out[0].abs() <= f64::MIN_POSITIVE);
    output_covariance(&[1e200], 1, &[1e-200], &mut out[..1]).unwrap();
    assert!((out[0] - 1e200).abs() <= 8.0 * f64::EPSILON * 1e200);
    output_correlation(&[f64::MAX; 4], 2, &mut out).unwrap();
    assert!((out[1] - 1.0).abs() <= 4.0 * f64::EPSILON);
}
