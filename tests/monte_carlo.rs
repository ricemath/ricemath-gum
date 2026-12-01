//! Oracle replay and Monte Carlo stopping and reproducibility properties.
#![cfg(test)]
mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;

use models::TestModel;
use ricemath_gum::monte_carlo::{monte_carlo_adaptive, monte_carlo_fixed};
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
            let s = if adaptive {
                monte_carlo_adaptive(
                    &TestModel::from_name(variant),
                    &inputs,
                    &mut source,
                    p,
                    parts[3][1..].parse().unwrap(),
                    &mut x,
                    &mut vec![T::ZERO; 400_000],
                )?
                .summary
            } else {
                monte_carlo_fixed(
                    &TestModel::from_name(variant),
                    &inputs,
                    &mut source,
                    p,
                    &mut x,
                    &mut vec![T::ZERO; parts[3][1..].parse().unwrap()],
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

fn properties<T: Float>() {
    let inputs = [Distribution::Normal {
        mean: T::ZERO,
        standard_deviation: T::ONE,
    }];
    let p = T::from_f64(0.95);
    let fixed = || {
        monte_carlo_fixed(
            &TestModel::First,
            &inputs,
            &mut rng::SplitMix64::new(31),
            p,
            &mut [T::ZERO],
            &mut vec![T::ZERO; 20_000],
        )
        .unwrap()
    };
    for (a, b) in fields(fixed()).into_iter().zip(fields(fixed())) {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
    let adaptive = || {
        monte_carlo_adaptive(
            &TestModel::First,
            &inputs,
            &mut rng::SplitMix64::new(21),
            p,
            1,
            &mut [T::ZERO],
            &mut vec![T::ZERO; 400_000],
        )
        .unwrap()
    };
    let a = adaptive();
    let b = adaptive();
    assert_eq!(a.trials, a.batches * 10_000);
    assert!(a.batches >= 2);
    assert_eq!((a.trials, a.batches), (b.trials, b.batches));
    for (a, b) in fields(a.summary).into_iter().zip(fields(b.summary)) {
        assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
    }
    let constant = monte_carlo_adaptive(
        &Constant,
        &inputs,
        &mut rng::SplitMix64::new(1),
        p,
        2,
        &mut [T::ZERO],
        &mut vec![T::ZERO; 20_000],
    )
    .unwrap();
    assert_eq!(constant.batches, 2);
    assert_eq!(
        constant.summary.standard_uncertainty.to_f64().to_bits(),
        0.0_f64.to_bits()
    );
    assert_eq!(
        constant.numerical_tolerance.to_f64().to_bits(),
        0.0_f64.to_bits()
    );
    assert!(matches!(
        monte_carlo_adaptive(
            &Constant,
            &inputs,
            &mut rng::SplitMix64::new(1),
            p,
            2,
            &mut [T::ZERO],
            &mut vec![T::ZERO; 15_000]
        ),
        Err(Error::NoConvergence { .. })
    ));
    assert!(matches!(
        monte_carlo_fixed(
            &Constant,
            &[],
            &mut rng::SplitMix64::new(1),
            p,
            &mut [],
            &mut [T::ZERO; 100]
        ),
        Err(Error::InvalidInput { name: "inputs", .. })
    ));
    assert!(matches!(
        monte_carlo_adaptive(
            &Constant,
            &inputs,
            &mut rng::SplitMix64::new(1),
            p,
            0,
            &mut [T::ZERO],
            &mut []
        ),
        Err(Error::InvalidInput {
            name: "significant_digits",
            ..
        })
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
