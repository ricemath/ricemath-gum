//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`) for
//! f64 and f32, and edge, special-value and error-variant tests of the range notes of the specs.
//!
//! The helpers of `tests/common/` read only the fixture files, so this file applies the same bound
//! (`k * eps * scale`, k as in the fixture header) to its own table.
#![cfg(test)]

mod common;
#[path = "common/models.rs"]
mod models;
#[path = "common/rng.rs"]
mod rng;

use models::TestModel;
use ricemath_gum::{budget, combine, dual, jet, second_order, summary, welch};

use ricemath_gum::coverage::{coverage_factor, coverage_probability, expanded_uncertainty};
use ricemath_gum::{
    Error, Float, Scalar, normal_cdf, normal_quantile, student_t_cdf, student_t_quantile,
    type_b_degrees_of_freedom,
};

const TABLE: &str = include_str!("sverif/generated/fresh_points.tsv");

/// The declared fixture-family factors; the original eight retain their bounds.
fn k_of(function: &str) -> f64 {
    match function {
        "type_b_degrees_of_freedom"
        | "combined_standard_uncertainty"
        | "combined_standard_uncertainty_correlated"
        | "combined_standard_uncertainty_covariance"
        | "effective_degrees_of_freedom"
        | "type_b_rectangular"
        | "type_b_triangular"
        | "type_b_arcsine"
        | "type_b_trapezoidal"
        | "type_b_curvilinear_trapezoidal"
        | "mc_summary"
        | "gum_validation"
        | "output_covariance"
        | "output_correlation" => 16.0,
        "normal_cdf"
        | "sensitivity_coefficients"
        | "coverage_region_factor"
        | "coverage_region_probability" => 64.0,
        "mixed_derivatives" | "second_order_standard_uncertainty" => 128.0,
        "uncertainty_contributions"
        | "contribution_shares"
        | "relative_uncertainty_power_model"
        | "type_a_evaluation"
        | "type_a_covariance_of_means"
        | "type_a_correlation" => 8.0,
        "coverage_factor_trapezoidal"
        | "coverage_probability_trapezoidal"
        | "coverage_factor_arcsine" => 32.0,
        _ => 256.0,
    }
}

fn call<T: Float>(function: &str, a: &[T]) -> Result<T, Error> {
    match function {
        "normal_cdf" => normal_cdf(a[0]),
        "normal_quantile" => normal_quantile(a[0]),
        "student_t_cdf" => student_t_cdf(a[0], a[1]),
        "student_t_quantile" => student_t_quantile(a[0], a[1]),
        "coverage_factor" => coverage_factor(a[0], a[1]),
        "coverage_probability" => coverage_probability(a[0], a[1]),
        "expanded_uncertainty" => expanded_uncertainty(a[0], a[1], a[2]),
        "type_b_degrees_of_freedom" => type_b_degrees_of_freedom(a[0]),
        other => panic!("unknown function {other}"),
    }
}

fn call_grouped<T: Float>(name: &str, g: &[Vec<T>]) -> Result<T, Error> {
    let parts: Vec<_> = name.split(':').collect();
    let a = &g[0];
    match parts[0] {
        "combined_standard_uncertainty" => combine::combined_standard_uncertainty(a, &g[1]),
        "combined_standard_uncertainty_correlated" => {
            combine::combined_standard_uncertainty_correlated(a, &g[1], &g[2])
        }
        "combined_standard_uncertainty_covariance" => {
            combine::combined_standard_uncertainty_covariance(a, &g[1])
        }
        "effective_degrees_of_freedom" => welch::effective_degrees_of_freedom(a, &g[1], &g[2]),
        "relative_uncertainty_power_model" => {
            budget::relative_uncertainty_power_model(a, &g[1], &g[2])
        }
        "type_b_rectangular" => welch::type_b_rectangular(a[0]),
        "type_b_triangular" => welch::type_b_triangular(a[0]),
        "type_b_arcsine" => welch::type_b_arcsine(a[0]),
        "type_b_trapezoidal" => welch::type_b_trapezoidal(a[0], a[1]),
        "type_b_curvilinear_trapezoidal" => welch::type_b_curvilinear_trapezoidal(a[0], a[1]),
        "coverage_factor_trapezoidal" => {
            ricemath_gum::coverage::coverage_factor_trapezoidal(a[0], a[1])
        }
        "coverage_probability_trapezoidal" => {
            ricemath_gum::coverage::coverage_probability_trapezoidal(a[0], a[1])
        }
        "coverage_factor_arcsine" => ricemath_gum::coverage::coverage_factor_arcsine(a[0]),
        "coverage_region_probability" => {
            ricemath_gum::coverage::coverage_region_probability(a[0], integer(a[1]))
        }
        "coverage_region_factor" => {
            ricemath_gum::coverage::coverage_region_factor(a[0], integer(a[1]))
        }
        "type_a_covariance_of_means" => summary::type_a_covariance_of_means(a, &g[1]),
        "type_a_correlation" => summary::type_a_correlation(a, &g[1]),
        "type_a_evaluation" | "mc_summary" | "gum_validation" => summary_field(&parts, g),
        "uncertainty_contributions" | "contribution_shares" => {
            let mut out = vec![T::NAN; a.len()];
            let value = if parts[0] == "uncertainty_contributions" {
                budget::uncertainty_contributions(a, &g[1], &mut out)?
            } else {
                budget::contribution_shares(a, &g[1], &mut out)?
            };
            Ok(if parts[1] == "return" {
                value
            } else {
                out[parts[1].parse::<usize>().unwrap()]
            })
        }
        "output_covariance" | "output_correlation" => {
            let m = usize::try_from(integer(g[2][0])).unwrap();
            let mut out = vec![T::NAN; m * m];
            if parts[0] == "output_covariance" {
                combine::output_covariance(a, m, &g[1], &mut out)?;
            } else {
                combine::output_correlation(a, m, &mut out)?;
            }
            Ok(out[parts[1].parse::<usize>().unwrap()])
        }
        "sensitivity_coefficients"
        | "mixed_derivatives"
        | "second_order_standard_uncertainty"
        | "uncertainty_budget" => model_field(&parts, g),
        _ => call(name, a),
    }
}

fn integer<T: Float>(v: T) -> u32 {
    v.to_f64().to_string().parse().unwrap()
}

fn summary_field<T: Float>(parts: &[&str], g: &[Vec<T>]) -> Result<T, Error> {
    let a = &g[0];
    Ok(match parts[0] {
        "type_a_evaluation" => {
            let r = summary::type_a_evaluation(a)?;
            match parts[1] {
                "mean" => r.mean,
                "standard_deviation" => r.standard_deviation,
                "standard_uncertainty" => r.standard_uncertainty,
                "degrees_of_freedom" => r.degrees_of_freedom,
                _ => panic!("unknown Type A field"),
            }
        }
        "mc_summary" => {
            let mut values = a.clone();
            let r = summary::mc_summary(&mut values, g[1][0])?;
            let mut expected: Vec<_> = a.iter().map(|v| v.to_f64()).collect();
            expected.sort_by(f64::total_cmp);
            assert_eq!(
                values
                    .iter()
                    .map(|v| v.to_f64().to_bits())
                    .collect::<Vec<_>>(),
                expected.iter().map(|v| v.to_bits()).collect::<Vec<_>>()
            );
            match parts[1] {
                "mean" => r.mean,
                "standard_uncertainty" => r.standard_uncertainty,
                "symmetric_low" => r.symmetric_low,
                "symmetric_high" => r.symmetric_high,
                "shortest_low" => r.shortest_low,
                "shortest_high" => r.shortest_high,
                _ => panic!("unknown summary field"),
            }
        }
        "gum_validation" => {
            let r = summary::gum_validation(a[0], a[1], a[2], a[3], a[4], integer(g[1][0]))?;
            match parts[1] {
                "d_low" => r.d_low,
                "d_high" => r.d_high,
                "delta" => r.delta,
                "passed" => {
                    if r.passed {
                        T::ONE
                    } else {
                        T::ZERO
                    }
                }
                _ => panic!("unknown validation field"),
            }
        }
        _ => panic!("unknown summary function"),
    })
}

fn model_field<T: Float>(parts: &[&str], g: &[Vec<T>]) -> Result<T, Error> {
    let x = &g[0];
    let model = TestModel::from_name(parts[1]);
    let mut work = vec![
        dual::Dual {
            value: T::NAN,
            derivative: T::NAN
        };
        x.len()
    ];
    let mut c = vec![T::NAN; x.len()];
    match parts[0] {
        "sensitivity_coefficients" => {
            let y = dual::sensitivity_coefficients(&model, x, &mut work, &mut c)?;
            Ok(if parts[2] == "y" {
                y
            } else {
                c[parts[2][1..].parse::<usize>().unwrap()]
            })
        }
        "second_order_standard_uncertainty" => second_order::second_order_standard_uncertainty(
            &model,
            x,
            &g[1],
            &mut vec![jet::Jet::constant(T::NAN); x.len()],
        ),
        "uncertainty_budget" => {
            let b = budget::uncertainty_budget(
                &model, x, &g[1], &g[2], None, g[3][0], &mut work, &mut c,
            )?;
            Ok(match parts[2] {
                "y" => b.y,
                "combined_standard_uncertainty" => b.combined_standard_uncertainty,
                "effective_degrees_of_freedom" => b.effective_degrees_of_freedom,
                "coverage_factor" => b.coverage_factor,
                "expanded_uncertainty" => b.expanded_uncertainty,
                f if f.starts_with('c') => c[f[1..].parse::<usize>().unwrap()],
                _ => panic!("unknown budget field"),
            })
        }
        "mixed_derivatives" => {
            let d = jet::mixed_derivatives(
                &model,
                x,
                parts[2].parse().unwrap(),
                parts[3].parse().unwrap(),
                &mut vec![jet::Jet::constant(T::NAN); x.len()],
            )?;
            Ok(match parts[4] {
                "value" => d.value,
                "d_i" => d.d_i,
                "d_j" => d.d_j,
                "d_ii" => d.d_ii,
                "d_ij" => d.d_ij,
                "d_jj" => d.d_jj,
                "d_iii" => d.d_iii,
                "d_iij" => d.d_iij,
                "d_ijj" => d.d_ijj,
                "d_jjj" => d.d_jjj,
                _ => panic!("unknown derivative field"),
            })
        }
        _ => panic!("unknown model function"),
    }
}

fn require_fields(table: &str) {
    use std::collections::{BTreeMap, BTreeSet};
    let mut groups = BTreeMap::<String, BTreeSet<String>>::new();
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<_> = line.split('\t').collect();
        let Some((prefix, field)) = f[0].rsplit_once(':') else {
            continue;
        };
        groups
            .entry(format!("{prefix}\t{}", f[1]))
            .or_default()
            .insert(field.to_owned());
    }
    for (key, fields) in groups {
        let (prefix, args) = key.split_once('\t').unwrap();
        let function = prefix.split(':').next().unwrap();
        let n = args.split('|').next().unwrap().split(',').count();
        let required = required_fields(function, n, args);
        if required.is_empty() {
            continue;
        }
        assert_eq!(
            fields,
            required.into_iter().collect(),
            "missing/unknown fields: {key}"
        );
    }
}

fn required_fields(function: &str, n: usize, args: &str) -> Vec<String> {
    match function {
        "sensitivity_coefficients" => core::iter::once("y".to_owned())
            .chain((0..n).map(|i| format!("c{i}")))
            .collect(),
        "uncertainty_budget" => [
            "y",
            "combined_standard_uncertainty",
            "effective_degrees_of_freedom",
            "coverage_factor",
            "expanded_uncertainty",
        ]
        .into_iter()
        .map(str::to_owned)
        .chain((0..n).map(|i| format!("c{i}")))
        .collect(),
        "mixed_derivatives" => [
            "value", "d_i", "d_j", "d_ii", "d_ij", "d_jj", "d_iii", "d_iij", "d_ijj", "d_jjj",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        "type_a_evaluation" => [
            "mean",
            "standard_deviation",
            "standard_uncertainty",
            "degrees_of_freedom",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        "mc_summary" => [
            "mean",
            "standard_uncertainty",
            "symmetric_low",
            "symmetric_high",
            "shortest_low",
            "shortest_high",
        ]
        .into_iter()
        .map(str::to_owned)
        .collect(),
        "gum_validation" => ["d_low", "d_high", "delta", "passed"]
            .into_iter()
            .map(str::to_owned)
            .collect(),
        "uncertainty_contributions" | "contribution_shares" => {
            core::iter::once("return".to_owned())
                .chain((0..n).map(|i| i.to_string()))
                .collect()
        }
        "output_covariance" | "output_correlation" => {
            let m: usize = args
                .rsplit('|')
                .next()
                .unwrap()
                .parse::<f64>()
                .unwrap()
                .to_string()
                .parse()
                .unwrap();
            (0..m * m).map(|i| i.to_string()).collect()
        }
        _ => Vec::new(),
    }
}

fn replay_table<T: Float>(table: &str, function: &str) -> usize {
    let mut rows = 0;
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0].split(':').next().unwrap() != function {
            continue;
        }
        rows += 1;
        let groups: Vec<Vec<T>> = f[1]
            .split('|')
            .map(|g| {
                g.split(',')
                    .filter(|v| *v != "-")
                    .map(|v| T::from_f64(v.parse().unwrap()))
                    .collect()
            })
            .collect();
        let o: f64 = f[2].parse().unwrap();
        let scale: f64 = f[3].parse().unwrap();
        assert!(scale.is_finite() && scale >= 0.0, "invalid scale: {line}");
        let y = call_grouped(f[0], &groups).unwrap().to_f64();
        if o.is_infinite() {
            assert_eq!(y.to_bits(), o.to_bits(), "{line}");
        } else {
            assert!(
                o.is_finite() && y.is_finite(),
                "nonfinite value: {line}: {y}"
            );
            let bound = k_of(function) * T::EPSILON.to_f64() * scale;
            assert!(bound.is_finite(), "nonfinite bound: {line}");
            assert!(
                (y - o).abs() <= bound,
                "{}({}): got {y:e}, oracle {o:e}, bound {bound:e}",
                f[0],
                f[1]
            );
        }
    }
    rows
}

fn replay_fresh<T: Float>(function: &str) -> usize {
    let report = common::replay::<T, _>(function, |_, _, args| call(function, args));
    assert!(report.rows > 0);
    replay_table::<T>(TABLE, function)
}

const FUNCTIONS: [&str; 8] = [
    "normal_cdf",
    "normal_quantile",
    "student_t_cdf",
    "student_t_quantile",
    "coverage_factor",
    "coverage_probability",
    "expanded_uncertainty",
    "type_b_degrees_of_freedom",
];

#[test]
fn fresh_points_f64() {
    replay_deterministic::<f64>();
    for f in FUNCTIONS {
        assert!(replay_fresh::<f64>(f) >= 3, "{f}: fewer than 3 rows");
    }
}

#[test]
fn fresh_points_f32() {
    replay_deterministic::<f32>();
    for f in FUNCTIONS {
        assert!(replay_fresh::<f32>(f) >= 3, "{f}: fewer than 3 rows");
    }
}

const DETERMINISTIC: [&str; 28] = [
    "combined_standard_uncertainty",
    "combined_standard_uncertainty_correlated",
    "combined_standard_uncertainty_covariance",
    "effective_degrees_of_freedom",
    "uncertainty_contributions",
    "contribution_shares",
    "relative_uncertainty_power_model",
    "sensitivity_coefficients",
    "mixed_derivatives",
    "second_order_standard_uncertainty",
    "uncertainty_budget",
    "type_a_evaluation",
    "type_a_covariance_of_means",
    "type_a_correlation",
    "type_b_rectangular",
    "type_b_triangular",
    "type_b_arcsine",
    "type_b_trapezoidal",
    "type_b_curvilinear_trapezoidal",
    "mc_summary",
    "gum_validation",
    "coverage_factor_trapezoidal",
    "coverage_probability_trapezoidal",
    "coverage_factor_arcsine",
    "coverage_region_factor",
    "coverage_region_probability",
    "output_covariance",
    "output_correlation",
];

fn replay_deterministic<T: Float>() {
    require_fields(TABLE);
    for function in DETERMINISTIC {
        assert!(
            replay_table::<T>(TABLE, function) >= 3,
            "{function}: missing fresh rows"
        );
    }
}

fn invalid<T: Float>(r: Result<T, Error>, name: &str) -> bool {
    matches!(r, Err(Error::InvalidInput { name: n, .. }) if n == name)
}

fn edges<T: Float>() {
    let nan = T::NAN;
    let inf = T::INFINITY;
    // normal: infinite ends and NaN
    assert_eq!(normal_cdf(-inf).unwrap().to_f64(), 0.0);
    assert_eq!(normal_cdf(inf).unwrap().to_f64(), 1.0);
    assert!(invalid(normal_cdf(nan), "z"));
    assert_eq!(normal_cdf(T::ZERO).unwrap().to_f64(), 0.5);
    for p in [T::ZERO, T::ONE, nan, inf] {
        assert!(invalid(normal_quantile(p), "p"));
    }
    assert_eq!(normal_quantile(T::from_f64(0.5)).unwrap().to_f64(), 0.0);
    // student t: domain of t, nu and p
    assert!(invalid(student_t_cdf(nan, T::from_f64(3.0)), "t"));
    for nu in [T::ZERO, T::from_f64(-1.0), nan, inf] {
        assert!(invalid(student_t_cdf(T::ONE, nu), "nu"));
        assert!(invalid(student_t_quantile(T::from_f64(0.9), nu), "nu"));
    }
    for p in [T::ZERO, T::ONE, nan] {
        assert!(invalid(student_t_quantile(p, T::from_f64(3.0)), "p"));
    }
    edges_coverage::<T>();
}

fn edges_coverage<T: Float>() {
    let nan = T::NAN;
    let inf = T::INFINITY;
    // coverage: nu = +inf is allowed, p and k domains
    assert!(coverage_factor(T::from_f64(0.9), inf).is_ok());
    for p in [T::ZERO, T::ONE, nan] {
        assert!(invalid(coverage_factor(p, T::from_f64(5.0)), "p"));
    }
    assert!(invalid(coverage_factor(T::from_f64(0.9), T::ZERO), "nu"));
    assert!(invalid(
        coverage_probability(T::from_f64(-1.0), T::ONE),
        "k"
    ));
    assert!(invalid(coverage_probability(nan, T::ONE), "k"));
    assert_eq!(
        coverage_probability(inf, T::from_f64(4.0))
            .unwrap()
            .to_f64(),
        1.0
    );
    assert_eq!(
        coverage_probability(T::ZERO, T::from_f64(4.0))
            .unwrap()
            .to_f64(),
        0.0
    );
    assert!(invalid(
        expanded_uncertainty(T::from_f64(-1.0), T::from_f64(0.9), T::ONE),
        "u_c"
    ));
    assert!(invalid(
        expanded_uncertainty(inf, T::from_f64(0.9), T::ONE),
        "u_c"
    ));
    // type B degrees of freedom: zero relative uncertainty gives +inf, negative is invalid
    assert_eq!(
        type_b_degrees_of_freedom(T::ZERO).unwrap().to_f64(),
        f64::INFINITY
    );
    assert!(type_b_degrees_of_freedom(T::from_f64(-0.1)).is_err());
}

#[test]
fn edges_f64() {
    edges::<f64>();
}

#[test]
fn edges_f32() {
    edges::<f32>();
}

fn properties<T: Float>() {
    // symmetry and monotonicity (route P)
    let mut last = -1.0;
    for i in 1..40 {
        let z = T::from_f64(f64::from(i) * 0.25 - 5.0);
        let a = normal_cdf(z).unwrap().to_f64();
        let b = normal_cdf(T::ZERO - z).unwrap().to_f64();
        assert!((a + b - 1.0).abs() <= 8.0 * T::EPSILON.to_f64());
        assert!(a >= last);
        last = a;
    }
    // coverage factor and probability round trip at fresh points
    for (p, nu) in [(0.8731, 3.5), (0.9611, 12.25), (0.9987, 2.5)] {
        let k = coverage_factor(T::from_f64(p), T::from_f64(nu)).unwrap();
        let back = coverage_probability(k, T::from_f64(nu)).unwrap().to_f64();
        assert!((back - T::from_f64(p).to_f64()).abs() <= 1e4 * T::EPSILON.to_f64());
    }
}

#[test]
fn properties_f64() {
    properties::<f64>();
}

#[test]
fn properties_f32() {
    properties::<f32>();
}

#[test]
fn nonfinite_reference_is_rejected() {
    let row = TABLE.lines().find(|line| !line.starts_with('#')).unwrap();
    for column in [2, 3] {
        let mut fields: Vec<_> = row.split('\t').collect();
        fields[column] = "NaN";
        let invalid = fields.join("\t");
        assert!(
            std::panic::catch_unwind(|| replay_table::<f64>(&invalid, fields[0])).is_err(),
            "F3: nonfinite reference column {column} was accepted"
        );
    }
}

#[test]
fn fresh_replay_covers_every_numerical_export() {
    let header = include_str!("../capi/include/ricemath_gum.h");
    let covered: Vec<_> = FUNCTIONS
        .iter()
        .chain(DETERMINISTIC.iter())
        .chain(STOCHASTIC.iter())
        .chain(MULTIVARIATE.iter())
        .copied()
        .collect();
    let mut missing = Vec::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_gum_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap();
        if name != "error_kind" && !name.ends_with("_f32") && !covered.contains(&name) {
            missing.push(name);
        }
    }
    let mut unique = covered.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(missing.len() + unique.len(), 43);
    assert!(missing.is_empty(), "F1: no fresh replay for {missing:?}");
}

// Given fresh seeds in either precision, when stochastic exports run, then independently
// generated word/summary expectations and analytic distribution bounds must hold.
#[test]
fn fresh_stochastic_f64() {
    fresh_stochastic::<f64>();
}

#[test]
fn fresh_stochastic_f32() {
    fresh_stochastic::<f32>();
}

// Given fresh matrices/trials, when multivariate exports run, then every field and region
// order statistic must match the independently generated matrix-inverse oracle.
#[test]
fn fresh_multivariate_f64() {
    fresh_multivariate::<f64>();
}

#[test]
fn fresh_multivariate_f32() {
    fresh_multivariate::<f32>();
}

impl ricemath_gum::RandomSource for rng::SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}

struct Affine;
impl<T: Float> ricemath_gum::Model<T> for Affine {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        if x.len() == 1 {
            x[0]
        } else {
            S::constant(T::TWO) * x[0] - x[1]
        }
    }
}

struct Cycle {
    words: Vec<u64>,
    draws: usize,
}
impl ricemath_gum::RandomSource for Cycle {
    fn next_u64(&mut self) -> u64 {
        let word = self.words[self.draws % self.words.len()];
        self.draws += 1;
        word
    }
}

fn summary_fields<T: Float>(s: ricemath_gum::McSummary<T>) -> Vec<T> {
    vec![
        s.mean,
        s.standard_uncertainty,
        s.symmetric_low,
        s.symmetric_high,
        s.shortest_low,
        s.shortest_high,
    ]
}

fn fresh_check<T: Float>(line: &str, got: &[T]) {
    let fields: Vec<_> = line.split('\t').collect();
    let want: Vec<f64> = fields[2].split(',').map(|v| v.parse().unwrap()).collect();
    let scales: Vec<f64> = fields[3].split(',').map(|v| v.parse().unwrap()).collect();
    assert_eq!(got.len(), want.len());
    assert_eq!(got.len(), scales.len());
    for ((got, want), scale) in got.iter().zip(want).zip(scales) {
        assert!(want.is_finite() && scale.is_finite() && scale >= 0.0);
        assert!(got.is_finite());
        if scale.to_bits() == 0.0_f64.to_bits() {
            assert_eq!(got.to_f64().to_bits(), want.to_bits(), "{line}");
        } else {
            assert!(
                (got.to_f64() - want).abs() <= 256.0 * T::EPSILON.to_f64() * scale,
                "{line}: got {got:?}"
            );
        }
    }
}

fn fresh_lines<T: Float>(function: &str) -> Vec<&'static str> {
    let precision = if T::MANTISSA_DIGITS == 53 { 64 } else { 32 };
    let prefix = format!("{function}:{precision}:");
    TABLE
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect()
}

fn distribution<T: Float>(kind: usize) -> ricemath_gum::Distribution<T> {
    use ricemath_gum::Distribution;
    match kind {
        0 => Distribution::Normal {
            mean: T::from_f64(1.25),
            standard_deviation: T::from_f64(0.75),
        },
        1 => Distribution::Rectangular {
            lower: T::from_f64(-1.5),
            upper: T::from_f64(2.5),
        },
        2 => Distribution::Triangular {
            lower: T::from_f64(-1.5),
            mode: T::from_f64(-0.5),
            upper: T::from_f64(2.5),
        },
        3 => Distribution::Arcsine {
            lower: T::from_f64(-1.5),
            upper: T::from_f64(2.5),
        },
        _ => panic!("unknown distribution"),
    }
}

fn stochastic_case<T: Float>(function: &str, args: &str) -> Vec<T> {
    use ricemath_gum::{monte_carlo_adaptive, monte_carlo_fixed, sample};
    let args: Vec<_> = args.split(',').collect();
    let seed = args[0].parse().unwrap();
    let mut random = rng::SplitMix64::new(seed);
    let mut values = vec![T::ZERO; 257];
    match function {
        "uniform_open" => vec![ricemath_gum::uniform_open(seed)],
        "sample" => vec![sample(&distribution(args[1].parse().unwrap()), &mut random).unwrap()],
        "monte_carlo_fixed" => summary_fields(
            monte_carlo_fixed(
                &Affine,
                &[
                    distribution(1),
                    ricemath_gum::Distribution::Rectangular {
                        lower: T::from_f64(0.25),
                        upper: T::from_f64(2.25),
                    },
                ],
                &mut random,
                T::from_f64(0.75),
                &mut [T::ZERO; 2],
                &mut values,
            )
            .unwrap(),
        ),
        "monte_carlo_adaptive" => {
            let words = (0..10000).map(|_| random.next()).collect();
            let mut cycle = Cycle { words, draws: 0 };
            values.resize(30000, T::NAN);
            let result = monte_carlo_adaptive(
                &Affine,
                &[distribution(1)],
                &mut cycle,
                T::from_f64(0.75),
                1,
                &mut [T::ZERO],
                &mut values,
            )
            .unwrap();
            assert_eq!(cycle.draws, result.trials);
            assert!(values[result.trials..].iter().all(|v| v.is_nan()));
            let mut fields = summary_fields(result.summary);
            fields.extend([
                T::from_u32(u32::try_from(result.trials).unwrap()),
                T::from_u32(u32::try_from(result.batches).unwrap()),
                result.numerical_tolerance,
            ]);
            fields
        }
        "monte_carlo_fixed_correlated" => {
            correlated_case(args[1].parse().unwrap(), &mut random, &mut values)
        }
        _ => panic!("unknown stochastic function {function}"),
    }
}

fn correlated_case<T: Float>(
    case: usize,
    random: &mut rng::SplitMix64,
    values: &mut [T],
) -> Vec<T> {
    let (a, b) = [(0.5, 0.75), (-0.5, 0.75), (0.5, 0.0), (0.0, 0.0)][case];
    let covariance = [b * b, b * a, b * a, a * a + b * b].map(T::from_f64);
    // Rank-one case uses X0 with variance zero: the documented zero-column convention
    // leaves X1's independent variance a^2 (the oracle uses the corresponding independent Z).
    summary_fields(
        ricemath_gum::monte_carlo::monte_carlo_fixed_correlated(
            &Affine,
            &[T::from_f64(1.25), T::from_f64(-0.5)],
            &covariance,
            random,
            T::from_f64(0.75),
            &mut [T::ZERO; 8],
            values,
        )
        .unwrap(),
    )
}

const STOCHASTIC: [&str; 5] = [
    "uniform_open",
    "sample",
    "monte_carlo_fixed",
    "monte_carlo_adaptive",
    "monte_carlo_fixed_correlated",
];
const MULTIVARIATE: [&str; 2] = ["mc_multivariate_summary", "mc_coverage_region_factor"];

fn fresh_stochastic<T: Float>() {
    for function in STOCHASTIC {
        let lines = fresh_lines::<T>(function);
        assert!(!lines.is_empty(), "missing {function}");
        for line in lines {
            let f: Vec<_> = line.split('\t').collect();
            fresh_check(line, &stochastic_case::<T>(function, f[1]));
        }
    }
    student_rank_bounds::<T>();
    adaptive_seeded_bounds::<T>();
}

fn groups<T: Float>(args: &str) -> Vec<Vec<T>> {
    args.split('|')
        .map(|g| {
            g.split(',')
                .map(|s| T::from_f64(s.parse().unwrap()))
                .collect()
        })
        .collect()
}

fn multivariate_case<T: Float>(function: &str, args: &str) -> Vec<T> {
    use ricemath_gum::summary::{mc_coverage_region_factor, mc_multivariate_summary};
    let g = groups::<T>(args);
    let settings: Vec<_> = args.rsplit('|').next().unwrap().split(',').collect();
    // Dimension is an integer decimal generated separately from the numerical buffers.
    let m: usize = settings[0].parse().unwrap();
    let mut out = vec![T::NAN; m * m];
    match function {
        "mc_multivariate_summary" => {
            let mut estimate = vec![T::NAN; m];
            mc_multivariate_summary(&g[0], m, &mut estimate, &mut out).unwrap();
            estimate.extend(out);
            estimate
        }
        "mc_coverage_region_factor" => {
            let q: usize = settings[2].parse().unwrap();
            let mut work = vec![T::NAN; m * m + g[0].len() / m];
            let k = mc_coverage_region_factor(&g[0], m, &g[1], &g[2], g[3][1], &mut work).unwrap();
            // The q-th squared distance is checked too; this catches rank errors directly.
            assert!(
                (work[m * m + q - 1].to_f64() - k.to_f64().powi(2)).abs()
                    <= 16.0 * T::EPSILON.to_f64() * (1.0 + k.to_f64().powi(2))
            );
            vec![k]
        }
        _ => panic!("unknown multivariate function"),
    }
}

fn fresh_multivariate<T: Float>() {
    for function in MULTIVARIATE {
        let prefix = format!("{function}:fresh:");
        let mut count = 0;
        for line in TABLE.lines().filter(|line| line.starts_with(&prefix)) {
            let f: Vec<_> = line.split('\t').collect();
            fresh_check(line, &multivariate_case::<T>(function, f[1]));
            count += 1;
        }
        assert!(count >= 3, "missing {function}");
    }
}

fn student_rank_bounds<T: Float>() {
    use ricemath_gum::{Distribution, sample};
    let mut rows = 0;
    for line in TABLE
        .lines()
        .filter(|s| s.starts_with("sample:student_rank:"))
    {
        let f: Vec<_> = line.split('\t').collect();
        let a: Vec<f64> = f[1].split(',').map(|v| v.parse().unwrap()).collect();
        let probability: f64 = f[2].parse().unwrap();
        let mut random = rng::SplitMix64::new(79031);
        let d = Distribution::StudentT {
            mean: T::from_f64(1.25),
            scale: T::from_f64(0.75),
            degrees_of_freedom: T::from_f64(a[0]),
        };
        let mut below = 0u32;
        for _ in 0..16384 {
            let y = sample(&d, &mut random).unwrap();
            assert!(y.is_finite());
            below += u32::from(y.to_f64() <= 1.25 + 0.75 * a[1]);
        }
        // A Bernoulli indicator has variance p(1-p). Seven standard deviations plus
        // one count bounds each independent CDF rank, even for t with infinite variance.
        let bound = 7.0 * (16384.0 * probability * (1.0 - probability)).sqrt() + 1.0;
        assert!(
            (f64::from(below) - 16384.0 * probability).abs() <= bound,
            "{line}: {below}"
        );
        rows += 1;
    }
    assert_eq!(rows, 12);
}

fn adaptive_seeded_bounds<T: Float>() {
    use ricemath_gum::monte_carlo_adaptive;
    let mut values = vec![T::ZERO; 30000];
    let r = monte_carlo_adaptive(
        &Affine,
        &[distribution(1)],
        &mut rng::SplitMix64::new(29383),
        T::from_f64(0.75),
        1,
        &mut [T::ZERO],
        &mut values,
    )
    .unwrap();
    let n = f64::from(u32::try_from(r.trials).unwrap());
    assert!((r.summary.mean.to_f64() - 0.5).abs() <= 7.0 * (4.0 / (3.0 * n)).sqrt());
    // Uniform(-1.5,2.5): variance=4/3, fourth central moment=16/5.
    let variance_bound = 7.0 * ((3.2 - (n - 3.0) / (n - 1.0) * 16.0 / 9.0) / n).sqrt();
    assert!((r.summary.standard_uncertainty.to_f64().powi(2) - 4.0 / 3.0).abs() <= variance_bound);
    // DKW: P(sup|F_n-F|>e) <= 2 exp(-2 n e^2), with alpha=1e-9.
    let rank_bound = 4.0 * ((2.0_f64 / 1e-9).ln() / (2.0 * n)).sqrt() + 8.0 / n;
    assert!((r.summary.symmetric_low.to_f64() + 1.0).abs() <= rank_bound);
    assert!((r.summary.symmetric_high.to_f64() - 2.0).abs() <= rank_bound);
    assert!(
        (r.summary.shortest_high.to_f64() - r.summary.shortest_low.to_f64() - 3.0).abs()
            <= 2.0 * rank_bound
    );
    // Independent batches cannot satisfy 15-digit stability in this two-batch buffer.
    let error = monte_carlo_adaptive(
        &Affine,
        &[distribution(1)],
        &mut rng::SplitMix64::new(29383),
        T::from_f64(0.75),
        15,
        &mut [T::ZERO],
        &mut values[..20000],
    )
    .unwrap_err();
    assert!(matches!(error, Error::NoConvergence { .. }));
}

/// Documentation review records evidence or a finding; it does not certify doc quality.
#[test]
fn documentation_inventory_has_item_findings() {
    let report = include_str!("../docs/sverif/report.md");
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut count = 0;
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
        let source = std::fs::read_to_string(&path).unwrap();
        let relative = path.strip_prefix(root).unwrap().display().to_string();
        for line in source.lines() {
            let line = line.trim();
            let declaration = [
                "pub fn ",
                "pub struct ",
                "pub enum ",
                "pub trait ",
                "pub const ",
            ]
            .into_iter()
            .find_map(|prefix| line.strip_prefix(prefix));
            if let Some(declaration) = declaration {
                // Sealed is inside a private module, so it is not externally reachable.
                let name = declaration
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .next()
                    .unwrap();
                if name == "Sealed" {
                    continue;
                }
                let key = format!("`{relative}::{name}`");
                let row = report
                    .lines()
                    .find(|row| row.contains(&key))
                    .unwrap_or_else(|| panic!("D6: missing item {key}"));
                for requirement in ["U:", "D:", "M:", "E:", "C:", "F:", "A:"] {
                    assert!(row.contains(requirement), "{key}: missing {requirement}");
                }
                count += 1;
            }
        }
    }
    assert!(
        count > 55,
        "inventory must include types, traits and VERSION"
    );
}

#[test]
fn independent_routes_account_for_every_function_and_precision() {
    let report = include_str!("../docs/sverif/report.md");
    let header = include_str!("../capi/include/ricemath_gum.h");
    let mut count = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_gum_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap();
        if name == "error_kind" || name.ends_with("_f32") {
            continue;
        }
        let key = format!("| `{name}` | f64, f32 |");
        let row = report
            .lines()
            .find(|row| row.starts_with(&key))
            .unwrap_or_else(|| panic!("D7.3: missing route matrix entry {name}"));
        for requirement in ["O:", "X:", "P:"] {
            assert!(row.contains(requirement), "{name}: missing {requirement}");
        }
        assert!(row.contains("tests/"), "{name}: no executable evidence");
        count += 1;
    }
    assert_eq!(count, 43);
    for limitation in [
        "D1.27 remains SKIPPED",
        "no network",
        "read: none",
        "mirror is not an independent method",
        "SciPy regeneration unavailable",
    ] {
        assert!(
            report.contains(limitation),
            "missing limitation: {limitation}"
        );
    }
}

#[test]
fn documentation_accounts_for_members_and_binding_exports() {
    let report = include_str!("../docs/sverif/report.md");
    check_source_members(report);
    let header = include_str!("../capi/include/ricemath_gum.h");
    let row = report
        .lines()
        .find(|line| line.starts_with("| `capi/include/ricemath_gum.h` |"))
        .unwrap();
    for word in header.split(|c: char| !c.is_alphanumeric() && c != '_') {
        if word.starts_with("rm_gum_") || word.starts_with("RM_GUM_") {
            assert!(
                row.contains(&format!("`{word}`")),
                "D6 C binding missing {word}"
            );
        }
    }
    let declarations = include_str!("../wasm/js/gum.d.ts");
    let row = report
        .lines()
        .find(|line| line.starts_with("| `wasm/js/gum.d.ts` |"))
        .unwrap();
    for line in declarations.lines().filter(|line| line.starts_with("  ")) {
        let name = line
            .trim()
            .strip_prefix("readonly ")
            .unwrap_or(line.trim())
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .next()
            .unwrap();
        assert!(
            row.contains(&format!("`{name}`")),
            "D6 JS binding missing {name}"
        );
    }
}

fn check_source_members(report: &str) {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for entry in std::fs::read_dir(root.join("src")).unwrap() {
        let path = entry.unwrap().path();
        let source = std::fs::read_to_string(&path).unwrap();
        let relative = path.strip_prefix(root).unwrap().display().to_string();
        let mut owner = None;
        let mut depth = 0;
        for raw in source.lines() {
            let line = raw.trim();
            if line.starts_with("//") {
                continue;
            }
            if let Some(declaration) = ["pub struct ", "pub enum ", "pub trait "]
                .into_iter()
                .find_map(|prefix| line.strip_prefix(prefix))
            {
                let name = declaration
                    .split(|c: char| !c.is_alphanumeric() && c != '_')
                    .next()
                    .unwrap();
                if name != "Sealed" {
                    owner = Some(format!("`{relative}::{name}` members"));
                }
            } else if let Some(key) = &owner {
                let declaration = line.strip_prefix("pub ").or_else(|| {
                    line.strip_prefix("fn ")
                        .or_else(|| line.strip_prefix("const "))
                });
                let member = declaration
                    .or_else(|| (line.contains(':') || line.ends_with('{')).then_some(line));
                if let Some(member) = member {
                    let name = member
                        .split(|c: char| !c.is_alphanumeric() && c != '_')
                        .next()
                        .unwrap();
                    if !name.is_empty() {
                        let row = report.lines().find(|row| row.contains(key)).unwrap();
                        assert!(row.contains(&format!("`{name}`")), "{key}: missing {name}");
                    }
                }
            }
            if owner.is_some() {
                depth += line.chars().filter(|c| *c == '{').count();
                depth -= line.chars().filter(|c| *c == '}').count();
                if depth == 0 {
                    owner = None;
                }
            }
        }
    }
}
