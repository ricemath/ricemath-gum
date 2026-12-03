//! Exact boundaries and observable work counts for Monte Carlo mutation regressions.
#![cfg(test)]
mod common;
use core::cell::Cell;
use ricemath_gum::monte_carlo::{
    monte_carlo_adaptive, monte_carlo_fixed, monte_carlo_fixed_correlated,
};
use ricemath_gum::{Distribution, Error, Model, RandomSource, Scalar};

struct Counted {
    calls: Cell<usize>,
    shift: f64,
}
impl Model<f64> for Counted {
    fn eval<S: Scalar<f64>>(&self, _: &[S]) -> S {
        let call = self.calls.get();
        self.calls.set(call + 1);
        // Alternating values give every full batch the same nonzero uncertainty.
        let base = if call % 2 == 0 { -1.0 } else { 1.0 };
        let shift = if call < 10_000 { 0.0 } else { self.shift };
        S::constant(base + shift)
    }
}
struct Bits;
impl RandomSource for Bits {
    fn next_u64(&mut self) -> u64 {
        1_u64 << 63
    }
}
const INPUT: [Distribution<f64>; 1] = [Distribution::Rectangular {
    lower: 0.0,
    upper: 1.0,
}];
fn model(shift: f64) -> Counted {
    Counted {
        calls: Cell::new(0),
        shift,
    }
}

#[test]
fn invalid_probabilities_fail_before_evaluating_model() {
    for p in [
        f64::NAN,
        f64::NEG_INFINITY,
        f64::INFINITY,
        -1.0,
        0.0,
        1.0,
        2.0,
    ] {
        let m = model(0.0);
        let result = monte_carlo_fixed(&m, &INPUT, &mut Bits, p, &mut [0.0], &mut [0.0; 100]);
        assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
        assert_eq!(m.calls.get(), 0);
        let result = monte_carlo_fixed_correlated(
            &m,
            &[0.0],
            &[1.0],
            &mut Bits,
            p,
            &mut [0.0; 3],
            &mut [0.0; 100],
        );
        assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
        assert_eq!(m.calls.get(), 0);
    }
}

#[test]
fn correlated_zero_variance_and_work_boundary() {
    for length in [14, 15, 16] {
        let m = model(0.0);
        let mut work = vec![0.0; length];
        let result = monte_carlo_fixed_correlated(
            &m,
            &[0.0; 3],
            &[0.0; 9],
            &mut Bits,
            0.5,
            &mut work,
            &mut [0.0; 100],
        );
        if length < 15 {
            assert!(matches!(
                result,
                Err(Error::InvalidInput {
                    name: "work",
                    reason: "must hold n * n + 2 n values"
                })
            ));
            assert_eq!(m.calls.get(), 0);
        } else {
            result.unwrap();
            assert_eq!(m.calls.get(), 100);
        }
    }
}

#[test]
fn adaptive_batch_size_and_capacity_boundaries() {
    for (p, capacity, calls, success) in [
        (0.99, 20_000, 20_000, true),
        (0.996_093_75, 60_000, 60_000, true),
        (0.992_187_5, 20_000, 20_000, false),
        (0.992_187_5, 19_999, 0, false),
    ] {
        let m = model(0.0);
        let result = monte_carlo_adaptive(
            &m,
            &INPUT,
            &mut Bits,
            p,
            1,
            &mut [0.0],
            &mut vec![0.0; capacity],
        );
        assert_eq!(m.calls.get(), calls, "p={p}, capacity={capacity}");
        if success {
            let result = result.unwrap();
            assert_eq!((result.trials, result.batches), (calls, 2));
            assert_eq!(result.numerical_tolerance.to_bits(), 0.5_f64.to_bits());
        } else {
            assert!(matches!(result, Err(Error::NoConvergence { .. })));
        }
    }
}

#[test]
fn adaptive_rejects_unstable_batch_means() {
    // Two batch means differ by 9/16: their twice-standard-error is 9/16 > delta=1/2.
    // Dividing the Welford sum by (h+1)h or (h/(1))h would incorrectly accept them.
    let m = model(0.5625);
    let result = monte_carlo_adaptive(
        &m,
        &INPUT,
        &mut Bits,
        0.5,
        1,
        &mut [0.0],
        &mut vec![0.0; 20_000],
    );
    assert!(matches!(result, Err(Error::NoConvergence { .. })));
    assert_eq!(m.calls.get(), 20_000);
}

#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;
impl RandomSource for rng::SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}
#[test]
fn fixed_fixture_references() {
    let cache = core::cell::RefCell::new(std::collections::HashMap::new());
    let report = common::replay::<f64, _>("monte_carlo_fixed", |variant, n, args| {
        let parts: Vec<_> = variant.split('/').collect();
        let key = format!("{}:{args:?}", variant.rsplit_once('/').unwrap().0);
        let summary = *cache
            .borrow_mut()
            .entry(key)
            .or_insert_with(|| -> Result<_, Error> {
                let mut parameters = args.iter().copied();
                let inputs: Vec<_> = parts[1]
                    .split('.')
                    .map(|name| {
                        let a = parameters.next().unwrap();
                        let b = parameters.next().unwrap();
                        match name {
                            "normal" => Distribution::Normal {
                                mean: a,
                                standard_deviation: b,
                            },
                            "rectangular" => Distribution::Rectangular { lower: a, upper: b },
                            "triangular" => Distribution::Triangular {
                                lower: a,
                                mode: b,
                                upper: parameters.next().unwrap(),
                            },
                            "arcsine" => Distribution::Arcsine { lower: a, upper: b },
                            "student_t" => Distribution::StudentT {
                                mean: a,
                                scale: b,
                                degrees_of_freedom: parameters.next().unwrap(),
                            },
                            _ => panic!("unknown input {name}"),
                        }
                    })
                    .collect();
                let mut random = rng::SplitMix64::new(parts[2][1..].parse().unwrap());
                let count = parts[3][1..].parse().unwrap();
                monte_carlo_fixed(
                    &models::TestModel::from_name(variant),
                    &inputs,
                    &mut random,
                    *args.last().unwrap(),
                    &mut vec![0.0; n],
                    &mut vec![0.0; count],
                )
            });
        let summary = summary?;
        Ok(match parts[4] {
            "mean" => summary.mean,
            "u" => summary.standard_uncertainty,
            "sym_low" => summary.symmetric_low,
            "sym_high" => summary.symmetric_high,
            "short_low" => summary.shortest_low,
            "short_high" => summary.shortest_high,
            _ => panic!("unknown summary field"),
        })
    });
    assert_eq!((report.rows, report.error_rows, report.x_rows), (34, 2, 0));
}

#[test]
fn adaptive_accepts_exactly_reached_tolerance() {
    let m = model(0.5);
    let result = monte_carlo_adaptive(
        &m,
        &INPUT,
        &mut Bits,
        0.5,
        1,
        &mut [0.0],
        &mut vec![0.0; 20_000],
    )
    .unwrap();
    assert_eq!((result.trials, result.batches), (20_000, 2));
    assert_eq!(result.numerical_tolerance.to_bits(), 0.5_f64.to_bits());
    assert_eq!(m.calls.get(), 20_000);
}

#[test]
fn diagonal_correlated_inputs_match_independent_samples() {
    let inputs = [
        Distribution::Normal {
            mean: 1.0,
            standard_deviation: 2.0,
        },
        Distribution::Normal {
            mean: 2.0,
            standard_deviation: 3.0,
        },
        Distribution::Normal {
            mean: 3.0,
            standard_deviation: 4.0,
        },
    ];
    let mut expected = [0.0_f64; 3];
    let a = monte_carlo_fixed(
        &models::TestModel::Linear,
        &inputs,
        &mut Bits,
        0.5,
        &mut expected,
        &mut [0.0; 100],
    )
    .unwrap();
    let mut work = [0.0_f64; 15];
    let b = monte_carlo_fixed_correlated(
        &models::TestModel::Linear,
        &[1.0, 2.0, 3.0],
        &[4.0, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 16.0],
        &mut Bits,
        0.5,
        &mut work,
        &mut [0.0; 100],
    )
    .unwrap();
    assert_eq!(a.mean.to_bits(), b.mean.to_bits());
    for (actual, expected) in work[12..].iter().zip(expected) {
        assert_eq!(actual.to_bits(), expected.to_bits());
    }
}
