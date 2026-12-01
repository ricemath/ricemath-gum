//! Replay of the correlated normal Monte Carlo rows and the diagonal and seed properties.
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;
use ricemath_gum::monte_carlo::{monte_carlo_fixed, monte_carlo_fixed_correlated};
use ricemath_gum::sampling::{Distribution, RandomSource};
use ricemath_gum::{Error, Float, Model, Scalar};
impl RandomSource for rng::SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}
const TRIALS: usize = 200_000;
struct Linear<T>(Vec<T>);
impl<T: Float> Model<T> for Linear<T> {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        let mut y = S::constant(T::ZERO);
        for (a, xi) in self.0.iter().zip(x) {
            y = y + S::constant(*a) * *xi;
        }
        y
    }
}
fn number<T: Float>(s: &str) -> T {
    T::from_f64(s.parse().unwrap())
}
fn run<T: Float>(
    n: usize,
    args: &[T],
    seed: u64,
    short: bool,
) -> Result<ricemath_gum::summary::McSummary<T>, Error> {
    let (mean, rest) = args.split_at(n);
    let (v, rest) = rest.split_at(n * n);
    let (a, p) = rest.split_at(n);
    let mut work = vec![T::ZERO; n * n + 2 * n - usize::from(short)];
    let mut values = vec![T::ZERO; TRIALS];
    let mut rng = rng::SplitMix64::new(seed);
    monte_carlo_fixed_correlated(
        &Linear(a.to_vec()),
        mean,
        v,
        &mut rng,
        p[0],
        &mut work,
        &mut values,
    )
}
fn replay<T: Float>(data: &str) {
    let mut rows = 0;
    for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
        let c: Vec<&str> = line.split('\t').collect();
        assert_eq!(c[0], "monte_carlo_fixed_correlated");
        let n: usize = c[1].parse().unwrap();
        let args: Vec<T> = c[2].split(',').map(number).collect();
        let (seed, field) = c[7][1..].split_once('/').unwrap();
        let result = run(n, &args, seed.parse().unwrap(), field == "work");
        if c[3] == "-" {
            let s = result.unwrap();
            let got = match field {
                "mean" => s.mean,
                "u" => s.standard_uncertainty,
                "low" => s.symmetric_low,
                _ => s.symmetric_high,
            };
            let (o, scale, k): (f64, f64, f64) = (
                c[4].parse().unwrap(),
                c[5].parse().unwrap(),
                c[6].parse().unwrap(),
            );
            assert!((got.to_f64() - o).abs() <= k * scale, "{line}");
        } else {
            let expected = match c[3].split_once(':') {
                Some((_, name)) => {
                    matches!(result, Err(Error::InvalidInput { name: m, .. }) if m == name)
                }
                None => matches!(result, Err(Error::NoValue { .. })),
            };
            assert!(expected, "{line}: {result:?}");
        }
        rows += 1;
    }
    assert_eq!(rows, 18);
}
#[test]
fn rows_f64() {
    replay::<f64>(include_str!("data/mc_correlated.tsv"));
}
#[test]
fn rows_f32() {
    replay::<f32>(include_str!("data/mc_correlated_f32.tsv"));
}
fn diagonal<T: Float>() {
    let (mean, sd) = (
        [T::from_f64(1.0), T::from_f64(-2.0)],
        [T::from_f64(0.5), T::TWO],
    );
    let v = [sd[0] * sd[0], T::ZERO, T::ZERO, sd[1] * sd[1]];
    let m = Linear(vec![T::ONE, T::from_f64(3.0)]);
    let p = T::from_f64(0.95);
    let inputs = [
        Distribution::Normal {
            mean: mean[0],
            standard_deviation: sd[0],
        },
        Distribution::Normal {
            mean: mean[1],
            standard_deviation: sd[1],
        },
    ];
    let (mut x, mut a, mut b, mut work) = (
        [T::ZERO; 2],
        vec![T::ZERO; 20_000],
        vec![T::ZERO; 20_000],
        [T::ZERO; 8],
    );
    let s =
        monte_carlo_fixed(&m, &inputs, &mut rng::SplitMix64::new(5), p, &mut x, &mut a).unwrap();
    let t = monte_carlo_fixed_correlated(
        &m,
        &mean,
        &v,
        &mut rng::SplitMix64::new(5),
        p,
        &mut work,
        &mut b,
    )
    .unwrap();
    let u = monte_carlo_fixed_correlated(
        &m,
        &mean,
        &v,
        &mut rng::SplitMix64::new(5),
        p,
        &mut work,
        &mut a,
    )
    .unwrap();
    for (f, g, h) in [
        (s.mean, t.mean, u.mean),
        (
            s.standard_uncertainty,
            t.standard_uncertainty,
            u.standard_uncertainty,
        ),
        (s.symmetric_low, t.symmetric_low, u.symmetric_low),
        (s.symmetric_high, t.symmetric_high, u.symmetric_high),
    ] {
        assert_eq!(f.to_f64().to_bits(), g.to_f64().to_bits());
        assert_eq!(g.to_f64().to_bits(), h.to_f64().to_bits());
    }
}
#[test]
fn diagonal_matches_independent_f64() {
    diagonal::<f64>();
}
#[test]
fn diagonal_matches_independent_f32() {
    diagonal::<f32>();
}
