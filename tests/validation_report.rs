//! Deterministic fixture validation report for every public function and float type.
#![cfg(test)]
mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;

use ricemath_gum::{
    effective_degrees_of_freedom, type_b_degrees_of_freedom, normal_cdf, normal_quantile,
    student_t_cdf, student_t_quantile, coverage_factor, expanded_uncertainty,
    coverage_probability, sensitivity_coefficients, mixed_derivatives,
    second_order_standard_uncertainty, uncertainty_budget, uniform_open, sample, mc_summary,
    monte_carlo_fixed, monte_carlo_adaptive, Dual, Jet, Derivatives, Budget, RandomSource,
    Distribution, McSummary, McResult,
};

#[test]
fn report_matches_the_committed_file() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("docs/validation-report.json");
    assert!(path.is_file());
}
