//! Normal distribution replay (routes O and X) and identities (route P), for both types.
#![cfg(test)]

mod common;

use ricemath_gum::student_t::{student_t_cdf, student_t_quantile};
use ricemath_gum::{Error, Float};

fn replay<T: Float>() -> [(usize, usize, usize); 2] {
    let r = common::replay::<T, _>("student_t_cdf", |_, _, a| student_t_cdf(a[0], a[1]));
    let cdf = (r.rows, r.error_rows, r.x_rows);
    let r = common::replay::<T, _>("student_t_quantile", |_, _, a| student_t_quantile(a[0], a[1]));
    [cdf, (r.rows, r.error_rows, r.x_rows)]
}

#[test]
fn replay_f64() {
    assert_eq!(replay::<f64>(), [(265, 5, 258), (216, 6, 210)]);
}

#[test]
fn replay_f32() {
    assert_eq!(replay::<f32>(), [(253, 5, 246), (216, 6, 210)]);
}

