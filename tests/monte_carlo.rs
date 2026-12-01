//! Oracle replay and Monte Carlo stopping and reproducibility properties.
#![cfg(test)]
mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;

use models::TestModel;
use ricemath_gum::monte_carlo::{McResult, monte_carlo_adaptive, monte_carlo_fixed};
use ricemath_gum::sampling::{Distribution, RandomSource};
use ricemath_gum::summary::McSummary;
use ricemath_gum::{Error, Float, Model, Scalar};

impl RandomSource for rng::SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}

fn distributions<T: Float>(names: &str, args: &[T]) -> Vec<Distribution<T>> {
    let mut a = args.iter().copied();
    names
        .split('.')
        .map(|name| {
            let first = a.next().unwrap();
            let second = a.next().unwrap();
            match name {
                "normal" => Distribution::Normal {
                    mean: first,
                    standard_deviation: second,
                },
                "rectangular" => Distribution::Rectangular {
                    lower: first,
                    upper: second,
                },
                "triangular" => Distribution::Triangular {
                    lower: first,
                    mode: second,
                    upper: a.next().unwrap(),
                },
                "arcsine" => Distribution::Arcsine {
                    lower: first,
                    upper: second,
                },
                "student_t" => Distribution::StudentT {
                    mean: first,
                    scale: second,
                    degrees_of_freedom: a.next().unwrap(),
                },
                _ => panic!("unknown distribution {name}"),
            }
        })
        .collect()
}

fn fields<T: Float>(s: McSummary<T>) -> [T; 6] {
    [
        s.mean,
        s.standard_uncertainty,
        s.symmetric_low,
        s.symmetric_high,
        s.shortest_low,
        s.shortest_high,
    ]
}

fn replay<T: Float>() {
    for (function, adaptive, counts) in [
        ("monte_carlo_fixed", false, (34, 2, 0)),
        ("monte_carlo_adaptive", true, (15, 3, 0)),
    ] {
        let r = common::replay::<T, _>(function, |variant, n, args| {
            let parts: Vec<_> = variant.split('/').collect();
            let inputs = distributions(parts[1], args);
            let mut source = rng::SplitMix64::new(parts[2][1..].parse().unwrap());
            let mut x = vec![T::ZERO; n];
            let p = *args.last().unwrap();
            let capacity = if adaptive {
                400_000
            } else {
                parts[3][1..].parse().unwrap()
            };
            let mut values = vec![T::ZERO; capacity];
            let s = if adaptive {
                monte_carlo_adaptive(
                    &TestModel::from_name(variant),
                    &inputs,
                    &mut source,
                    p,
                    parts[3][1..].parse().unwrap(),
                    &mut x,
                    &mut values,
                )?
                .summary
            } else {
                monte_carlo_fixed(
                    &TestModel::from_name(variant),
                    &inputs,
                    &mut source,
                    p,
                    &mut x,
                    &mut values,
                )?
            };
            let index = [
                "mean",
                "u",
                "sym_low",
                "sym_high",
                "short_low",
                "short_high",
            ]
            .iter()
            .position(|name| *name == parts[4])
            .unwrap();
            Ok(fields(s)[index])
        });
        assert_eq!((r.rows, r.error_rows, r.x_rows), counts);
    }
}

#[derive(Debug)]
struct Constant;
impl<T: Float> Model<T> for Constant {
    fn eval<S: Scalar<T>>(&self, _: &[S]) -> S {
        S::constant(T::ONE)
    }
}

fn adaptive<T: Float, M: Model<T>>(
    model: &M,
    digits: u32,
    capacity: usize,
) -> Result<McResult<T>, Error> {
    let inputs = [Distribution::Normal {
        mean: T::ZERO,
        standard_deviation: T::ONE,
    }];
    let mut values = vec![T::ZERO; capacity];
    monte_carlo_adaptive(
        model,
        &inputs,
        &mut rng::SplitMix64::new(21),
        T::from_f64(0.95),
        digits,
        &mut [T::ZERO],
        &mut values,
    )
}

fn same<T: Float>(a: McSummary<T>, b: McSummary<T>) {
    for (a, b) in fields(a).into_iter().zip(fields(b)) {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
}

fn properties<T: Float>() {
    let inputs = [Distribution::Rectangular {
        lower: T::ZERO,
        upper: T::ONE,
    }];
    let fixed = || {
        let mut values = vec![T::ZERO; 1000];
        monte_carlo_fixed(
            &TestModel::First,
            &inputs,
            &mut rng::SplitMix64::new(31),
            T::from_f64(0.95),
            &mut [T::ZERO],
            &mut values,
        )
        .unwrap()
    };
    same(fixed(), fixed());
    let a = adaptive::<T, _>(&TestModel::First, 1, 400_000).unwrap();
    let b = adaptive::<T, _>(&TestModel::First, 1, 400_000).unwrap();
    assert_eq!(a.trials, a.batches * 10_000);
    assert!(a.batches >= 2);
    assert_eq!((a.trials, a.batches), (b.trials, b.batches));
    same(a.summary, b.summary);
    let r = adaptive::<T, _>(&Constant, 2, 20_000).unwrap();
    assert_eq!(r.batches, 2);
    assert_eq!(
        r.summary.standard_uncertainty.to_f64().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(r.numerical_tolerance.to_f64().to_bits(), 0.0_f64.to_bits());
    assert!(matches!(
        adaptive::<T, _>(&Constant, 2, 15_000),
        Err(Error::NoConvergence { .. })
    ));
    assert!(matches!(
        adaptive::<T, _>(&Constant, 0, 0),
        Err(Error::InvalidInput {
            name: "significant_digits",
            ..
        })
    ));
    assert!(matches!(
        monte_carlo_fixed(
            &Constant,
            &[],
            &mut rng::SplitMix64::new(1),
            T::HALF,
            &mut [],
            &mut [T::ZERO; 100]
        ),
        Err(Error::InvalidInput { name: "inputs", .. })
    ));
}

#[test]
fn replay_f64() {
    replay::<f64>();
}
#[test]
fn replay_f32() {
    replay::<f32>();
}
#[test]
fn route_p_f64() {
    properties::<f64>();
}
#[test]
fn route_p_f32() {
    properties::<f32>();
}
