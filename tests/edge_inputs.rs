//! Edge inputs: NaN, infinity, -0.0, the smallest and the largest numbers in each argument of each plain function,
//! and wrong lengths. The result is an error or a value without NaN, never a panic. The message names the function.

use core::fmt::Debug;
use core::panic::AssertUnwindSafe;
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
use std::panic::catch_unwind;

const SPECIAL: [f64; 12] = [
    f64::NAN,
    f64::INFINITY,
    f64::NEG_INFINITY,
    0.0,
    -0.0,
    5.0e-324,
    -5.0e-324,
    f64::MIN_POSITIVE,
    f64::MAX,
    f64::MIN,
    1.0,
    -1.0,
];

/// A model with two inputs.
struct Mixed;

impl Model<f64> for Mixed {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        match x {
            [a, b, ..] => *a * *b + *a * *a,
            _ => S::constant(0.0),
        }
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

/// Runs the call; a panic gives the name of the function.
fn run<R: Debug, E: Debug>(name: &str, a: &[f64], call: impl FnOnce() -> Result<R, E>) {
    let result = catch_unwind(AssertUnwindSafe(call));
    let result = result.unwrap_or_else(|_| panic!("panic in {name}{a:?}"));
    if let Ok(value) = result {
        assert!(
            !a.iter().any(|x| x.is_nan()),
            "{name}{a:?}: NaN was accepted"
        );
        let text = format!("{value:?}");
        assert!(!text.contains("NaN"), "{name}{a:?} gave {text}");
    }
}

/// Puts each special value in each argument, alone and in two arguments at the same time.
fn sweep<const N: usize, R: Debug, E: Debug>(
    name: &str,
    good: [f64; N],
    call: impl Fn([f64; N]) -> Result<R, E>,
) {
    assert!(call(good).is_ok(), "{name}: the good input fails");
    for i in 0..N {
        for j in i..N {
            for x in SPECIAL {
                for y in SPECIAL {
                    let mut a = good;
                    a[j] = y;
                    a[i] = x;
                    run(name, &a, || call(a));
                }
            }
        }
    }
}

macro_rules! sweeps {
    ($($name:ident($($a:ident = $good:expr),+) => $call:expr;)+) => {
        $(sweep(stringify!($name), [$($good),+], |[$($a),+]| $call);)+
    };
}

/// Numbers that are not round, for the long lists.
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

#[test]
fn distributions() {
    sweeps! {
        normal_cdf(z = 0.7) => normal_cdf(z);
        normal_quantile(p = 0.8) => normal_quantile(p);
        student_t_cdf(t = 1.4, nu = 7.3) => student_t_cdf(t, nu);
        student_t_quantile(p = 0.97, nu = 5.7) => student_t_quantile(p, nu);
        coverage_factor(p = 0.95, nu = 8.3) => coverage_factor(p, nu);
        expanded_uncertainty(u = 0.3, p = 0.95, nu = 12.7) => expanded_uncertainty(u, p, nu);
        coverage_probability(k = 2.1, nu = 6.9) => coverage_probability(k, nu);
        coverage_factor_trapezoidal(p = 0.95, beta = 0.6) => coverage_factor_trapezoidal(p, beta);
        coverage_probability_trapezoidal(k = 1.2, beta = 0.4) => coverage_probability_trapezoidal(k, beta);
        coverage_factor_arcsine(p = 0.87) => coverage_factor_arcsine(p);
        sample_normal(a = 1.7, b = 0.3) => sample(&normal(a, b), &mut Counter(5));
        sample_rectangular(a = -1.3, b = 2.9) => sample(&Distribution::Rectangular { lower: a, upper: b }, &mut Counter(6));
        sample_triangular(a = -1.3, b = 0.7, c = 2.9) => sample(&Distribution::Triangular { lower: a, mode: b, upper: c }, &mut Counter(7));
        sample_arcsine(a = -1.3, b = 2.9) => sample(&Distribution::Arcsine { lower: a, upper: b }, &mut Counter(8));
    }
}

#[test]
fn whole_numbers() {
    for m in [0, 1, 2, u32::MAX] {
        for x in SPECIAL {
            run("coverage_region_probability", &[x], || {
                coverage_region_probability(x, m)
            });
            run("coverage_region_factor", &[x], || {
                coverage_region_factor(x, m)
            });
        }
    }
    for bits in [0, 1, u64::MAX, u64::MAX - 1, 1 << 63] {
        let value: f64 = uniform_open(bits);
        assert!(
            value > 0.0 && value < 1.0,
            "uniform_open({bits}) gave {value}"
        );
    }
    for digits in [0, 1, u32::MAX] {
        for x in SPECIAL {
            run("gum_validation", &[x], || {
                gum_validation(1.07, x, 1.0, 1.1, 0.02, digits)
            });
        }
    }
    for i in [0, 1, usize::MAX] {
        run("degree_of_equivalence_to_weighted_mean", &[], || {
            degree_of_equivalence_to_weighted_mean(&[1.0, 2.0], &[0.1, 0.2], i)
        });
        run("mixed_derivatives", &[], || {
            mixed_derivatives(&Mixed, &[1.0, 2.0], i, 0, &mut [Jet::constant(0.0); 2])
        });
    }
}

#[test]
fn uncertainty_propagation() {
    sweeps! {
        type_b_degrees_of_freedom(r = 0.24) => type_b_degrees_of_freedom(r);
        type_b_rectangular(h = 0.7) => type_b_rectangular(h);
        type_b_triangular(h = 0.7) => type_b_triangular(h);
        type_b_arcsine(h = 0.7) => type_b_arcsine(h);
        type_b_trapezoidal(h = 0.7, beta = 0.4) => type_b_trapezoidal(h, beta);
        type_b_curvilinear_trapezoidal(h = 0.7, d = 0.2) => type_b_curvilinear_trapezoidal(h, d);
        effective_degrees_of_freedom(a = 1.4, b = -0.8, c = 0.11, d = 0.07, e = 9.0, f = 14.0) =>
            effective_degrees_of_freedom(&[a, b], &[c, d], &[e, f]);
        combined_standard_uncertainty(a = 1.4, b = -0.8, c = 0.11, d = 0.07) =>
            combined_standard_uncertainty(&[a, b], &[c, d]);
        combined_standard_uncertainty_correlated(a = 1.4, b = -0.8, c = 0.11, d = 0.07, r = 0.3) =>
            combined_standard_uncertainty_correlated(&[a, b], &[c, d], &[1.0, r, r, 1.0]);
        combined_standard_uncertainty_covariance(a = 1.4, b = -0.8, v = 0.0013, w = 0.0127) =>
            combined_standard_uncertainty_covariance(&[a, b], &[w, v, v, w]);
        output_covariance(a = 1.4, b = -0.8, c = 0.29, d = 0.71, v = 0.0013, w = 0.0127) => {
            let mut out = [0.0; 4];
            output_covariance(&[a, b, c, d], 2, &[w, v, v, w], &mut out).map(|()| out)
        };
        output_correlation(v = 0.0013, w = 0.0127) => {
            let mut out = [0.0; 4];
            output_correlation(&[w, v, v, w], 2, &mut out).map(|()| out)
        };
        uncertainty_contributions(a = 1.4, b = -0.8, c = 0.11, d = 0.07) => {
            let mut out = [0.0; 2];
            uncertainty_contributions(&[a, b], &[c, d], &mut out).map(|r| (r, out))
        };
        contribution_shares(a = 1.4, b = -0.8, c = 0.11, d = 0.07) => {
            let mut out = [0.0; 2];
            contribution_shares(&[a, b], &[c, d], &mut out).map(|r| (r, out))
        };
        relative_uncertainty_power_model(a = 2.0, b = -1.5, c = 3.2, d = 0.7, e = 0.03, f = 0.01) =>
            relative_uncertainty_power_model(&[a, b], &[c, d], &[e, f]);
        sensitivity_coefficients(a = 1.4, b = 0.8) => {
            let mut c = [0.0; 2];
            sensitivity_coefficients(&Mixed, &[a, b], &mut [Dual::constant(0.0); 2], &mut c).map(|y| (y, c))
        };
        mixed_derivatives(a = 1.4, b = 0.8) =>
            mixed_derivatives(&Mixed, &[a, b], 0, 1, &mut [Jet::constant(0.0); 2]);
        second_order_standard_uncertainty(a = 1.4, b = 0.8, c = 0.07, d = 0.03) =>
            second_order_standard_uncertainty(&Mixed, &[a, b], &[c, d], &mut [Jet::constant(0.0); 2]);
        uncertainty_budget(a = 1.4, b = 0.8, c = 0.07, d = 0.03, e = 9.0, f = 12.0, p = 0.95) => {
            let mut k = [0.0; 2];
            uncertainty_budget(&Mixed, &[a, b], &[c, d], &[e, f], None, p, &mut [Dual::constant(0.0); 2], &mut k)
        };
        uncertainty_budget_correlated(a = 1.4, b = 0.8, c = 0.07, d = 0.03, r = 0.2, p = 0.95) => {
            let mut k = [0.0; 2];
            uncertainty_budget(&Mixed, &[a, b], &[c, d], &[f64::INFINITY; 2], Some(&[1.0, r, r, 1.0]), p, &mut [Dual::constant(0.0); 2], &mut k)
        };
    }
}

#[test]
fn statistics_and_monte_carlo() {
    let rest = series();
    sweeps! {
        type_a_evaluation(a = 1.3, b = 0.9, c = 1.1) => type_a_evaluation(&[a, b, c]);
        type_a_covariance_of_means(a = 1.3, b = 0.9, c = 1.1, d = 2.1, e = 1.8, f = 2.3) =>
            type_a_covariance_of_means(&[a, b, c], &[d, e, f]);
        type_a_correlation(a = 1.3, b = 0.9, c = 1.1, d = 2.1, e = 1.8, f = 2.3) =>
            type_a_correlation(&[a, b, c], &[d, e, f]);
        mc_summary(a = 1.3, b = 0.9, c = 1.1, p = 0.95) => {
            let mut v = rest.clone();
            v[..3].copy_from_slice(&[a, b, c]);
            mc_summary(&mut v, p)
        };
        gum_validation(y = 1.07, u = 0.05, low = 1.02, high = 1.12, u_mc = 0.026) =>
            gum_validation(y, u, low, high, u_mc, 2);
        mc_multivariate_summary(a = 1.1, b = 2.3, c = 0.9, d = 2.1) => {
            let (mut e, mut c2) = ([0.0; 2], [0.0; 4]);
            let values = [a, b, c, d, 1.3, 2.7, 1.0, 2.2, 1.2, 2.4, 0.8, 2.0];
            mc_multivariate_summary(&values, 2, &mut e, &mut c2).map(|()| (e, c2))
        };
        mc_coverage_region_factor(a = 1.1, b = 2.3, e = 1.05, f = 2.28, v = 0.0273, w = 0.0331, p = 0.9) =>
            mc_coverage_region_factor(
                &[a, b, 0.9, 2.1, 1.3, 2.7, 1.0, 2.2, 1.2, 2.4, 0.8, 2.0], 2, &[e, f], &[w, v, v, w], p, &mut [0.0; 10]);
        monte_carlo_fixed(a = 1.37, b = 0.07, c = 0.83, d = 0.03, p = 0.95) => {
            let (mut x, mut v) = ([0.0; 2], [0.0; 400]);
            monte_carlo_fixed(&Mixed, &[normal(a, b), normal(c, d)], &mut Counter(11), p, &mut x, &mut v)
        };
        monte_carlo_fixed_rectangular(a = 1.0, b = 1.7, c = 0.5, d = 0.8, e = 1.1) => {
            let (mut x, mut v) = ([0.0; 2], [0.0; 400]);
            let inputs = [
                Distribution::Rectangular { lower: a, upper: b },
                Distribution::Triangular { lower: c, mode: d, upper: e },
            ];
            monte_carlo_fixed(&Mixed, &inputs, &mut Counter(12), 0.9, &mut x, &mut v)
        };
        monte_carlo_adaptive(a = 1.37, b = 0.07, c = 0.83, d = 0.03, p = 0.95) => {
            let (mut x, mut v) = ([0.0; 2], vec![0.0; 40_000]);
            monte_carlo_adaptive(&Mixed, &[normal(a, b), normal(c, d)], &mut Counter(13), p, 1, &mut x, &mut v)
        };
        monte_carlo_fixed_correlated(a = 1.37, b = 0.83, v = 0.0011, w = 0.0053, p = 0.95) => {
            let (mut work, mut values) = ([0.0; 8], [0.0; 400]);
            monte_carlo_fixed_correlated(&Mixed, &[a, b], &[w, v, v, w], &mut Counter(14), p, &mut work, &mut values)
        };
    }
}

#[test]
fn comparison_of_results() {
    sweeps! {
        en_number(a = 10.3, b = 0.27, c = 10.2, d = 0.11) => en_number(a, b, c, d);
        zeta_score(a = 10.3, b = 0.13, c = 10.2, d = 0.05) => zeta_score(a, b, c, d);
        z_score(a = 10.3, b = 10.2, c = 0.23) => z_score(a, b, c);
        z_prime_score(a = 10.3, b = 10.2, c = 0.23, d = 0.07) => z_prime_score(a, b, c, d);
        degree_of_equivalence(a = 10.3, b = 0.13, c = 10.2, d = 0.05, e = 0.002) =>
            degree_of_equivalence(a, b, c, d, e);
        pairwise_degree_of_equivalence(a = 10.3, b = 0.13, c = 10.2, d = 0.05) =>
            pairwise_degree_of_equivalence(a, b, c, d);
        degree_of_equivalence_to_weighted_mean(a = 10.3, b = 10.2, c = 10.4, d = 0.11, e = 0.07, f = 0.15) =>
            degree_of_equivalence_to_weighted_mean(&[a, b, c], &[d, e, f], 1);
        consistency_chi_square(a = 10.3, b = 10.2, c = 10.4, d = 0.11, e = 0.07, f = 0.15) =>
            consistency_chi_square(&[a, b, c], &[d, e, f]);
        consensus_dersimonian_laird(a = 10.3, b = 10.2, c = 10.4, d = 0.11, e = 0.07, f = 0.15) =>
            consensus_dersimonian_laird(&[a, b, c], &[d, e, f]);
        consensus_mandel_paule(a = 10.3, b = 10.2, c = 10.4, d = 0.11, e = 0.07, f = 0.15) =>
            consensus_mandel_paule(&[a, b, c], &[d, e, f]);
    }
}

#[test]
fn conformity() {
    sweeps! {
        conformity_probability(y = 10.3, u = 0.13, nu = 12.0, lo = 9.5, hi = 11.3) =>
            conformity_probability(y, u, nu, lo, hi);
        nonconformance_probability(y = 10.3, u = 0.13, nu = 12.0, lo = 9.5, hi = 11.3) =>
            nonconformance_probability(y, u, nu, lo, hi);
        acceptance_limits(lo = 9.5, hi = 11.3, u = 0.13, p = 0.95) => acceptance_limits(lo, hi, u, p);
        guard_band_simple(u = 0.27, k = 1.1) => guard_band_simple(u, k);
        acceptance_limits_guarded(lo = 9.5, hi = 11.3, w = 0.17) => acceptance_limits_guarded(lo, hi, w);
        decision_simple(y = 10.3, u = 0.13, lo = 9.5, hi = 11.3) =>
            decision(y, u, lo, hi, DecisionRule::SimpleAcceptance);
        decision_guard_band(y = 10.3, u = 0.13, lo = 9.5, hi = 11.3, w = 0.17) =>
            decision(y, u, lo, hi, DecisionRule::GuardBand(w));
        decision_min_probability(y = 10.3, u = 0.13, lo = 9.5, hi = 11.3, p = 0.95) =>
            decision(y, u, lo, hi, DecisionRule::MinProbability(p));
        measurement_capability_index(lo = 9.5, hi = 11.3, u = 0.13) => measurement_capability_index(lo, hi, u);
        test_uncertainty_ratio(lo = 9.5, hi = 11.3, u = 0.27) => test_uncertainty_ratio(lo, hi, u);
        consumer_risk(y = 10.3, u = 0.23, lo = 9.5, hi = 11.3, al = 9.7, ah = 11.1, um = 0.07) =>
            consumer_risk(y, u, lo, hi, al, ah, um);
        producer_risk(y = 10.3, u = 0.23, lo = 9.5, hi = 11.3, al = 9.7, ah = 11.1, um = 0.07) =>
            producer_risk(y, u, lo, hi, al, ah, um);
    }
}

/// Empty lists and lists of a wrong length give an error, never a panic.
#[test]
fn empty_and_wrong_lengths() {
    let lists: [&[f64]; 5] = [&[], &[1.0], &[1.0, 2.0], &[1.0, 2.0, 3.0], &[1.0; 5]];
    for a in lists {
        for b in lists {
            for c in lists {
                run("combined_standard_uncertainty", &[], || {
                    combined_standard_uncertainty(a, b)
                });
                run("combined_standard_uncertainty_correlated", &[], || {
                    combined_standard_uncertainty_correlated(a, b, c)
                });
                run("combined_standard_uncertainty_covariance", &[], || {
                    combined_standard_uncertainty_covariance(a, b)
                });
                run("effective_degrees_of_freedom", &[], || {
                    effective_degrees_of_freedom(a, b, c)
                });
                run("relative_uncertainty_power_model", &[], || {
                    relative_uncertainty_power_model(a, b, c)
                });
                run("uncertainty_contributions", &[], || {
                    uncertainty_contributions(a, b, &mut [0.0; 2])
                });
                run("contribution_shares", &[], || {
                    contribution_shares(a, b, &mut [0.0; 2])
                });
                run("output_covariance", &[], || {
                    output_covariance(a, 2, b, &mut [0.0; 4])
                });
                run("output_correlation", &[], || {
                    output_correlation(a, 2, &mut [0.0; 4])
                });
                run("type_a_evaluation", &[], || type_a_evaluation(a));
                run("type_a_covariance_of_means", &[], || {
                    type_a_covariance_of_means(a, b)
                });
                run("type_a_correlation", &[], || type_a_correlation(a, b));
                run("consistency_chi_square", &[], || {
                    consistency_chi_square(a, b)
                });
                run("consensus_dersimonian_laird", &[], || {
                    consensus_dersimonian_laird(a, b)
                });
                run("consensus_mandel_paule", &[], || {
                    consensus_mandel_paule(a, b)
                });
                run("degree_of_equivalence_to_weighted_mean", &[], || {
                    degree_of_equivalence_to_weighted_mean(a, b, 0)
                });
                run("mc_summary", &[], || mc_summary(&mut a.to_vec(), 0.95));
                run("sensitivity_coefficients", &[], || {
                    sensitivity_coefficients(
                        &Mixed,
                        a,
                        &mut [Dual::constant(0.0); 2],
                        &mut [0.0; 2].to_vec(),
                    )
                });
                run("second_order_standard_uncertainty", &[], || {
                    second_order_standard_uncertainty(&Mixed, a, b, &mut [Jet::constant(0.0); 2])
                });
                run("mixed_derivatives", &[], || {
                    mixed_derivatives(&Mixed, a, 0, 1, &mut [Jet::constant(0.0); 2])
                });
                run("uncertainty_budget", &[], || {
                    uncertainty_budget(
                        &Mixed,
                        a,
                        b,
                        c,
                        None,
                        0.95,
                        &mut [Dual::constant(0.0); 2],
                        &mut [0.0; 2],
                    )
                });
            }
        }
    }
}

/// The same for the summaries of several variables and the Monte Carlo functions.
#[test]
fn empty_and_wrong_lengths_of_the_simulation() {
    let lists: [&[f64]; 5] = [&[], &[1.0], &[1.0, 2.0], &[1.0, 2.0, 3.0], &[1.0; 5]];
    for a in lists {
        for b in lists {
            for c in lists {
                run("mc_multivariate_summary", &[], || {
                    mc_multivariate_summary(a, 2, &mut [0.0; 2], &mut [0.0; 4])
                });
                run("mc_coverage_region_factor", &[], || {
                    mc_coverage_region_factor(a, 2, b, c, 0.9, &mut [0.0; 10])
                });
                run("monte_carlo_fixed", &[], || {
                    monte_carlo_fixed(
                        &Mixed,
                        &[normal(1.0, 0.1), normal(1.0, 0.1)],
                        &mut Counter(1),
                        0.95,
                        &mut a.to_vec(),
                        &mut b.to_vec(),
                    )
                });
                run("monte_carlo_adaptive", &[], || {
                    monte_carlo_adaptive(
                        &Mixed,
                        &[normal(1.0, 0.1), normal(1.0, 0.1)],
                        &mut Counter(1),
                        0.95,
                        1,
                        &mut a.to_vec(),
                        &mut b.to_vec(),
                    )
                });
                run("monte_carlo_fixed_correlated", &[], || {
                    monte_carlo_fixed_correlated(
                        &Mixed,
                        a,
                        b,
                        &mut Counter(1),
                        0.95,
                        &mut c.to_vec(),
                        &mut [0.0; 10],
                    )
                });
            }
        }
    }
    for m in [0, 1, 2, usize::MAX] {
        run("output_covariance", &[], || {
            output_covariance(&[1.0, 2.0], m, &[1.0; 4], &mut [0.0; 4])
        });
        run("output_correlation", &[], || {
            output_correlation(&[1.0; 4], m, &mut [0.0; 4])
        });
        run("mc_multivariate_summary", &[], || {
            mc_multivariate_summary(&[1.0; 12], m, &mut [0.0; 2], &mut [0.0; 4])
        });
        run("mc_coverage_region_factor", &[], || {
            mc_coverage_region_factor(&[1.0; 12], m, &[1.0; 2], &[1.0; 4], 0.9, &mut [0.0; 10])
        });
    }
}

// not here: error_kind: a function of the C header only; the Rust error is an enum
// not here: error_kind_name: a function of the C header only; the Rust error is an enum
// not here: version: a function of the C header only; the Rust constant is VERSION
// not here: score_class: withdrawn (docs/withdrawn.txt)
// not here: conformity_decision: the C name of `decision`, which has sweeps above
