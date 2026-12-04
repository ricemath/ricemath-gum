//! Boundary regressions for Student t and Monte Carlo summary mutations.
#![cfg(test)]
mod common;

use ricemath_gum::Error;
use ricemath_gum::student_t::{student_t_cdf, student_t_quantile};
use ricemath_gum::summary::{
    gum_validation, mc_coverage_region_factor, mc_summary, type_a_correlation,
};

#[test]
fn exactly_one_constant_observation_series() {
    for (x, y) in [([1.0_f64, 1.0], [1.0, 3.0]), ([1.0, 3.0], [1.0, 1.0])] {
        assert_eq!(
            type_a_correlation(&x, &y),
            Err(Error::NoValue {
                reason: "a mean has zero uncertainty",
            })
        );
    }
}

#[test]
fn decimal_exponents_with_multiple_digits() {
    for (u, expected) in [(1e-12_f64, 5e-14_f64), (1e12, 5e10)] {
        let result = gum_validation(0.0, 0.0, 0.0, 0.0, u, 2).unwrap();
        assert_eq!(result.delta.to_bits(), expected.to_bits());
        assert!(result.passed);
    }
}

#[test]
fn empirical_rank_zero_is_rejected() {
    let mut work = [7.0_f64; 3];
    assert!(matches!(
        mc_coverage_region_factor(&[0.0_f64, 2.0], 1, &[1.0], &[2.0], 0.1, &mut work),
        Err(Error::InvalidInput { name: "values", .. })
    ));
    assert_eq!(work.map(f64::to_bits), [7.0_f64.to_bits(); 3]);
}

#[test]
fn smallest_valid_interval_and_equal_upper_rank() {
    let result = mc_summary(&mut [0.0_f64, 1.0, 2.0], 1.0 / 3.0).unwrap();
    assert_eq!(result.symmetric_low.to_bits(), 0.0_f64.to_bits());
    assert_eq!(result.symmetric_high.to_bits(), 1.0_f64.to_bits());
    let result = mc_summary(&mut [0.0_f64, 1.0, 2.0, 3.0], 0.75).unwrap();
    assert_eq!(result.symmetric_high.to_bits(), 3.0_f64.to_bits());
}

#[test]
fn cauchy_quantile_bracket_boundaries() {
    // The Cauchy quartiles are exactly +/-1; the upper endpoint must not be
    // treated as an overflowing bracket when its tail equals the target.
    for (p, expected) in [(0.25_f64, -1.0_f64), (0.75, 1.0)] {
        let actual = student_t_quantile(p, 1.0).unwrap();
        assert!((actual - expected).abs() <= 8.0 * f64::EPSILON);
    }
    assert_eq!(
        student_t_cdf(0.0_f64, 1.0).unwrap().to_bits(),
        0.5_f64.to_bits()
    );
    let r = common::replay::<f64, _>("student_t_quantile", |_, _, a| {
        student_t_quantile(a[0], a[1])
    });
    assert!(r.rows > 0);
}

#[test]
fn correctly_rounded_quantile_oracles() {
    let cases = [
        "0.95,0.5",
        "0.995,0.5",
        "0.25,1.5",
        "0.75,1.5",
        "0.995,1.5",
        "0.9999,1.5",
        "0.025,2.0",
        "0.05,2.0",
        "0.9999,2.0",
        "0.05,3.0",
        "0.9999,3.0",
        "1e-10,4.0",
        "0.025,4.0",
        "0.05,4.0",
        "0.95,4.0",
        "0.975,4.0",
        "0.025,5.0",
        "0.975,5.0",
        "0.025,7.5",
        "0.1,7.5",
        "0.9999,7.5",
        "0.001,10.0",
        "0.025,10.0",
        "0.25,10.0",
        "0.75,10.0",
        "0.995,10.0",
        "1e-10,50.0",
        "1e-05,50.0",
        "0.05,50.0",
        "0.95,50.0",
        "0.9999,50.0",
        "0.001,100.0",
        "1e-05,1000.0",
        "0.25,1000.0",
        "0.75,1000.0",
        "1e-05,100000.0",
        "0.995,100000.0",
        "0.9999,100000.0",
        "0.995,10000000.0",
    ];
    let mut checked = 0;
    for line in include_str!("fixtures/values.tsv").lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.first() != Some(&"student_t_quantile") || !cases.contains(&fields[3]) {
            continue;
        }
        let args: Vec<f64> = fields[3].split(',').map(|s| s.parse().unwrap()).collect();
        let expected: f64 = fields[6].parse().unwrap();
        assert_eq!(
            student_t_quantile(args[0], args[1]).unwrap().to_bits(),
            expected.to_bits(),
            "{line}"
        );
        checked += 1;
    }
    assert_eq!(checked, cases.len());
}

#[test]
fn quantile_overflow_reports_no_value() {
    assert!(matches!(
        student_t_quantile(1e-200_f64, 0.5),
        Err(Error::NoValue {
            reason: "quantile overflows"
        })
    ));
    assert!(matches!(
        student_t_quantile(1e-30_f32, 0.5),
        Err(Error::NoValue {
            reason: "quantile overflows"
        })
    ));
}

#[test]
fn cauchy_cdf_at_beta_switch() {
    let got = student_t_cdf(-1.0_f64, 1.0).unwrap();
    assert_eq!(got.to_bits(), 0.25_f64.to_bits());
}

#[test]
fn beta_switch_neighbor_accuracy() {
    for nu in [2.0_f64, 4.0] {
        let center = libm::sqrt(3.0 * nu / (nu + 2.0));
        for bits in [center.to_bits() - 1, center.to_bits(), center.to_bits() + 1] {
            let t = f64::from_bits(bits);
            let h = libm::sqrt(nu + t * t);
            let expected = if nu.to_bits() == 2.0_f64.to_bits() {
                1.0 / (h * (h + t))
            } else {
                4.0 * (2.0 + t / h) / ((h * h) * ((h + t) * (h + t)))
            };
            let got = student_t_cdf(-t, nu).unwrap();
            assert!(
                got.to_bits().abs_diff(expected.to_bits())
                    <= if nu.to_bits() == 2.0_f64.to_bits() {
                        3
                    } else {
                        1
                    }
            );
        }
    }
}

#[test]
fn cauchy_power_bracket_accuracy() {
    for k in 1..=3 {
        let t = 4.0_f64.powi(k);
        let p = student_t_cdf(-t, 1.0).unwrap();
        let expected = -1.0 / libm::tan(core::f64::consts::PI * p);
        let got = student_t_quantile(p, 1.0).unwrap();
        let ulps = got.to_bits().abs_diff(expected.to_bits());
        assert!(ulps <= 2, "k={k}: {got} vs {expected}");
    }
}

#[test]
fn correctly_rounded_large_degree_quantiles() {
    // Independent 85-digit decimal integration of the normal density, plus
    // the finite-nu correction (t^3+t)/(4 nu), puts each root within 0.45 ulp
    // of the exact dyadic t; omitted terms are below 1e-30.
    for (nu, positions) in [
        (1e17_f64, &[41, 55, 66, 95, 133, 186, 201, 264][..]),
        (
            3e17,
            &[
                45, 59, 61, 103, 121, 135, 137, 209, 232, 234, 264, 302, 308, 320, 337, 371, 392,
                398, 405, 415, 426, 430, 451, 466, 476, 478, 483,
            ][..],
        ),
    ] {
        for &k in positions {
            let t = 4.0 + f64::from(k) / 512.0;
            let p = 0.5 * libm::erfc(t * core::f64::consts::FRAC_1_SQRT_2);
            let got = student_t_quantile(p, nu).unwrap();
            assert_eq!((-got).to_bits(), t.to_bits(), "k={k}, nu={nu}");
        }
    }
}
