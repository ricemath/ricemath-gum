//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.
//! A tolerance comes from the documented accuracy of the function (the examples of its rustdoc: `1e-13`
//! for the normal quantile, `1e-12` for the region functions), widened one decade for a chain of two calls.

use ricemath_gum::budget::contribution_shares;
use ricemath_gum::comparison::{en_number, z_score, zeta_score};
use ricemath_gum::conformity::{conformity_probability, nonconformance_probability};
use ricemath_gum::coverage::{coverage_factor_trapezoidal, coverage_probability_trapezoidal};
use ricemath_gum::summary::{type_a_correlation, type_a_evaluation};
use ricemath_gum::welch::type_b_rectangular;
use ricemath_gum::*;

const CASES: u32 = 2000;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

impl RandomSource for Random {
    fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// A model with two inputs.
struct Mixed;

impl Model<f64> for Mixed {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] * x[1] + x[0] * x[0]
    }
}

/// A linear model.
struct Linear;

impl Model<f64> for Linear {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] + S::constant(2.0) * x[1]
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs().max(1e-300),
        "{what}: {got:e}, not {want:e}"
    );
}

fn near(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance,
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn the_normal_quantile_inverts_the_cdf_and_the_cdf_is_symmetric() {
    law(1, [(0.001, 0.999)], |[p]| {
        let z = normal_quantile(p).unwrap();
        close("cdf(quantile(p))", normal_cdf(z).unwrap(), p, 1e-12);
    });
    law(2, [(-8.0, 8.0)], |[z]| {
        let sum = normal_cdf(z).unwrap() + normal_cdf(-z).unwrap();
        near("cdf(z) + cdf(-z)", sum, 1.0, 4e-16);
    });
}

#[test]
fn the_t_quantile_inverts_the_cdf_and_the_cdf_is_symmetric() {
    law(3, [(-6.0, 6.0), (2.0, 60.0)], |[t, nu]| {
        let p = student_t_cdf(t, nu).unwrap();
        if (1e-9..1.0 - 1e-9).contains(&p) {
            near(
                "quantile(cdf(t))",
                student_t_quantile(p, nu).unwrap(),
                t,
                1e-8 * t.abs().max(1.0),
            );
        }
    });
    law(4, [(0.0, 8.0), (0.5, 100.0)], |[t, nu]| {
        let sum = student_t_cdf(t, nu).unwrap() + student_t_cdf(-t, nu).unwrap();
        near("cdf(t) + cdf(-t)", sum, 1.0, 1e-14);
    });
}

#[test]
fn the_coverage_factor_inverts_the_coverage_probability() {
    law(5, [(0.5, 0.999), (3.0, 80.0)], |[p, nu]| {
        let k = coverage_factor(p, nu).unwrap();
        close(
            "probability(factor(p))",
            coverage_probability(k, nu).unwrap(),
            p,
            1e-10,
        );
        near(
            "expanded = k u",
            expanded_uncertainty(2.0, p, nu).unwrap(),
            2.0 * k,
            1e-12 * k,
        );
    });
    law(6, [(0.5, 0.99), (0.0, 0.9)], |[p, beta]| {
        let k = coverage_factor_trapezoidal(p, beta).unwrap();
        close(
            "trapezoidal probability(factor(p))",
            coverage_probability_trapezoidal(k, beta).unwrap(),
            p,
            1e-10,
        );
    });
}

#[test]
fn the_combined_uncertainty_scales_and_ignores_the_order() {
    law(
        7,
        [
            (-3.0, 3.0),
            (-3.0, 3.0),
            (0.01, 1.0),
            (0.01, 1.0),
            (0.1, 50.0),
        ],
        |[a, b, c, d, s]| {
            let u = combined_standard_uncertainty(&[a, b], &[c, d]).unwrap();
            let swapped = combined_standard_uncertainty(&[b, a], &[d, c]).unwrap();
            close("order", swapped, u, 1e-15);
            let scaled = combined_standard_uncertainty(&[a, b], &[s * c, s * d]).unwrap();
            close("scale", scaled, s * u, 1e-14);
            let unit =
                combined_standard_uncertainty_correlated(&[a, b], &[c, d], &[1.0, 0.0, 0.0, 1.0])
                    .unwrap();
            close("identity correlation", unit, u, 1e-14);
        },
    );
}

#[test]
fn the_variance_shares_sum_to_one() {
    law(
        8,
        [(0.1, 3.0), (-3.0, -0.1), (0.01, 1.0), (0.01, 1.0)],
        |[a, b, c, d]| {
            let mut shares = [0.0; 2];
            contribution_shares(&[a, b], &[c, d], &mut shares).unwrap();
            near("sum of shares", shares[0] + shares[1], 1.0, 4e-16);
        },
    );
}

#[test]
fn the_type_b_standard_uncertainty_of_a_rectangular_law_is_the_half_width_over_root_three() {
    law(9, [(1e-6, 1e6)], |[h]| {
        close(
            "rectangular",
            type_b_rectangular(h).unwrap(),
            h / 3.0_f64.sqrt(),
            4e-16,
        );
    });
}

#[test]
fn the_scores_are_antisymmetric_and_scale_free() {
    law(
        10,
        [(-50.0, 50.0), (-50.0, 50.0), (0.1, 5.0), (0.1, 5.0)],
        |[x, r, u, v]| {
            let a = zeta_score(x, u, r, v).unwrap();
            let b = zeta_score(r, v, x, u).unwrap();
            near("zeta antisymmetry", a, -b, 1e-12 * a.abs().max(1.0));
            let en = en_number(x, 2.0 * u, r, 2.0 * v).unwrap();
            near(
                "en = zeta / k for k = 2",
                en,
                a / 2.0,
                1e-12 * en.abs().max(1.0),
            );
            let z = z_score(x, r, u).unwrap();
            close(
                "z score scale",
                z_score(3.0 * x, 3.0 * r, 3.0 * u).unwrap(),
                z,
                1e-12,
            );
        },
    );
}

#[test]
fn the_conformity_and_the_nonconformance_probabilities_add_to_one() {
    law(11, [(9.0, 12.0), (0.05, 0.5), (3.0, 60.0)], |[y, u, nu]| {
        let inside = conformity_probability(y, u, nu, 9.5, 11.3).unwrap();
        let outside = nonconformance_probability(y, u, nu, 9.5, 11.3).unwrap();
        assert!((0.0..=1.0).contains(&inside), "probability {inside}");
        near("inside + outside", inside + outside, 1.0, 1e-12);
    });
}

#[test]
fn the_type_a_evaluation_scales_and_the_correlation_is_bounded() {
    law(
        12,
        [
            (-5.0, 5.0),
            (-5.0, 5.0),
            (-5.0, 5.0),
            (-5.0, 5.0),
            (0.1, 40.0),
        ],
        |[a, b, c, d, s]| {
            let one = type_a_evaluation(&[a, b, c, d]).unwrap();
            let more = type_a_evaluation(&[s * a, s * b, s * c, s * d]).unwrap();
            close(
                "scale of the uncertainty",
                more.standard_uncertainty,
                s * one.standard_uncertainty,
                1e-12,
            );
            let r = type_a_correlation(&[a, b, c, d], &[b, c, d * 1.5, a]).unwrap();
            assert!((-1.0 - 1e-12..=1.0 + 1e-12).contains(&r), "correlation {r}");
        },
    );
}

#[test]
fn the_sensitivity_coefficients_match_the_derivatives_and_the_linear_model_has_no_second_order_term()
 {
    law(
        13,
        [(0.1, 5.0), (0.1, 5.0), (0.01, 0.5), (0.01, 0.5)],
        |[a, b, u, v]| {
            let mut c = [0.0; 2];
            let y =
                sensitivity_coefficients(&Mixed, &[a, b], &mut [Dual::constant(0.0); 2], &mut c)
                    .unwrap();
            close("y", y, a * b + a * a, 1e-14);
            close("dy/da", c[0], b + 2.0 * a, 1e-14);
            close("dy/db", c[1], a, 1e-14);
            let mixed =
                mixed_derivatives(&Mixed, &[a, b], 0, 1, &mut [Jet::constant(0.0); 2]).unwrap();
            close("d2y/da db", mixed.d_ij, 1.0, 1e-14);
            let second = second_order_standard_uncertainty(
                &Linear,
                &[a, b],
                &[u, v],
                &mut [Jet::constant(0.0); 2],
            )
            .unwrap();
            close(
                "linear",
                second,
                combined_standard_uncertainty(&[1.0, 2.0], &[u, v]).unwrap(),
                1e-13,
            );
        },
    );
}

#[test]
fn the_draws_stay_in_their_limits_and_a_seed_gives_the_same_draws() {
    law(
        14,
        [(-10.0, 0.0), (0.5, 10.0), (0.0, 1.0)],
        |[low, high, t]| {
            let mode = low + t * (high - low);
            let mut first = Random(99);
            let mut second = Random(99);
            for distribution in [
                Distribution::Rectangular {
                    lower: low,
                    upper: high,
                },
                Distribution::Triangular {
                    lower: low,
                    mode,
                    upper: high,
                },
                Distribution::Arcsine {
                    lower: low,
                    upper: high,
                },
            ] {
                let x = sample(&distribution, &mut first).unwrap();
                assert!((low..=high).contains(&x), "{distribution:?} gave {x}");
                assert_eq!(
                    x.to_bits(),
                    sample(&distribution, &mut second).unwrap().to_bits()
                );
            }
        },
    );
    let mut random = Random(15);
    for _ in 0..CASES {
        let u: f64 = uniform_open(random.next_u64());
        assert!(0.0 < u && u < 1.0, "uniform_open gave {u}");
    }
}

#[test]
fn the_monte_carlo_mean_is_near_the_model_value_and_a_seed_repeats() {
    let mut random = Random(16);
    for _ in 0..20 {
        let (a, b) = (random.number(1.0, 5.0), random.number(1.0, 5.0));
        let inputs = [
            Distribution::Normal {
                mean: a,
                standard_deviation: 0.01,
            },
            Distribution::Normal {
                mean: b,
                standard_deviation: 0.01,
            },
        ];
        let run = |seed| {
            let (mut x, mut values) = ([0.0; 2], [0.0; 2000]);
            monte_carlo_fixed(
                &Linear,
                &inputs,
                &mut Random(seed),
                0.95,
                &mut x,
                &mut values,
            )
            .unwrap()
        };
        let summary = run(77);
        near(
            "mean",
            summary.mean,
            a + 2.0 * b,
            6.0 * 0.0224 / 2000.0_f64.sqrt(),
        );
        assert_eq!(summary.mean.to_bits(), run(77).mean.to_bits());
    }
}
