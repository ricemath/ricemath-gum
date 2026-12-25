//! Generated O/X rows and properties of the conformity-assessment functions.
#![cfg(test)]
mod common;
use ricemath_gum::conformity::{
    Decision, DecisionRule, acceptance_limits, acceptance_limits_guarded, conformity_probability,
    consumer_risk, decision, guard_band_simple, measurement_capability_index,
    nonconformance_probability, producer_risk, test_uncertainty_ratio,
};
use ricemath_gum::{Error, Float};

fn nums<T: Float>(s: &str) -> Vec<T> {
    s.split(' ').map(|v| T::from_f64(v.parse().unwrap())).collect()
}

/// Runs one row; returns the outputs as f64 and the decision letter when the function gives one.
fn run<T: Float>(name: &str, a: &[T]) -> Result<(Vec<f64>, Option<char>), Error> {
    let one = |r: Result<T, Error>| r.map(|v| (vec![v.to_f64()], None));
    let two = |r: Result<(T, T), Error>| r.map(|(x, y)| (vec![x.to_f64(), y.to_f64()], None));
    match name {
        "conformity_probability" => one(conformity_probability(a[0], a[1], a[2], a[3], a[4])),
        "nonconformance_probability" => {
            one(nonconformance_probability(a[0], a[1], a[2], a[3], a[4]))
        }
        "acceptance_limits" => two(acceptance_limits(a[0], a[1], a[2], a[3])),
        "guard_band_simple" => one(guard_band_simple(a[0], a[1])),
        "acceptance_limits_guarded" => two(acceptance_limits_guarded(a[0], a[1], a[2])),
        "decision" => {
            let rule = match a[4].to_f64().to_bits() {
                b if b == 0.0_f64.to_bits() => DecisionRule::SimpleAcceptance,
                b if b == 1.0_f64.to_bits() => DecisionRule::GuardBand(a[5]),
                _ => DecisionRule::MinProbability(a[5]),
            };
            decision(a[0], a[1], a[2], a[3], rule).map(|r| {
                let c = if r.decision == Decision::Accept { 'A' } else { 'R' };
                (vec![r.probability.to_f64()], Some(c))
            })
        }
        "measurement_capability_index" => one(measurement_capability_index(a[0], a[1], a[2])),
        "test_uncertainty_ratio" => one(test_uncertainty_ratio(a[0], a[1], a[2])),
        "consumer_risk" => one(consumer_risk(a[0], a[1], a[2], a[3], a[4], a[5], a[6])),
        "producer_risk" => one(producer_risk(a[0], a[1], a[2], a[3], a[4], a[5], a[6])),
        other => panic!("unknown function {other}"),
    }
}

fn close(got: f64, want: f64, mode: &str, tol: f64) -> bool {
    if got == want {
        return true; // equal infinities
    }
    let bound = if mode == "rel" { tol * want.abs() } else { tol };
    (got - want).abs() <= bound
}

fn replay<T: Float>(data: &str) {
    let (mut values, mut errors) = (0, 0);
    for line in data.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let args = nums::<T>(f[1]);
        let result = run(f[0], &args);
        if f[2] != "-" {
            errors += 1;
            match (f[2], &result) {
                ("NoValue", Err(Error::NoValue { .. })) => {}
                (name, Err(Error::InvalidInput { name: got, .. })) if *got == name => {}
                _ => panic!("{line}: got {result:?}"),
            }
            continue;
        }
        values += 1;
        let (got, letter) = result.unwrap_or_else(|e| panic!("{line}: {e}"));
        let tol: f64 = if T::MANTISSA_DIGITS == 53 { f[6] } else { f[7] }.parse().unwrap();
        let outputs: Vec<&str> = f[3].split(',').collect();
        let (want, offset) = if letter.is_some() {
            assert_eq!(letter, outputs[0].chars().next(), "{line}");
            (&outputs[1..], 0)
        } else {
            (&outputs[..], 0)
        };
        assert_eq!(got.len(), want.len() + offset, "{line}");
        for (g, w) in got.iter().zip(want) {
            let w: f64 = w.parse().unwrap();
            assert!(close(*g, w, f[5], tol), "O: {line}: got {g}");
        }
        if f[4] != "-" {
            for (g, w) in got.iter().zip(f[4].split(',')) {
                assert!(close(*g, w.parse().unwrap(), f[5], tol.max(1e-13)), "X: {line}: got {g}");
            }
        }
    }
    assert!(values >= 60 && errors >= 20, "{values} {errors}");
}

#[test]
fn generated_rows_f64() {
    replay::<f64>(include_str!("data/conformity.tsv"));
}

#[test]
fn generated_rows_f32() {
    replay::<f32>(include_str!("data/conformity.tsv"));
}

#[test]
fn task_check_values() {
    let inf = f64::INFINITY;
    let p = conformity_probability(0.0, 1.0, inf, -2.0, 2.0).unwrap();
    assert!((p - 0.954_499_736_103_641_6).abs() < 1e-14);
    let p = conformity_probability(1.5, 0.5, inf, -2.0, 2.0).unwrap();
    assert!((p - 0.841_344_746_067_263_1).abs() < 1e-14);
    let p = conformity_probability(1.5, 0.5, 4.0, -2.0, 2.0).unwrap();
    assert!((p - 0.811_953_451_946_624_1).abs() < 1e-14);
    let c = consumer_risk(0.0, 1.0, -2.0, 2.0, -1.5, 1.5, 0.5).unwrap();
    assert!((c - 0.002_988_155_243_596_505).abs() < 1e-12);
    let r = producer_risk(0.0, 1.0, -2.0, 2.0, -1.5, 1.5, 0.5).unwrap();
    assert!((r - 0.137_200_386_226_237_93).abs() < 1e-12);
}

#[test]
fn far_outside_keeps_relative_accuracy() {
    let p = conformity_probability(13.4, 1.0, f64::INFINITY, -2.0, 2.0).unwrap();
    let q = nonconformance_probability(13.4, 1.0, f64::INFINITY, -2.0, 2.0).unwrap();
    assert!(p > 1e-31 && p < 1e-29);
    assert!(q <= 1.0 && q > 0.999_999);
}

#[test]
fn risk_property_accepted_mass() {
    // consumer risk + P(in tolerance and accepted) = P(accepted)
    let (y0, u0, um) = (0.3_f64, 1.2_f64, 0.4_f64);
    let (tl, tu, al, au) = (-2.0_f64, 2.0_f64, -1.6_f64, 1.7_f64);
    let s = (u0 * u0 + um * um).sqrt();
    let cdf = |x: f64| ricemath_gum::normal_cdf(x).unwrap();
    let accepted = cdf((au - y0) / s) - cdf((al - y0) / s);
    let consumer = consumer_risk(y0, u0, tl, tu, al, au, um).unwrap();
    let good_accepted = accepted - consumer;
    // producer risk + P(in tolerance and accepted) = P(in tolerance)
    let in_tol = cdf((tu - y0) / u0) - cdf((tl - y0) / u0);
    let producer = producer_risk(y0, u0, tl, tu, al, au, um).unwrap();
    assert!((producer + good_accepted - in_tol).abs() < 1e-12);
    assert!(good_accepted > 0.0 && good_accepted < accepted);
}

#[test]
fn acceptance_limit_is_the_probability_boundary() {
    let (a_lo, a_up) = acceptance_limits(-2.0_f64, 2.0, 0.4, 0.9).unwrap();
    let at = |y: f64| conformity_probability(y, 0.4, f64::INFINITY, -2.0, 2.0).unwrap();
    assert!((at(a_up) - 0.9).abs() < 1e-12 && (at(a_lo) - 0.9).abs() < 1e-12);
    assert!((a_lo + a_up).abs() < 1e-12);
    let (_, one_sided) = acceptance_limits(f64::NEG_INFINITY, 5.0, 1.0, 0.95).unwrap();
    assert!((one_sided - (5.0 - 1.644_853_626_951_472_2)).abs() < 1e-12);
}

#[test]
fn small_dof_is_wider_than_normal() {
    let n = conformity_probability(1.5_f64, 0.5, f64::INFINITY, -2.0, 2.0).unwrap();
    let t = conformity_probability(1.5_f64, 0.5, 4.0, -2.0, 2.0).unwrap();
    assert!(t < n);
    let big = conformity_probability(1.5_f64, 0.5, 1e7, -2.0, 2.0).unwrap();
    assert!((big - n).abs() < 1e-6);
}
