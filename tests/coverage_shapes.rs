//! Generated O/X rows and properties for symmetric trapezoidal and arcsine coverage.
#![cfg(test)]
mod common;
use ricemath_gum::coverage::{
    coverage_factor_arcsine, coverage_factor_trapezoidal, coverage_probability_trapezoidal,
};
use ricemath_gum::{Error, Float};

fn replay<T: Float>(data: &str) {
    let (mut values, mut errors) = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let a = T::from_f64(f[1].parse().unwrap());
        let b = T::from_f64(f[2].parse().unwrap());
        let result = match f[0] {
            "coverage_factor_trapezoidal" => coverage_factor_trapezoidal(a, b),
            "coverage_probability_trapezoidal" => coverage_probability_trapezoidal(a, b),
            "coverage_factor_arcsine" => coverage_factor_arcsine(a),
            other => panic!("unknown function {other}"),
        };
        if f[3] != "-" {
            errors += 1;
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == f[3]),
                "{line}"
            );
            continue;
        }
        values += 1;
        let o: f64 = f[4].parse().unwrap();
        let x: f64 = f[5].parse().unwrap();
        let scale: f64 = f[6].parse().unwrap();
        let k: f64 = f[7].parse().unwrap();
        let bound = k * T::EPSILON.to_f64() * scale;
        let y = result.unwrap().to_f64();
        assert!((y - o).abs() <= bound, "O: {line}: got {y}");
        assert!((y - x).abs() <= bound, "X: {line}: got {y}");
    }
    assert!(values >= 76 && errors >= 10);
}

#[test]
fn generated_rows_f64() {
    replay::<f64>(include_str!("data/coverage_shapes.tsv"));
}
#[test]
fn generated_rows_f32() {
    replay::<f32>(include_str!("data/coverage_shapes_f32.tsv"));
}

fn properties<T: Float>() {
    for beta in [0.0, 0.1, 0.5, 0.9, 1.0] {
        let b = T::from_f64(beta);
        let u = ((T::ONE + b * b) / T::from_f64(6.0)).sqrt();
        let mut last = T::ZERO;
        let mut last_arc = T::ZERO;
        for p in [1e-12, 0.1, 0.5, 0.6827, 0.9, 0.99, 0.999_999] {
            let p = T::from_f64(p);
            let k = coverage_factor_trapezoidal(p, b).unwrap();
            let arc = coverage_factor_arcsine(p).unwrap();
            let back = coverage_probability_trapezoidal(k, b).unwrap();
            let tol = T::from_f64(32.0) * T::EPSILON;
            assert!((back - p).abs() <= tol * p);
            assert!(k > last && arc > last_arc);
            assert!(k <= T::ONE / u && arc <= T::TWO.sqrt());
            if beta >= 1.0 {
                assert!((k - p * T::from_f64(3.0).sqrt()).abs() <= tol * k);
            }
            last = k;
            last_arc = arc;
        }
    }
}
#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
}

#[test]
fn shared_reference_and_infinite_support() {
    let report = common::replay::<f64, _>("coverage_factor", |_, _, a| {
        ricemath_gum::coverage::coverage_factor(a[0], a[1])
    });
    assert!(report.x_rows > 0);
    assert!((coverage_probability_trapezoidal(f64::INFINITY, 0.5).unwrap() - 1.0).abs() <= 0.0);
}
