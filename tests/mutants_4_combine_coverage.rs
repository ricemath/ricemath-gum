//! Exact arithmetic and boundary regressions for propagation and sampling mutants.
#![cfg(test)]
mod common;

use ricemath_gum::combine::{output_correlation, output_covariance};
use ricemath_gum::{Distribution, Dual, Error, Float, Model, RandomSource, Scalar};

struct Identity;
impl<T: Float> Model<T> for Identity {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        x[0]
    }
}

#[test]
fn budget_rejects_each_invalid_probability_and_zero_degrees() {
    for (nu, p, name) in [
        (0.0, 0.5, "nu"),
        (f64::INFINITY, f64::NAN, "p"),
        (f64::INFINITY, f64::NEG_INFINITY, "p"),
        (f64::INFINITY, 0.0, "p"),
        (f64::INFINITY, 1.0, "p"),
        (f64::INFINITY, 2.0, "p"),
    ] {
        let result = ricemath_gum::uncertainty_budget(
            &Identity,
            &[1.0],
            &[1.0],
            &[nu],
            None,
            p,
            &mut [Dual {
                value: 0.0,
                derivative: 0.0,
            }],
            &mut [0.0],
        );
        assert!(matches!(result, Err(Error::InvalidInput { name: actual, .. }) if actual == name));
    }
}

#[test]
fn fourth_dimension_asymmetry_is_rejected() {
    let matrix = [
        1.0_f64, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.5, 0.0, 0.0, 0.0, 1.0,
    ];
    assert!(matches!(
        ricemath_gum::combined_standard_uncertainty_covariance(&[1.0; 4], &matrix),
        Err(Error::InvalidInput { name: "v", .. })
    ));
}

#[test]
fn zero_output_rows_and_zero_input_variance_remain_exact() {
    for (coefficients, variance, expected) in [
        ([0.0_f64, 2.0], 4.0, [0.0, 0.0, 0.0, 16.0]),
        ([2.0, 0.0], 4.0, [16.0, 0.0, 0.0, 0.0]),
        ([2.0, 3.0], 0.0, [0.0; 4]),
    ] {
        let mut out = [99.0; 4];
        output_covariance(&coefficients, 2, &[variance], &mut out).unwrap();
        assert_eq!(out.map(f64::to_bits), expected.map(f64::to_bits));
    }
}

#[test]
fn correlation_checks_every_diagonal_and_uses_its_own_scale() {
    let mut out = [0.0; 9];
    assert!(matches!(
        output_correlation(
            &[4.0_f64, 0.0, 0.0, 0.0, 9.0, 0.0, 0.0, 0.0, 0.0],
            3,
            &mut out
        ),
        Err(Error::NoValue { .. })
    ));
    output_correlation(
        &[4.0, 3.0, -4.0, 3.0, 9.0, 6.0, -4.0, 6.0, 16.0],
        3,
        &mut out,
    )
    .unwrap();
    let expected = [1.0_f64, 0.5, -0.5, 0.5, 1.0, 0.5, -0.5, 0.5, 1.0];
    assert_eq!(out.map(f64::to_bits), expected.map(f64::to_bits));
}

struct Words {
    words: [u64; 4],
    calls: usize,
}
impl RandomSource for Words {
    fn next_u64(&mut self) -> u64 {
        let word = self.words[self.calls % self.words.len()];
        self.calls += 1;
        word
    }
}

#[test]
fn triangular_upper_mode_is_valid_and_consumes_one_word() {
    let mut rng = Words {
        words: [0; 4],
        calls: 0,
    };
    // The smallest f64 uniform is 2^-53. Width and mode offset 2^26
    // make the lower-branch displacement exactly sqrt(1/2).
    let upper = 67_108_864.0_f64;
    let result = ricemath_gum::sample(
        &Distribution::Triangular {
            lower: 0.0,
            mode: upper,
            upper,
        },
        &mut rng,
    )
    .unwrap();
    assert_eq!(result.to_bits(), libm::sqrt(0.5).to_bits());
    assert_eq!(rng.calls, 1);
}

#[test]
fn normal_oracle_replay_covers_both_precisions() {
    let double = common::replay::<f64, _>("normal_quantile", |_, _, a| {
        ricemath_gum::normal_quantile(a[0])
    });
    let single = common::replay::<f32, _>("normal_quantile", |_, _, a| {
        ricemath_gum::normal_quantile(a[0])
    });
    assert!(double.rows > 0 && single.rows > 0);
}

#[test]
fn triangular_join_uses_the_upper_branch_at_equal_probability() {
    let mut rng = Words {
        words: [0; 4],
        calls: 0,
    };
    let mode = 3.0_f64 / 9_007_199_254_740_992.0;
    // At the join the exact quantile is mode; the documented upper branch
    // rounds its subtraction to one ulp of the upper endpoint.
    let result = ricemath_gum::sample(
        &Distribution::Triangular {
            lower: 0.0,
            mode,
            upper: 3.0,
        },
        &mut rng,
    )
    .unwrap();
    assert_eq!(
        result.to_bits(),
        (1.0_f64 / 2_251_799_813_685_248.0).to_bits()
    );
    assert_eq!(rng.calls, 1);
}

#[test]
fn normal_quantile_exact_oracle_cases() {
    for (text, probabilities) in [
        (
            include_str!("fixtures/values.tsv"),
            &[
                "1e-08",
                "0.0001",
                "0.01",
                "0.05",
                "0.1",
                "0.3",
                "0.4",
                "0.5",
                "0.6",
                "0.9",
                "0.95",
                "0.975",
                "0.999",
                "0.9999990463256836",
                "0.9999999999990905",
            ][..],
        ),
        (
            include_str!("fixtures/values_f32.tsv"),
            &[
                "9.99999993922529e-09",
                "0.0010000000474974513",
                "0.10000000149011612",
                "0.4000000059604645",
                "0.5",
                "0.75",
                "0.8999999761581421",
                "0.9900000095367432",
                "0.9998999834060669",
                "0.9999990463256836",
                "9.99999991097579e-38",
            ][..],
        ),
    ] {
        let mut checked = 0;
        for line in text.lines().filter(|l| l.starts_with("normal_quantile\t")) {
            let fields: Vec<_> = line.split('\t').collect();
            if !probabilities.contains(&fields[3]) || fields[4] != "-" {
                continue;
            }
            if text.contains("# file: f64") {
                let p: f64 = fields[3].parse().unwrap();
                let oracle: f64 = fields[6].parse().unwrap();
                assert_eq!(
                    ricemath_gum::normal_quantile(p).unwrap().to_bits(),
                    oracle.to_bits(),
                    "{line}"
                );
            } else {
                let p: f32 = fields[3].parse().unwrap();
                let oracle: f32 = fields[6].parse().unwrap();
                assert_eq!(
                    ricemath_gum::normal_quantile(p).unwrap().to_bits(),
                    oracle.to_bits(),
                    "{line}"
                );
            }
            checked += 1;
        }
        assert_eq!(checked, probabilities.len());
    }
}

#[test]
fn budget_reports_probability_before_correlation_degrees_error() {
    for p in [f64::NAN, f64::NEG_INFINITY, 0.0, 1.0, 2.0] {
        let result = ricemath_gum::uncertainty_budget(
            &Identity,
            &[1.0],
            &[1.0],
            &[1.0],
            Some(&[1.0]),
            p,
            &mut [Dual {
                value: 0.0,
                derivative: 0.0,
            }],
            &mut [0.0],
        );
        assert!(matches!(result, Err(Error::InvalidInput { name: "p", .. })));
    }
    let result = ricemath_gum::uncertainty_budget(
        &Identity,
        &[1.0],
        &[1.0],
        &[0.0],
        Some(&[1.0]),
        0.5,
        &mut [Dual {
            value: 0.0,
            derivative: 0.0,
        }],
        &mut [0.0],
    );
    assert_eq!(
        result.unwrap_err(),
        Error::InvalidInput {
            name: "nu",
            reason: "each value must be positive or positive infinity",
        }
    );
}

#[test]
fn region_solver_matches_independent_oracles() {
    use ricemath_gum::coverage::coverage_region_factor;
    for line in include_str!("data/coverage_region.tsv").lines() {
        let f: Vec<_> = line.split('\t').collect();
        if f.first() != Some(&"coverage_region_factor") || f.get(3) != Some(&"-") {
            continue;
        }
        let p: f64 = f[1].parse().unwrap();
        let m: u32 = f[2].parse().unwrap();
        let oracle: f64 = f[4].parse().unwrap();
        let actual = coverage_region_factor(p, m).unwrap();
        assert!(actual.to_bits().abs_diff(oracle.to_bits()) <= 10, "{line}");
        if m == 20 && f[1] == "0.6827" {
            assert_eq!(actual.to_bits(), oracle.to_bits());
        }
    }
    for p in [36.0_f64 / 1024.0, 32_898.0 / 65_536.0] {
        assert_eq!(
            coverage_region_factor(p, 1).unwrap().to_bits(),
            ricemath_gum::coverage_factor(p, f64::INFINITY)
                .unwrap()
                .to_bits()
        );
    }
}
