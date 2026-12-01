//! Tests of the Monte Carlo summary: replay of every `mc_summary` fixture row (routes O
//! and X) and the properties of the sorted values and the coverage intervals (route P).
#![cfg(test)]

mod common;

use ricemath_gum::summary::{McSummary, mc_summary};
use ricemath_gum::{Error, Float};

fn counts(report: common::Report) -> (usize, usize, usize) {
    (report.rows, report.error_rows, report.x_rows)
}

fn field_of<T: Float>(summary: &McSummary<T>, field: &str) -> T {
    match field {
        "mean" => summary.mean,
        "u" => summary.standard_uncertainty,
        "sym_low" => summary.symmetric_low,
        "sym_high" => summary.symmetric_high,
        "short_low" => summary.shortest_low,
        "short_high" => summary.shortest_high,
        _ => panic!("unknown field {field}"),
    }
}

/// Golden set of the module doc: `w = frac((k + 1) * 0.6180339887498949)`, `v = a + b w^3`.
fn golden<T: Float>(m: u32, a: f64, b: f64) -> Vec<T> {
    let mut values = Vec::with_capacity(usize::try_from(m).expect("M fits usize"));
    for k in 0..m {
        let x = f64::from(k + 1) * 0.618_033_988_749_894_9;
        let w = x - x.floor();
        let v = a + b * ((w * w) * w);
        values.push(T::from_f64(v));
    }
    values
}

fn replay_mc<T: Float>(variant: &str, n: usize, args: &[T]) -> Result<T, Error> {
    let (set, field) = variant.split_once('/').expect("variant is set/field");
    let (mut values, p) = if let Some(text) = set.strip_prefix('g') {
        let m: u32 = text.parse().expect("golden count");
        let a = args.get(1).expect("a").to_f64();
        let b = args.get(2).expect("b").to_f64();
        let p = *args.get(3).expect("p");
        (golden(m, a, b), p)
    } else {
        let p = *args.get(n).expect("p");
        (args[..n].to_vec(), p)
    };
    let summary = mc_summary(&mut values, p)?;
    Ok(field_of(&summary, field))
}

fn same_bits<T: Float>(left: T, right: T) -> bool {
    left.to_f64().to_bits() == right.to_f64().to_bits()
}

fn assert_sorted<T: Float>(before: &[T], after: &[T]) {
    let mut expect = before.to_vec();
    expect.sort_by(|left, right| left.partial_cmp(right).expect("finite"));
    assert_eq!(after.len(), expect.len());
    for (got, want) in after.iter().zip(&expect) {
        assert!(same_bits(*got, *want));
    }
}

fn assert_mean_inside<T: Float>(values: &[T], mean: T) {
    let smallest = *values.first().expect("values");
    let largest = *values.last().expect("values");
    assert!(mean >= smallest && mean <= largest);
}

fn route_p_unsorted<T: Float>() {
    let mut values = [
        T::from_f64(3.0),
        T::from_f64(-1.5),
        T::from_f64(4.0),
        T::from_f64(0.25),
        T::from_f64(4.0),
        T::from_f64(-8.0),
        T::from_f64(1.0),
        T::from_f64(2.5),
    ];
    let before = values;
    let summary = mc_summary(&mut values, T::from_f64(0.5)).expect("summary");
    assert_sorted(&before, &values);
    assert_mean_inside(&values, summary.mean);
}

/// Route P for `g2000` with `a = 0`, `b = 1`, `p = 0.95`: sorted, mean inside, shortest not wider.
fn route_p_golden<T: Float>() {
    let mut values = golden::<T>(2000, 0.0, 1.0);
    let before = values.clone();
    let summary = mc_summary(&mut values, T::from_f64(0.95)).expect("g2000");
    assert_sorted(&before, &values);
    assert_mean_inside(&values, summary.mean);
    let symmetric = summary.symmetric_high - summary.symmetric_low;
    let shortest = summary.shortest_high - summary.shortest_low;
    assert!(shortest <= symmetric);
}

fn route_p_constant<T: Float>() {
    let mut values = vec![T::from_f64(2.5); 50];
    let summary = mc_summary(&mut values, T::from_f64(0.95)).expect("constant");
    let two_five = T::from_f64(2.5);
    assert!(same_bits(summary.standard_uncertainty, T::ZERO));
    assert!(same_bits(summary.mean, two_five));
    assert!(same_bits(summary.symmetric_low, two_five));
    assert!(same_bits(summary.symmetric_high, two_five));
    assert!(same_bits(summary.shortest_low, two_five));
    assert!(same_bits(summary.shortest_high, two_five));
}

fn route_p_errors<T: Float>() {
    let mut nan = [T::ONE, T::NAN, T::ONE];
    let err = mc_summary(&mut nan, T::from_f64(0.5)).expect_err("nan");
    assert!(matches!(err, Error::InvalidInput { name: "values", .. }));
    let mut few = [T::from_f64(1.0), T::from_f64(2.0), T::from_f64(3.0)];
    let err = mc_summary(&mut few, T::from_f64(0.95)).expect_err("few");
    assert!(matches!(err, Error::InvalidInput { name: "values", .. }));
}

fn route_p<T: Float>() {
    route_p_unsorted::<T>();
    route_p_golden::<T>();
    route_p_constant::<T>();
    route_p_errors::<T>();
}

#[test]
fn replay_f64() {
    assert_eq!(
        counts(common::replay("mc_summary", replay_mc::<f64>)),
        (64, 4, 0)
    );
}

#[test]
fn replay_f32() {
    assert_eq!(
        counts(common::replay("mc_summary", replay_mc::<f32>)),
        (64, 4, 0)
    );
}

#[test]
fn route_p_f64() {
    route_p::<f64>();
}

#[test]
fn route_p_f32() {
    route_p::<f32>();
}
