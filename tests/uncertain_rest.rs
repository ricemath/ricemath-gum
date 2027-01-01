// Written by tools/gen_uncertain_rest.py from tools/uncertain_rest.tsv. Do not edit.
//! Monte Carlo test with a fixed seed for each generated form.
use num_core::measured::Measured;

struct Random(u64);
impl Random {
    fn unit(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        f64::from(u32::try_from((z ^ (z >> 31)) >> 32).unwrap()) / 4_294_967_296.0
    }
    fn normal(&mut self) -> f64 {
        let (a, b) = (1.0 - self.unit(), self.unit());
        libm::sqrt(-2.0 * libm::log(a)) * libm::cos(core::f64::consts::TAU * b)
    }
}

/// Compares each standard deviation with the spread of 4000 samples; 5 % is more than four
/// times the error of the sample.
fn check<const N: usize, const M: usize>(
    name: &str,
    x: [f64; N],
    u: [f64; N],
    f: impl Fn(&[f64; N]) -> [f64; M],
    got: [(f64, f64); M],
) {
    let mut random = Random(20_261_226);
    let centre = f(&x);
    let (mut sum, mut square) = ([0.0; M], [0.0; M]);
    let n = 4000.0;
    for _ in 0..4000 {
        let mut y = x;
        for (a, s) in y.iter_mut().zip(&u) {
            *a += s * random.normal();
        }
        for (j, v) in f(&y).iter().enumerate() {
            let d = v - centre[j];
            sum[j] += d;
            square[j] += d * d;
        }
    }
    for j in 0..M {
        let spread = libm::sqrt((square[j] - sum[j] * sum[j] / n) / (n - 1.0));
        assert_eq!(got[j].0.to_bits(), centre[j].to_bits(), "{name}: value {j}");
        assert!(
            (got[j].1 - spread).abs() <= 0.05 * spread + 1e-300,
            "{name}: result {j}: {} and {spread}",
            got[j].1
        );
    }
}

fn m(v: f64, s: f64) -> Measured<f64> {
    Measured::new(v, s).unwrap()
}

#[test]
fn en_number_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::en_number_u(
        m(10.3, 0.01),
        m(0.2, 0.001),
        m(10.0, 0.01),
        m(0.1, 0.0005),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_gum::comparison::en_number::<f64>(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "en_number",
        [10.3, 0.2, 10.0, 0.1],
        [0.01, 0.001, 0.01, 0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn zeta_score_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::zeta_score_u(
        m(10.3, 0.01),
        m(0.1, 0.0005),
        m(10.0, 0.01),
        m(0.1, 0.0005),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_gum::comparison::zeta_score::<f64>(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "zeta_score",
        [10.3, 0.1, 10.0, 0.1],
        [0.01, 0.0005, 0.01, 0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn z_score_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::z_score_u(m(12.0, 0.01), m(10.0, 0.01), m(0.5, 0.002))
        .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_gum::comparison::z_score::<f64>(*a0, *a1, *a2).unwrap()]
    };
    check(
        "z_score",
        [12.0, 10.0, 0.5],
        [0.01, 0.01, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn z_prime_score_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::z_prime_score_u(
        m(12.0, 0.01),
        m(10.0, 0.01),
        m(0.3, 0.001),
        m(0.4, 0.002),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        [ricemath_gum::comparison::z_prime_score::<f64>(*a0, *a1, *a2, *a3).unwrap()]
    };
    check(
        "z_prime_score",
        [12.0, 10.0, 0.3, 0.4],
        [0.01, 0.01, 0.001, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn degree_of_equivalence_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::degree_of_equivalence_u(
        m(10.3, 0.01),
        m(0.3, 0.001),
        m(10.0, 0.01),
        m(0.4, 0.002),
        m(0.01, 0.0005),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        let r = ricemath_gum::comparison::degree_of_equivalence::<f64>(*a0, *a1, *a2, *a3, *a4)
            .unwrap();
        [r.0, r.1, r.2]
    };
    check(
        "degree_of_equivalence",
        [10.3, 0.3, 10.0, 0.4, 0.01],
        [0.01, 0.001, 0.01, 0.002, 0.0005],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn pairwise_degree_of_equivalence_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::pairwise_degree_of_equivalence_u(
        m(10.3, 0.01),
        m(0.3, 0.001),
        m(10.0, 0.01),
        m(0.4, 0.002),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        let r = ricemath_gum::comparison::pairwise_degree_of_equivalence::<f64>(*a0, *a1, *a2, *a3)
            .unwrap();
        [r.0, r.1, r.2]
    };
    check(
        "pairwise_degree_of_equivalence",
        [10.3, 0.3, 10.0, 0.4],
        [0.01, 0.001, 0.01, 0.002],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn conformity_probability_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::conformity_probability_u(
        m(10.5, 0.02),
        m(0.5, 0.002),
        m(20.0, 0.05),
        m(9.0, 0.01),
        m(12.0, 0.01),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        [
            ricemath_gum::conformity::conformity_probability::<f64>(*a0, *a1, *a2, *a3, *a4)
                .unwrap(),
        ]
    };
    check(
        "conformity_probability",
        [10.5, 0.5, 20.0, 9.0, 12.0],
        [0.02, 0.002, 0.05, 0.01, 0.01],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn nonconformance_probability_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::nonconformance_probability_u(
        m(10.5, 0.02),
        m(0.5, 0.002),
        m(20.0, 0.05),
        m(9.0, 0.01),
        m(12.0, 0.01),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4]: &[f64; 5]| {
        [
            ricemath_gum::conformity::nonconformance_probability::<f64>(*a0, *a1, *a2, *a3, *a4)
                .unwrap(),
        ]
    };
    check(
        "nonconformance_probability",
        [10.5, 0.5, 20.0, 9.0, 12.0],
        [0.02, 0.002, 0.05, 0.01, 0.01],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn acceptance_limits_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::acceptance_limits_u(
        m(9.0, 0.01),
        m(12.0, 0.01),
        m(0.5, 0.002),
        m(0.95, 0.0005),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3]: &[f64; 4]| {
        let r = ricemath_gum::conformity::acceptance_limits::<f64>(*a0, *a1, *a2, *a3).unwrap();
        [r.0, r.1]
    };
    check(
        "acceptance_limits",
        [9.0, 12.0, 0.5, 0.95],
        [0.01, 0.01, 0.002, 0.0005],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn guard_band_simple_u_agrees_with_monte_carlo() {
    let r =
        ricemath_gum::uncertain_rest::guard_band_simple_u(m(1.0, 0.005), m(0.8, 0.002)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_gum::conformity::guard_band_simple::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "guard_band_simple",
        [1.0, 0.8],
        [0.005, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn acceptance_limits_guarded_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::acceptance_limits_guarded_u(
        m(9.0, 0.01),
        m(12.0, 0.01),
        m(0.5, 0.002),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        let r = ricemath_gum::conformity::acceptance_limits_guarded::<f64>(*a0, *a1, *a2).unwrap();
        [r.0, r.1]
    };
    check(
        "acceptance_limits_guarded",
        [9.0, 12.0, 0.5],
        [0.01, 0.01, 0.002],
        f,
        r.map(|r| (r.value, r.std_dev)),
    );
}

#[test]
fn measurement_capability_index_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::measurement_capability_index_u(
        m(9.0, 0.01),
        m(12.0, 0.01),
        m(0.5, 0.002),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_gum::conformity::measurement_capability_index::<f64>(*a0, *a1, *a2).unwrap()]
    };
    check(
        "measurement_capability_index",
        [9.0, 12.0, 0.5],
        [0.01, 0.01, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn test_uncertainty_ratio_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::test_uncertainty_ratio_u(
        m(9.0, 0.01),
        m(12.0, 0.01),
        m(0.5, 0.002),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_gum::conformity::test_uncertainty_ratio::<f64>(*a0, *a1, *a2).unwrap()]
    };
    check(
        "test_uncertainty_ratio",
        [9.0, 12.0, 0.5],
        [0.01, 0.01, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn consumer_risk_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::consumer_risk_u(
        m(10.5, 0.02),
        m(0.5, 0.002),
        m(9.0, 0.01),
        m(12.0, 0.01),
        m(9.5, 0.01),
        m(11.5, 0.01),
        m(0.3, 0.001),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4, a5, a6]: &[f64; 7]| {
        [
            ricemath_gum::conformity::consumer_risk::<f64>(*a0, *a1, *a2, *a3, *a4, *a5, *a6)
                .unwrap(),
        ]
    };
    check(
        "consumer_risk",
        [10.5, 0.5, 9.0, 12.0, 9.5, 11.5, 0.3],
        [0.02, 0.002, 0.01, 0.01, 0.01, 0.01, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn producer_risk_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::producer_risk_u(
        m(10.5, 0.02),
        m(0.5, 0.002),
        m(9.0, 0.01),
        m(12.0, 0.01),
        m(9.5, 0.01),
        m(11.5, 0.01),
        m(0.3, 0.001),
    )
    .unwrap();
    let f = |[a0, a1, a2, a3, a4, a5, a6]: &[f64; 7]| {
        [
            ricemath_gum::conformity::producer_risk::<f64>(*a0, *a1, *a2, *a3, *a4, *a5, *a6)
                .unwrap(),
        ]
    };
    check(
        "producer_risk",
        [10.5, 0.5, 9.0, 12.0, 9.5, 11.5, 0.3],
        [0.02, 0.002, 0.01, 0.01, 0.01, 0.01, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn coverage_factor_trapezoidal_u_agrees_with_monte_carlo() {
    let r =
        ricemath_gum::uncertain_rest::coverage_factor_trapezoidal_u(m(0.95, 0.0005), m(0.6, 0.002))
            .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_gum::coverage::coverage_factor_trapezoidal::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "coverage_factor_trapezoidal",
        [0.95, 0.6],
        [0.0005, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn coverage_probability_trapezoidal_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::coverage_probability_trapezoidal_u(
        m(1.5, 0.005),
        m(0.6, 0.002),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_gum::coverage::coverage_probability_trapezoidal::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "coverage_probability_trapezoidal",
        [1.5, 0.6],
        [0.005, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn coverage_factor_arcsine_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::coverage_factor_arcsine_u(m(0.95, 0.0005)).unwrap();
    let f =
        |[a0]: &[f64; 1]| [ricemath_gum::coverage::coverage_factor_arcsine::<f64>(*a0).unwrap()];
    check(
        "coverage_factor_arcsine",
        [0.95],
        [0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn coverage_factor_u_agrees_with_monte_carlo() {
    let r =
        ricemath_gum::uncertain_rest::coverage_factor_u(m(0.95, 0.0005), m(10.0, 0.05)).unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_gum::coverage::coverage_factor::<f64>(*a0, *a1).unwrap()];
    check(
        "coverage_factor",
        [0.95, 10.0],
        [0.0005, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn expanded_uncertainty_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::expanded_uncertainty_u(
        m(1.0, 0.005),
        m(0.95, 0.0005),
        m(10.0, 0.05),
    )
    .unwrap();
    let f = |[a0, a1, a2]: &[f64; 3]| {
        [ricemath_gum::coverage::expanded_uncertainty::<f64>(*a0, *a1, *a2).unwrap()]
    };
    check(
        "expanded_uncertainty",
        [1.0, 0.95, 10.0],
        [0.005, 0.0005, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn coverage_probability_u_agrees_with_monte_carlo() {
    let r =
        ricemath_gum::uncertain_rest::coverage_probability_u(m(2.0, 0.01), m(10.0, 0.05)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_gum::coverage::coverage_probability::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "coverage_probability",
        [2.0, 10.0],
        [0.01, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn coverage_region_probability_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::coverage_region_probability_u(m(2.0, 0.01), 2).unwrap();
    let f = |[a0]: &[f64; 1]| {
        [ricemath_gum::coverage::coverage_region_probability::<f64>(*a0, 2).unwrap()]
    };
    check(
        "coverage_region_probability",
        [2.0],
        [0.01],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn coverage_region_factor_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::coverage_region_factor_u(m(0.95, 0.0005), 2).unwrap();
    let f =
        |[a0]: &[f64; 1]| [ricemath_gum::coverage::coverage_region_factor::<f64>(*a0, 2).unwrap()];
    check(
        "coverage_region_factor",
        [0.95],
        [0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn normal_cdf_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::normal_cdf_u(m(0.5, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_gum::normal::normal_cdf::<f64>(*a0).unwrap()];
    check("normal_cdf", [0.5], [0.002], f, [(r.value, r.std_dev)]);
}

#[test]
fn normal_quantile_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::normal_quantile_u(m(0.9, 0.0005)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_gum::normal::normal_quantile::<f64>(*a0).unwrap()];
    check(
        "normal_quantile",
        [0.9],
        [0.0005],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn student_t_cdf_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::student_t_cdf_u(m(1.5, 0.005), m(10.0, 0.05)).unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_gum::student_t::student_t_cdf::<f64>(*a0, *a1).unwrap()];
    check(
        "student_t_cdf",
        [1.5, 10.0],
        [0.005, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn student_t_quantile_u_agrees_with_monte_carlo() {
    let r =
        ricemath_gum::uncertain_rest::student_t_quantile_u(m(0.9, 0.0005), m(10.0, 0.05)).unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_gum::student_t::student_t_quantile::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "student_t_quantile",
        [0.9, 10.0],
        [0.0005, 0.05],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn type_b_degrees_of_freedom_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::type_b_degrees_of_freedom_u(m(0.25, 0.001)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_gum::welch::type_b_degrees_of_freedom::<f64>(*a0).unwrap()];
    check(
        "type_b_degrees_of_freedom",
        [0.25],
        [0.001],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn type_b_rectangular_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::type_b_rectangular_u(m(0.5, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_gum::welch::type_b_rectangular::<f64>(*a0).unwrap()];
    check(
        "type_b_rectangular",
        [0.5],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn type_b_triangular_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::type_b_triangular_u(m(0.5, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_gum::welch::type_b_triangular::<f64>(*a0).unwrap()];
    check(
        "type_b_triangular",
        [0.5],
        [0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn type_b_arcsine_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::type_b_arcsine_u(m(0.5, 0.002)).unwrap();
    let f = |[a0]: &[f64; 1]| [ricemath_gum::welch::type_b_arcsine::<f64>(*a0).unwrap()];
    check("type_b_arcsine", [0.5], [0.002], f, [(r.value, r.std_dev)]);
}

#[test]
fn type_b_trapezoidal_u_agrees_with_monte_carlo() {
    let r =
        ricemath_gum::uncertain_rest::type_b_trapezoidal_u(m(0.5, 0.002), m(0.6, 0.002)).unwrap();
    let f =
        |[a0, a1]: &[f64; 2]| [ricemath_gum::welch::type_b_trapezoidal::<f64>(*a0, *a1).unwrap()];
    check(
        "type_b_trapezoidal",
        [0.5, 0.6],
        [0.002, 0.002],
        f,
        [(r.value, r.std_dev)],
    );
}

#[test]
fn type_b_curvilinear_trapezoidal_u_agrees_with_monte_carlo() {
    let r = ricemath_gum::uncertain_rest::type_b_curvilinear_trapezoidal_u(
        m(0.5, 0.002),
        m(0.2, 0.001),
    )
    .unwrap();
    let f = |[a0, a1]: &[f64; 2]| {
        [ricemath_gum::welch::type_b_curvilinear_trapezoidal::<f64>(*a0, *a1).unwrap()]
    };
    check(
        "type_b_curvilinear_trapezoidal",
        [0.5, 0.2],
        [0.002, 0.001],
        f,
        [(r.value, r.std_dev)],
    );
}
