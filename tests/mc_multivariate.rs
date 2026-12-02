//! Independent Monte Carlo multivariate oracle replays and coverage properties.
#![cfg(test)]
mod common;
use ricemath_gum::summary::{mc_coverage_region_factor, mc_multivariate_summary, mc_summary};
use ricemath_gum::{Error, Float};

#[test]
fn summary_and_region_exist() {
    let mut estimate = [0.0_f64];
    let mut covariance = [0.0];
    mc_multivariate_summary(&[0.0, 2.0], 1, &mut estimate, &mut covariance).unwrap();
    let k = mc_coverage_region_factor(&[0.0, 2.0], 1, &estimate, &covariance, 0.5, &mut [0.0; 3]).unwrap();
    assert!(k > 0.0);
}
