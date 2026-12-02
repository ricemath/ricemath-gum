//! Type B bounds: independent O/X replays and endpoint/monotonicity properties P.
#![cfg(test)]
mod common;
use ricemath_gum::welch::{
    type_b_arcsine, type_b_curvilinear_trapezoidal, type_b_rectangular, type_b_trapezoidal,
    type_b_triangular,
};
use ricemath_gum::{Error, Float};

fn replay<T: Float>(text: &str) {
    let mut rows = 0;
    for line in text.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<_> = line.split('\t').collect();
        let a = T::from_f64(f[1].parse().unwrap());
        let b = T::from_f64(f[2].parse().unwrap());
        let result = match f[0] {
            "type_b_rectangular" => type_b_rectangular(a),
            "type_b_triangular" => type_b_triangular(a),
            "type_b_arcsine" => type_b_arcsine(a),
            "type_b_trapezoidal" => type_b_trapezoidal(a, b),
            "type_b_curvilinear_trapezoidal" => type_b_curvilinear_trapezoidal(a, b),
            _ => panic!("unknown function"),
        };
        if f[3] == "-" {
            let got = result.unwrap().to_f64();
            let scale: f64 = f[5].parse().unwrap();
            let k: f64 = f[6].parse().unwrap();
            for col in [4, 7] {
                let want: f64 = f[col].parse().unwrap();
                assert!(
                    (got - want).abs() <= k * T::EPSILON.to_f64() * scale,
                    "{line}: {got}"
                );
            }
        } else {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == f[3]),
                "{line}: {result:?}"
            );
        }
        rows += 1;
    }
    assert!(rows >= 60);
}
fn properties<T: Float>() {
    for a in [T::ZERO, T::ONE, T::MAX, T::MIN_POSITIVE] {
        let rect = type_b_rectangular(a).unwrap();
        let tri = type_b_triangular(a).unwrap();
        for (got, want) in [
            (type_b_trapezoidal(a, T::ONE).unwrap(), rect),
            (type_b_trapezoidal(a, T::ZERO).unwrap(), tri),
            (type_b_curvilinear_trapezoidal(a, T::ZERO).unwrap(), rect),
        ] {
            assert!((got - want).abs() <= T::from_u32(16) * T::EPSILON * a);
        }
        let mut previous = (T::ZERO, T::ZERO);
        for ratio in [T::ZERO, T::from_f64(0.1), T::HALF, T::ONE] {
            let next = (
                type_b_trapezoidal(a, ratio).unwrap(),
                type_b_curvilinear_trapezoidal(a, a * ratio).unwrap(),
            );
            assert!(next.0 >= previous.0 && next.1 >= previous.1);
            previous = next;
        }
    }
    assert!(
        common::replay::<T, _>("type_b_degrees_of_freedom", |_, _, a| {
            ricemath_gum::welch::type_b_degrees_of_freedom(a[0])
        })
        .rows
            > 0
    );
}
#[test]
fn generated_f64() {
    replay::<f64>(include_str!("data/type_b.tsv"));
    properties::<f64>();
}
#[test]
fn generated_f32() {
    replay::<f32>(include_str!("data/type_b_f32.tsv"));
    properties::<f32>();
}
