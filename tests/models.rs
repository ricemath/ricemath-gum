//! Tests of the test helpers of the seed: the models of `tests/common/models.rs` against the
//! oracle rows `model_value`, and the generator of `tests/common/rng.rs` against the rows
//! `splitmix64`. The rows of later functions use both helpers.
#![cfg(test)]

mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;

use models::TestModel;
use ricemath_gum::{Float, Model};
use rng::SplitMix64;

fn model_rows<T: Float>() -> (usize, usize, usize) {
    let r = common::replay::<T, _>("model_value", |v, _, a| Ok(TestModel::from_name(v).eval(a)));
    (r.rows, r.error_rows, r.x_rows)
}

/// The value of `SplitMix64` that the variant `s<seed>/i<index>/q<quarter>` names: the 16-bit
/// quarter of output number `index` (from 0) of the generator with that seed.
fn quarter(variant: &str) -> u32 {
    let mut parts = variant.split('/').map(|p| p[1..].parse::<u64>().unwrap());
    let (seed, index, q) = (
        parts.next().unwrap(),
        parts.next().unwrap(),
        parts.next().unwrap(),
    );
    let mut g = SplitMix64::new(seed);
    let mut v = 0;
    for _ in 0..=index {
        v = g.next();
    }
    u32::try_from((v >> (16 * q)) & 0xFFFF).unwrap()
}

fn rng_rows<T: Float>() -> usize {
    common::replay::<T, _>("splitmix64", |v, _, _| Ok(T::from_u32(quarter(v)))).rows
}

#[test]
fn models_match_the_oracle() {
    assert_eq!(model_rows::<f64>(), (29, 0, 0));
    assert_eq!(model_rows::<f32>(), (29, 0, 0));
}

#[test]
fn splitmix64_matches_the_oracle() {
    assert_eq!(rng_rows::<f64>(), 48);
    assert_eq!(rng_rows::<f32>(), 48);
}

#[test]
fn splitmix64_is_deterministic() {
    let mut a = SplitMix64::new(7);
    let mut b = a.clone();
    assert_eq!(a.next(), b.next());
    assert_ne!(a.next(), SplitMix64::new(8).next());
}
