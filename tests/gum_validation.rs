//! GUM validation: exact-decimal and numpy replay (O, X), and interval identities (P).
#![cfg(test)]
use ricemath_gum::summary::gum_validation;
use ricemath_gum::{Error, Float};

fn replay<T: Float>(text: &str) {
    let (mut rows, mut errors) = (0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!((c.len(), c[0]), (8, "gum_validation"), "{line}");
        let a: Vec<&str> = c[2].split(',').collect();
        let t = |i: usize| T::from_f64(a[i].parse().expect("float"));
        let result = gum_validation(t(0), t(1), t(2), t(3), t(4), a[5].parse().expect("digits"));
        if c[3] != "-" {
            assert!(
                matches!(result, Err(Error::InvalidInput { name, .. }) if name == c[3]),
                "{line}"
            );
            errors += 1;
            continue;
        }
        let r = result.expect(line);
        let got = match c[1] {
            "d_low" => r.d_low.to_f64(),
            "d_high" => r.d_high.to_f64(),
            "delta" => r.delta.to_f64(),
            "passed" => f64::from(u8::from(r.passed)),
            other => panic!("unknown field {other}"),
        };
        let num = |i: usize| c[i].parse::<f64>().expect("number");
        // Flag rows have k = 0, which requires equality for both O and X.
        let bound = num(6) * T::EPSILON.to_f64() * num(5);
        for column in [4, 7] {
            assert!((got - num(column)).abs() <= bound, "{line}: got {got:e}");
        }
        rows += 1;
    }
    assert_eq!((rows, errors), (64, 8));
}

fn properties<T: Float>() {
    let t = T::from_f64;
    for digits in 1..=6 {
        let r = gum_validation(t(10.0), t(0.5), t(9.5), t(10.5), t(0.25), digits).expect("exact");
        assert!(r.d_low <= T::ZERO && r.d_high <= T::ZERO && r.passed);
    }
    let r = gum_validation(t(0.0), t(0.0), t(0.0), t(0.0), t(0.001_234), 2).expect("delta");
    assert!((r.delta - t(5e-5)).abs() <= t(4.0) * T::EPSILON * t(5e-5));
    let got = gum_validation(T::MAX, T::MAX, T::ZERO, T::ONE, T::ONE, 1);
    assert!(matches!(got, Err(Error::NoValue { .. })));
}

#[test]
fn replay_and_properties_f64() {
    replay::<f64>(include_str!("data/gum_validation.tsv"));
    properties::<f64>();
}

#[test]
fn replay_and_properties_f32() {
    replay::<f32>(include_str!("data/gum_validation_f32.tsv"));
    properties::<f32>();
}
