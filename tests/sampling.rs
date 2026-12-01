//! Replay of sampling fixtures (routes O and X), support and reproducibility (route P).
#![cfg(test)]
mod common;
#[path = "common/rng.rs"]
mod rng;

use ricemath_gum::sampling::{Distribution, RandomSource, sample, uniform_open};
use ricemath_gum::{Error, Float};
use rng::SplitMix64;

impl RandomSource for SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}

fn distribution<T: Float>(name: &str, a: &[T]) -> Distribution<T> {
    match name {
        "normal" => Distribution::Normal {
            mean: a[0],
            standard_deviation: a[1],
        },
        "rectangular" => Distribution::Rectangular {
            lower: a[0],
            upper: a[1],
        },
        "triangular" => Distribution::Triangular {
            lower: a[0],
            mode: a[1],
            upper: a[2],
        },
        "arcsine" => Distribution::Arcsine {
            lower: a[0],
            upper: a[1],
        },
        "student_t" => Distribution::StudentT {
            mean: a[0],
            scale: a[1],
            degrees_of_freedom: a[2],
        },
        _ => panic!("unknown distribution {name}"),
    }
}

fn replay<T: Float>() {
    let r = common::replay::<T, _>("uniform_open", |v, _, _| {
        Ok(uniform_open::<T>(v[1..].parse::<u64>().unwrap()))
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (20, 0, 0));
    let r = common::replay::<T, _>("sample", |v, _, a| {
        let parts: Vec<_> = v.split('/').collect();
        let d = distribution(parts[0], a);
        let seed = parts[2][1..].parse::<u64>().unwrap();
        let index = parts[3][1..].parse::<usize>().unwrap();
        let mut rng = SplitMix64::new(seed);
        let mut last = T::ZERO;
        for _ in 0..=index {
            last = sample(&d, &mut rng)?;
        }
        Ok(last)
    });
    assert_eq!((r.rows, r.error_rows, r.x_rows), (188, 8, 180));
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
fn uniform_endpoints_exact() {
    assert_eq!(
        uniform_open::<f64>(0).to_bits(),
        2.0_f64.powi(-53).to_bits()
    );
    assert_eq!(
        uniform_open::<f64>(u64::MAX).to_bits(),
        (1.0 - 2.0_f64.powi(-53)).to_bits()
    );
    assert_eq!(
        uniform_open::<f32>(0).to_bits(),
        2.0_f32.powi(-24).to_bits()
    );
    assert_eq!(
        uniform_open::<f32>(u64::MAX).to_bits(),
        (1.0 - 2.0_f32.powi(-24)).to_bits()
    );
}

fn support_and_repeat<T: Float>() {
    let mut rng = SplitMix64::new(3);
    for _ in 0..1000 {
        let u = uniform_open::<T>(rng.next());
        assert!(u > T::ZERO && u < T::ONE);
    }
    for (name, args, lower, upper) in [
        ("rectangular", [2.0, 5.0, 0.0], 2.0, 5.0),
        ("triangular", [-1.0, 0.5, 3.0], -1.0, 3.0),
        ("arcsine", [-1.0, 3.0, 0.0], -1.0, 3.0),
    ] {
        let d = distribution(name, &args.map(T::from_f64));
        for _ in 0..1000 {
            let x = sample(&d, &mut rng).unwrap().to_f64();
            assert!((lower..=upper).contains(&x));
        }
    }
    for (name, args) in [
        ("normal", [0.0, 1.0, 0.0]),
        ("rectangular", [2.0, 5.0, 0.0]),
        ("triangular", [-1.0, 0.5, 3.0]),
        ("arcsine", [-1.0, 3.0, 0.0]),
        ("student_t", [0.0, 1.0, 0.5]),
    ] {
        let d = distribution(name, &args.map(T::from_f64));
        let (mut a, mut b) = (SplitMix64::new(42), SplitMix64::new(42));
        for _ in 0..1000 {
            assert_eq!(
                sample(&d, &mut a).unwrap().to_f64().to_bits(),
                sample(&d, &mut b).unwrap().to_f64().to_bits()
            );
        }
    }
}

#[test]
fn support_and_determinism() {
    support_and_repeat::<f64>();
    support_and_repeat::<f32>();
}

#[test]
fn normal_moments() {
    let mut rng = SplitMix64::new(3);
    let d = Distribution::Normal {
        mean: 0.0_f64,
        standard_deviation: 1.0,
    };
    let (mut sum, mut squares) = (0.0, 0.0);
    for _ in 0..10_000 {
        let x = sample(&d, &mut rng).unwrap();
        sum += x;
        squares += x * x;
    }
    let mean = sum / 10_000.0;
    let variance = squares / 10_000.0 - mean * mean;
    assert!(mean.abs() < 0.05);
    assert!((variance - 1.0).abs() < 0.1);
}

#[test]
fn invalid_bounds() {
    let mut rng = SplitMix64::new(3);
    assert!(matches!(
        sample(
            &Distribution::Rectangular {
                lower: 2.0,
                upper: 1.0
            },
            &mut rng
        ),
        Err(Error::InvalidInput { name: "upper", .. })
    ));
}

/// An adversarial source makes every gamma proposal negative, exhausting the limit.
#[test]
fn gamma_rejection_limit() {
    struct Reject(u64);
    impl RandomSource for Reject {
        fn next_u64(&mut self) -> u64 {
            self.0 += 1;
            if self.0 % 2 == 1 { 0 } else { 1 << 63 }
        }
    }
    let mut rng = Reject(0);
    let d = Distribution::StudentT {
        mean: 0.0_f64,
        scale: 1.0,
        degrees_of_freedom: 2.0,
    };
    assert!(matches!(
        sample(&d, &mut rng),
        Err(Error::NoConvergence { .. })
    ));
    assert_eq!(rng.0, 2002);
}
