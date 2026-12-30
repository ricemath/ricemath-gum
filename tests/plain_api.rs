//! The plain calls and their results do not change: `tests/data/plain_api.tsv` has each call and its result.
//! `{:?}` of a float is the shortest text that gives the same bits. The gate runs this test on x86-64 and on
//! ARM64, so the file also proves the same bits on both. After a wanted change run it with `WRITE_PINS=1`.

use core::fmt::Debug;
use ricemath_gum::budget::{
    contribution_shares, relative_uncertainty_power_model, uncertainty_contributions,
};
use ricemath_gum::combine::{output_correlation, output_covariance};
use ricemath_gum::comparison::*;
use ricemath_gum::conformity::*;
use ricemath_gum::coverage::*;
use ricemath_gum::monte_carlo::monte_carlo_fixed_correlated;
use ricemath_gum::summary::*;
use ricemath_gum::welch::*;
use ricemath_gum::*;
use std::collections::BTreeMap;

/// The call as text, and its result. A buffer that the call fills is a part of the result.
macro_rules! pins {
    ($($call:expr;)+) => { [$((stringify!($call), text(&$call))),+] };
}

fn text(value: &impl Debug) -> String {
    format!("{value:?}")
}

/// A model with two inputs.
struct Mixed;

impl Model<f64> for Mixed {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] * x[1] + x[0] * x[0]
    }
}

/// A fixed stream of random bits.
struct Counter(u64);

impl RandomSource for Counter {
    fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        self.0 ^ (self.0 >> 29)
    }
}

/// Two hundred numbers that are not round.
fn series() -> Vec<f64> {
    (0..200)
        .map(|i| f64::from((i * 37) % 101) * 0.0173 + 0.31)
        .collect()
}

fn normal(mean: f64, standard_deviation: f64) -> Distribution<f64> {
    Distribution::Normal {
        mean,
        standard_deviation,
    }
}

/// Runs a call that fills `out`, and returns both.
fn with<T: Clone, R>(out: &[T], call: impl FnOnce(&mut [T]) -> R) -> (R, Vec<T>) {
    let mut out = out.to_vec();
    (call(&mut out), out)
}

fn table(text: &str) -> BTreeMap<String, String> {
    text.lines()
        .filter_map(|line| line.split_once('\t'))
        .map(|(call, result)| (call.to_string(), result.to_string()))
        .collect()
}

/// The calls of `old` that are absent or have another result in `new`. A new call is not a change.
fn changes(old: &str, new: &str) -> Vec<String> {
    let new = table(new);
    table(old)
        .into_iter()
        .filter(|(call, result)| new.get(call) != Some(result))
        .map(|(call, result)| format!("{call}: was {result}, is {:?}", new.get(&call)))
        .collect()
}

type Calls = Vec<(&'static str, String)>;

fn distribution_calls() -> Calls {
    pins! {
        normal_cdf(0.731);
        normal_cdf(-3.217);
        normal_quantile(0.8317);
        normal_quantile(0.0123);
        student_t_cdf(1.4137, 7.3);
        student_t_cdf(-2.6181, 3.1);
        student_t_quantile(0.9731, 5.7);
        student_t_quantile(0.2113, 11.3);
        coverage_factor(0.9545, 8.3);
        coverage_factor(0.6827, 2.9);
        expanded_uncertainty(0.3171, 0.9507, 12.7);
        coverage_probability(2.1731, 6.9);
        coverage_probability(1.0317, 31.1);
        coverage_factor_trapezoidal(0.9513, 0.6173);
        coverage_probability_trapezoidal(1.2713, 0.4137);
        coverage_factor_arcsine(0.8731);
        coverage_region_probability(2.3117, 3);
        coverage_region_factor(0.9317, 4);
        uniform_open::<f64>(0x9E37_79B9_7F4A_7C15);
        uniform_open::<f64>(1);
        uniform_open::<f64>(u64::MAX);
        sample(&normal(1.7, 0.31), &mut Counter(5));
        sample(&Distribution::Rectangular { lower: -1.3, upper: 2.9 }, &mut Counter(6));
        sample(&Distribution::Triangular { lower: -1.3, mode: 0.7, upper: 2.9 }, &mut Counter(7));
        sample(&Distribution::Arcsine { lower: -1.3, upper: 2.9 }, &mut Counter(8));
    }
    .to_vec()
}

fn welch_calls() -> Calls {
    pins! {
        type_b_degrees_of_freedom(0.2371);
        type_b_rectangular(0.7313);
        type_b_triangular(0.7313);
        type_b_arcsine(0.7313);
        type_b_trapezoidal(0.7313, 0.3717);
        type_b_curvilinear_trapezoidal(0.7313, 0.1931);
        effective_degrees_of_freedom(&[1.37, -0.83, 0.291], &[0.113, 0.0731, 0.0517], &[9.0, 14.0, 5.0]);
        combined_standard_uncertainty(&[1.37, -0.83, 0.291], &[0.113, 0.0731, 0.0517]);
        combined_standard_uncertainty_correlated(&[1.37, -0.83], &[0.113, 0.0731], &[1.0, 0.31, 0.31, 1.0]);
        combined_standard_uncertainty_covariance(&[1.37, -0.83], &[0.0127, 0.0013, 0.0013, 0.0053]);
        with(&[0.0; 4], |out| output_covariance(&[1.37, -0.83, 0.29, 0.71], 2, &[0.0127, 0.0013, 0.0013, 0.0053], out));
        with(&[0.0; 4], |out| output_correlation(&[0.0127, 0.0013, 0.0013, 0.0053], 2, out));
        with(&[0.0; 3], |out| uncertainty_contributions(&[1.37, -0.83, 0.291], &[0.113, 0.0731, 0.0517], out));
        with(&[0.0; 3], |out| contribution_shares(&[1.37, -0.83, 0.291], &[0.113, 0.0731, 0.0517], out));
        relative_uncertainty_power_model(&[2.0, -1.5], &[3.17, 0.713], &[0.0317, 0.0113]);
        with(&[0.0; 2], |c| sensitivity_coefficients(&Mixed, &[1.37, 0.83], &mut [Dual::constant(0.0); 2], c));
        mixed_derivatives(&Mixed, &[1.37, 0.83], 0, 1, &mut [Jet::constant(0.0); 2]);
        second_order_standard_uncertainty(&Mixed, &[1.37, 0.83], &[0.0731, 0.0317], &mut [Jet::constant(0.0); 2]);
        with(&[0.0; 2], |c| uncertainty_budget(&Mixed, &[1.37, 0.83], &[0.0731, 0.0317], &[9.0, 12.0], None, 0.95, &mut [Dual::constant(0.0); 2], c));
        with(&[0.0; 2], |c| uncertainty_budget(&Mixed, &[1.37, 0.83], &[0.0731, 0.0317], &[f64::INFINITY; 2], Some(&[1.0, 0.21, 0.21, 1.0]), 0.99, &mut [Dual::constant(0.0); 2], c));
    }
    .to_vec()
}

fn summary_calls() -> Calls {
    let data = [1.31, 0.973, 1.157, 1.4113, 0.8871, 1.2093, 1.0317, 1.1731];
    let other = [2.11, 1.873, 2.057, 2.5113, 1.7871, 2.0093, 2.2317, 2.1731];
    pins! {
        type_a_evaluation(&data);
        type_a_covariance_of_means(&data, &other);
        type_a_correlation(&data, &other);
        with(&series(), |v| mc_summary(v, 0.95));
        with(&series(), |v| mc_summary(v, 0.683));
        gum_validation(1.0731, 0.0517, 1.0231, 1.1213, 0.0261, 2);
        with(&[0.0; 2], |e| with(&[0.0; 4], |c| mc_multivariate_summary(&[1.1, 2.3, 0.9, 2.1, 1.3, 2.7, 1.0, 2.2, 1.2, 2.4, 0.8, 2.0], 2, e, c)));
        mc_coverage_region_factor(&[1.1, 2.3, 0.9, 2.1, 1.3, 2.7, 1.0, 2.2, 1.2, 2.4, 0.8, 2.0], 2, &[1.05, 2.28], &[0.0331, 0.0273, 0.0273, 0.0931], 0.9, &mut [0.0; 10]);
        with(&[0.0; 2], |x| with(&[0.0; 400], |v| monte_carlo_fixed(&Mixed, &[normal(1.37, 0.0731), normal(0.83, 0.0317)], &mut Counter(11), 0.95, x, v)));
        with(&[0.0; 2], |x| with(&[0.0; 400], |v| monte_carlo_fixed(&Mixed, &[Distribution::Rectangular { lower: 1.0, upper: 1.7 }, Distribution::Triangular { lower: 0.5, mode: 0.8, upper: 1.1 }], &mut Counter(12), 0.9, x, v)));
        with(&[0.0; 2], |x| with(&vec![0.0; 40_000], |v| monte_carlo_adaptive(&Mixed, &[normal(1.37, 0.0731), normal(0.83, 0.0317)], &mut Counter(13), 0.95, 1, x, v)));
        with(&[0.0; 8], |w| with(&[0.0; 400], |v| monte_carlo_fixed_correlated(&Mixed, &[1.37, 0.83], &[0.0053, 0.0011, 0.0011, 0.0017], &mut Counter(14), 0.95, w, v)));
    }
    .to_vec()
}

fn comparison_calls() -> Calls {
    let values = [10.31, 10.17, 10.43, 10.09, 10.26];
    let uncertainties = [0.113, 0.0731, 0.151, 0.0917, 0.0531];
    pins! {
        en_number(10.31, 0.271, 10.17, 0.113);
        zeta_score(10.31, 0.131, 10.17, 0.0513);
        z_score(10.31, 10.17, 0.231);
        z_prime_score(10.31, 10.17, 0.231, 0.0713);
        degree_of_equivalence(10.31, 0.131, 10.17, 0.0513, 0.00231);
        pairwise_degree_of_equivalence(10.31, 0.131, 10.17, 0.0513);
        degree_of_equivalence_to_weighted_mean(&values, &uncertainties, 2);
        consistency_chi_square(&values, &uncertainties);
        consensus_dersimonian_laird(&values, &uncertainties);
        consensus_mandel_paule(&values, &uncertainties);
    }
    .to_vec()
}

fn conformity_calls() -> Calls {
    pins! {
        conformity_probability(10.31, 0.131, 12.0, 9.5, 11.3);
        nonconformance_probability(10.31, 0.131, 12.0, 9.5, 11.3);
        acceptance_limits(9.5, 11.3, 0.131, 0.95);
        guard_band_simple(0.271, 1.1);
        acceptance_limits_guarded(9.5, 11.3, 0.1731);
        decision(10.31, 0.131, 9.5, 11.3, DecisionRule::GuardBand(0.1731));
        decision(10.91, 0.231, 9.5, 11.3, DecisionRule::MinProbability(0.95));
        measurement_capability_index(9.5, 11.3, 0.131);
        test_uncertainty_ratio(9.5, 11.3, 0.271);
        consumer_risk(10.31, 0.231, 9.5, 11.3, 9.7, 11.1, 0.0731);
        producer_risk(10.31, 0.231, 9.5, 11.3, 9.7, 11.1, 0.0731);
    }
    .to_vec()
}

fn calls() -> String {
    let mut out = String::new();
    let all = [
        distribution_calls(),
        welch_calls(),
        summary_calls(),
        comparison_calls(),
        conformity_calls(),
    ];
    for (call, result) in all.concat() {
        let call: Vec<&str> = call.split_whitespace().collect();
        out += &(call.join(" ") + "\t" + &result + "\n");
    }
    out
}

// not here: error_kind: a function of the C header only; the Rust error is an enum
// not here: error_kind_name: a function of the C header only; the Rust error is an enum
// not here: version: a function of the C header only; the Rust constant is VERSION
// not here: score_class: withdrawn (docs/withdrawn.txt)
// not here: conformity_decision: the C name of `decision`, which has pins above

#[test]
fn the_plain_calls_and_their_bits_are_unchanged() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/plain_api.tsv");
    if std::env::var_os("WRITE_PINS").is_some() {
        std::fs::write(path, calls()).unwrap();
    }
    let changed = changes(&std::fs::read_to_string(path).unwrap(), &calls());
    assert!(changed.is_empty(), "{}", changed.join("\n"));
}

#[test]
fn a_changed_or_absent_call_is_named() {
    assert_eq!(
        changes("f(1.0)\t2.0\n", "f(1.0)\t2.0\ng(1.0)\t3.0\n"),
        [""; 0]
    );
    for new in ["f(1.0)\t2.0000000000000004\n", ""] {
        assert!(changes("f(1.0)\t2.0\n", new)[0].starts_with("f(1.0): was 2.0"));
    }
}

#[test]
fn the_version_of_libm_is_exact() {
    let cargo = include_str!("../Cargo.toml");
    assert!(
        cargo.contains("\"=0.2.16\""),
        "libm needs `=0.2.16` in Cargo.toml"
    );
}
