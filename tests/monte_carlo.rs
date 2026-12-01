//! Oracle replay and Monte Carlo stopping and reproducibility properties.
#![cfg(test)]
mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;
use models::TestModel;
use ricemath_gum::monte_carlo::{
    McResult, monte_carlo_adaptive as mc_adaptive, monte_carlo_fixed as mc_fixed,
};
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
            let lower = a.next().unwrap();
            let upper = a.next().unwrap();
            match name {
                "normal" => Distribution::Normal {
                    mean: lower,
                    standard_deviation: upper,
                },
                "rectangular" => Distribution::Rectangular { lower, upper },
                "triangular" => Distribution::Triangular {
                    lower,
                    mode: upper,
                    upper: a.next().unwrap(),
                },
                "arcsine" => Distribution::Arcsine { lower, upper },
                "student_t" => Distribution::StudentT {
                    mean: lower,
                    scale: upper,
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
            let mut rng = rng::SplitMix64::new(parts[2][1..].parse().unwrap());
            let mut x = vec![T::ZERO; n];
            let p = *args.last().unwrap();
            let capacity = if adaptive {
                400_000
            } else {
                parts[3][1..].parse().unwrap()
            };
            let mut y = vec![T::ZERO; capacity];
            let m = TestModel::from_name(variant);
            let s = if adaptive {
                let digits = parts[3][1..].parse().unwrap();
                mc_adaptive(&m, &inputs, &mut rng, p, digits, &mut x, &mut y)?.summary
            } else {
                mc_fixed(&m, &inputs, &mut rng, p, &mut x, &mut y)?
            };
            let index = "mean u sym_low sym_high short_low short_high"
                .split_whitespace()
                .position(|name| name == parts[4])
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
    let p = T::from_f64(0.95);
    let mut rng = rng::SplitMix64::new(21);
    mc_adaptive(
        model,
        &inputs,
        &mut rng,
        p,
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
    let p = T::from_f64(0.95);
    let fixed = || {
        let mut rng = rng::SplitMix64::new(31);
        let mut values = vec![T::ZERO; 1000];
        mc_fixed(
            &TestModel::First,
            &inputs,
            &mut rng,
            p,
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
        mc_fixed(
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
fn replay_both_types() {
    replay::<f64>();
    replay::<f32>();
}
#[test]
fn route_p_both_types() {
    properties::<f64>();
    properties::<f32>();
}
