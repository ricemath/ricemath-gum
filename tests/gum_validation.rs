//! Tests of the validation of a GUM coverage interval by a Monte Carlo result: replay of the
//! rows of `tests/data/gum_validation*.tsv` (routes O and X) and properties (route P).
#![cfg(test)]

use ricemath_gum::summary::{GumValidation, gum_validation};
use ricemath_gum::{Error, Float};

fn call<T: Float>(args: &str) -> Result<GumValidation<T>, Error> {
    let v: Vec<f64> = args.split(',').map(|a| a.parse().expect("arg")).collect();
    let t = |i: usize| T::from_f64(v[i]);
    let digits: u32 = args
        .rsplit(',')
        .next()
        .expect("digits")
        .parse()
        .expect("u32");
    gum_validation(t(0), t(1), t(2), t(3), t(4), digits)
}

/// Columns: function field args error o scale k x. Returns (value rows, error rows).
fn replay<T: Float>(text: &str) -> (usize, usize) {
    let (mut rows, mut errors) = (0, 0);
    for line in text.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!((c.len(), c[0]), (8, "gum_validation"), "{line}");
        let result = call::<T>(c[2]);
        if c[3] != "-" {
            let got = result.expect_err(line);
            assert!(
                matches!(got, Error::InvalidInput { name, .. } if name == c[3]),
                "{line}: {got:?}"
            );
            errors += 1;
            continue;
        }
        let r = result.expect(line);
        let num = |i: usize| c[i].parse::<f64>().expect("number");
        let got = match c[1] {
            "d_low" => r.d_low.to_f64(),
            "d_high" => r.d_high.to_f64(),
            "delta" => r.delta.to_f64(),
            "passed" => f64::from(u8::from(r.passed)),
            other => panic!("unknown field {other}"),
        };
        // A flag row has k = 0, so the bound is equality.
        let bound = num(6) * T::EPSILON.to_f64() * num(5);
        assert!((got - num(4)).abs() <= bound, "{line}: O, got {got:e}");
        assert!((got - num(7)).abs() <= bound, "{line}: X, got {got:e}");
        rows += 1;
    }
    (rows, errors)
}

#[test]
fn replay_f64() {
    let counts = replay::<f64>(include_str!("data/gum_validation.tsv"));
    assert_eq!(counts, (72, 8));
}

#[test]
fn replay_f32() {
    let counts = replay::<f32>(include_str!("data/gum_validation_f32.tsv"));
    assert_eq!(counts, (72, 8));
}

/// Route P: an interval equal to `y -+ U` exactly gives zero differences and passes.
fn route_p_exact<T: Float>() {
    let t = T::from_f64;
    for digits in 1..=6 {
        let r = gum_validation(t(10.0), t(0.5), t(9.5), t(10.5), t(0.25), digits).expect("exact");
        assert!(r.d_low <= T::ZERO && r.d_high <= T::ZERO && r.passed);
    }
}

/// Route P: `u_mc = 0.001234` with 2 digits is `12e-4`, so delta is `5e-5`.
fn route_p_delta<T: Float>() {
    let t = T::from_f64;
    let r = gum_validation(t(0.0), t(0.0), t(0.0), t(0.0), t(0.001_234), 2).expect("delta");
    let want = t(5e-5);
    assert!((r.delta - want).abs() <= t(4.0) * T::EPSILON * want);
}

#[test]
fn route_p_f64() {
    route_p_exact::<f64>();
    route_p_delta::<f64>();
}

#[test]
fn route_p_f32() {
    route_p_exact::<f32>();
    route_p_delta::<f32>();
}

/// Differences that overflow the type give no value.
#[test]
fn overflow_is_no_value() {
    let max = f64::MAX;
    let got = gum_validation(max, max, 0.0, 1.0, 1.0, 1);
    assert!(matches!(got, Err(Error::NoValue { .. })));
}
