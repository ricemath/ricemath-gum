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
    Error, Float, Scalar, effective_degrees_of_freedom, normal_cdf, normal_quantile, student_t_cdf,
    student_t_quantile, type_b_degrees_of_freedom,
};

fn table() -> &'static str {
    static TABLE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| repository_file("tests/sverif/generated/fresh_points.tsv").unwrap())
}

fn repository_file(relative: &str) -> Option<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let folder = relative.split('/').next().unwrap();
    if !root.join(folder).is_dir() {
        println!("repository audit skipped: {folder}/ absent from package");
        return None;
    }
    Some(std::fs::read_to_string(root.join(relative)).unwrap())
}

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
        "effective_degrees_of_freedom" => {
            let n = a.len() / 3;
            effective_degrees_of_freedom(&a[..n], &a[n..2 * n], &a[2 * n..])
        }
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

// Exact infinity is a separate contract; subtraction cannot compare infinities.
fn reference_matches(actual: f64, oracle: f64, scale: &str, epsilon: f64, k: f64) -> bool {
    if scale == "exact" {
        return oracle.to_bits() == f64::INFINITY.to_bits() && actual.to_bits() == oracle.to_bits();
    }
    let scale: f64 = scale.parse().unwrap();
    let bound = k * epsilon * scale;
    actual.is_finite()
        && oracle.is_finite()
        && scale.is_finite()
        && scale >= 0.0
        && bound.is_finite()
        && bound >= 0.0
        && (actual - oracle).abs() <= bound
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
        "effective_degrees_of_freedom" => effective_degrees_of_freedom(a, &g[1], &g[2]),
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
        Dual {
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
            &mut vec![Jet::constant(T::NAN); x.len()],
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
                &mut vec![Jet::constant(T::NAN); x.len()],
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
        let y = call_grouped(f[0], &groups).unwrap().to_f64();
        assert!(
            reference_matches(y, o, f[3], T::EPSILON.to_f64(), k_of(function)),
            "{}({}): got {y:e}, oracle {o:e}, scale {}",
            f[0],
            f[1],
            f[3]
        );
    }
    rows
}

fn replay_fresh<T: Float>(function: &str) -> usize {
    let report = common::replay::<T, _>(function, |_, _, args| call(function, args));
    assert!(report.rows > 0);
    replay_table::<T>(table(), function)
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
    require_fields(table());
    for function in DETERMINISTIC {
        assert!(
            replay_table::<T>(table(), function) >= 3,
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
    assert!(invalid(
        type_b_degrees_of_freedom(T::from_f64(-0.1)),
        "relative_uncertainty"
    ));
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

fn corrupt_references<T: Float>() {
    let row = table().lines().find(|line| !line.starts_with('#')).unwrap();
    let function = row.split('\t').next().unwrap();
    assert_eq!(replay_table::<T>(row, function), 1);
    for column in [2, 3] {
        for corrupt in ["NaN", "inf", "-inf"] {
            let mut fields: Vec<_> = row.split('\t').collect();
            fields[column] = corrupt;
            let invalid = fields.join("\t");
            assert!(
                std::panic::catch_unwind(|| replay_table::<T>(&invalid, function)).is_err(),
                "F3: invalid reference column {column} ({corrupt}) was accepted"
            );
        }
    }
    for corrupt in ["-1", "exact"] {
        let mut fields: Vec<_> = row.split('\t').collect();
        fields[3] = corrupt;
        assert!(
            std::panic::catch_unwind(|| replay_table::<T>(&fields.join("\t"), function)).is_err()
        );
    }
}

#[test]
fn nonfinite_reference_is_rejected() {
    corrupt_references::<f64>();
    corrupt_references::<f32>();
    for actual in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert!(!reference_matches(actual, 1.0, "1", f64::EPSILON, 64.0));
    }
    for scale in ["NaN", "inf", "-inf", "-1"] {
        assert!(!reference_matches(1.0, 1.0, scale, f64::EPSILON, 64.0));
    }
    // A finite scale can still overflow the computed bound.
    assert!(!reference_matches(1.0, 1.0, "2", 1.0, f64::MAX));
}

#[test]
fn infinite_degrees_of_freedom_is_exact() {
    let row = table()
        .lines()
        .find(|line| {
            line.starts_with("effective_degrees_of_freedom\t")
                && line.split('\t').nth(1).unwrap().ends_with("|inf,inf,inf")
        })
        .unwrap();
    let fields: Vec<_> = row.split('\t').collect();
    assert_eq!(
        fields[2].parse::<f64>().unwrap().to_bits(),
        f64::INFINITY.to_bits()
    );
    assert_eq!(fields[3], "exact");
    assert_eq!(replay_table::<f64>(row, fields[0]), 1);
    assert_eq!(replay_table::<f32>(row, fields[0]), 1);
    for actual in [f64::NAN, f64::NEG_INFINITY, f64::MAX, 0.0] {
        assert!(!reference_matches(
            actual,
            f64::INFINITY,
            "exact",
            f64::EPSILON,
            256.0
        ));
    }
    for oracle in [f64::NAN, f64::NEG_INFINITY, 1.0] {
        assert!(!reference_matches(
            f64::INFINITY,
            oracle,
            "exact",
            f64::EPSILON,
            256.0
        ));
    }
}

/// C exports of the conformity and comparison tasks. Their reference rows are replayed in
/// `capi/tests/conformity_comparison.rs`, so the fresh-replay and route-matrix scans skip them.
const OWN_REPLAY: [&str; 21] = [
    "acceptance_limits",
    "acceptance_limits_guarded",
    "conformity_decision",
    "conformity_probability",
    "consensus_dersimonian_laird",
    "consensus_mandel_paule",
    "consistency_chi_square",
    "consumer_risk",
    "degree_of_equivalence",
    "degree_of_equivalence_to_weighted_mean",
    "en_number",
    "guard_band_simple",
    "measurement_capability_index",
    "nonconformance_probability",
    "pairwise_degree_of_equivalence",
    "producer_risk",
    "score_class",
    "test_uncertainty_ratio",
    "z_prime_score",
    "z_score",
    "zeta_score",
];

#[test]
fn fresh_replay_covers_every_numerical_export() {
    let Some(header) = repository_file("capi/include/ricemath_gum.h") else {
        return;
    };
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
        if name != "error_kind"
            && !name.ends_with("_f32")
            && !["_ratio", "_i64"].iter().any(|s| {
                name.strip_suffix(s)
                    .is_some_and(|base| header.contains(&format!("rm_gum_{base}(")))
            })
            && !OWN_REPLAY.contains(&name)
            && !covered.contains(&name)
        {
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

impl RandomSource for rng::SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}

struct Affine;
impl<T: Float> Model<T> for Affine {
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
impl RandomSource for Cycle {
    fn next_u64(&mut self) -> u64 {
        let word = self.words[self.draws % self.words.len()];
        self.draws += 1;
        word
    }
}

fn summary_fields<T: Float>(s: McSummary<T>) -> Vec<T> {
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
    table()
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .collect()
}

fn distribution<T: Float>(kind: usize) -> Distribution<T> {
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
                    Distribution::Rectangular {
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
                .filter(|v| *v != "-")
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
        for line in table().lines().filter(|line| line.starts_with(&prefix)) {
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
    for line in table()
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

use ricemath_gum::{
    Budget, Derivatives, Distribution, Dual, Jet, McResult, McSummary, Model, RandomSource,
};

fn same<T: Float>(a: T, b: T) {
    assert_eq!(a.to_f64().to_bits(), b.to_f64().to_bits());
}

struct Expression;
impl<T: Float> Model<T> for Expression {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        let one = S::constant(T::ONE);
        ((x[0].sqrt().ln().exp().powi(2) + x[0].sin() - x[0].cos()) * one) / -(-one)
    }
}

fn float_contract<T: Float + Scalar<T>>() {
    same(T::ZERO, T::from_f64(0.0));
    same(T::ONE, T::from_u32(1));
    same(T::TWO, T::from_u32(2));
    same(T::HALF * T::TWO, T::ONE);
    same(T::PI, T::from_f64(core::f64::consts::PI));
    assert!(T::NAN.is_nan() && !T::NAN.is_finite());
    assert!(!T::INFINITY.is_finite() && T::INFINITY > T::MAX);
    assert!(T::MAX.is_finite() && T::MIN_POSITIVE > T::ZERO);
    same(
        T::ONE + T::EPSILON,
        T::ONE + T::from_f64(2.0_f64.powi(1 - i32::try_from(T::MANTISSA_DIGITS).unwrap())),
    );
    for (got, want) in [
        (Float::abs(-T::TWO), T::TWO),
        (T::ONE.min(T::TWO), T::ONE),
        (T::ONE.max(T::TWO), T::TWO),
        (T::NAN.min(T::ONE), T::ONE),
        (T::NAN.max(T::ONE), T::ONE),
        (T::HALF.floor(), T::ZERO),
        (Float::sqrt(T::from_u32(4)), T::TWO),
        (Float::exp(T::ZERO), T::ONE),
        (T::ZERO.exp_m1(), T::ZERO),
        (Float::ln(T::ONE), T::ZERO),
        (T::ZERO.ln_1p(), T::ZERO),
        (Float::sin(T::ZERO), T::ZERO),
        (Float::cos(T::ZERO), T::ONE),
        (Float::powi(T::TWO, -2), T::from_f64(0.25)),
        (T::from_u32(4).powf(T::HALF), T::TWO),
        (T::ZERO.erf(), T::ZERO),
        (T::ZERO.erfc(), T::ONE),
        (T::ONE.ln_gamma(), T::ZERO),
    ] {
        same(got, want);
    }
}

fn shared_contract<T: Float + Scalar<T>>() {
    float_contract::<T>();
    let x = T::from_f64(2.25);
    let base: T = Expression.eval(&[x]);
    let dual: Dual<T> = Expression.eval(&[Dual {
        value: x,
        derivative: T::ONE,
    }]);
    let jet: Jet<T> = Expression.eval(&[<Jet<T> as Scalar<T>>::constant(x)]);
    same(Scalar::value(base), dual.value);
    same(Scalar::value(jet), base);
    let mut work = [Jet {
        coefficients: [T::ZERO; 10],
    }];
    let d: Derivatives<T> =
        ricemath_gum::mixed_derivatives(&Expression, &[x], 0, 0, &mut work).unwrap();
    same(d.value, base);
    let mut coefficients = [T::ZERO];
    let budget: Budget<T> = ricemath_gum::uncertainty_budget(
        &Expression,
        &[x],
        &[T::HALF],
        &[T::INFINITY],
        None,
        T::HALF,
        &mut [Dual {
            value: T::ZERO,
            derivative: T::ZERO,
        }],
        &mut coefficients,
    )
    .unwrap();
    same(
        budget.expanded_uncertainty,
        budget.coverage_factor * budget.combined_standard_uncertainty,
    );
    let summary: McSummary<T> = ricemath_gum::mc_summary(&mut [T::ONE; 4], T::HALF).unwrap();
    let result = McResult {
        summary,
        trials: 4,
        batches: 1,
        numerical_tolerance: T::ZERO,
    };
    same(result.summary.mean, T::ONE);
    assert_eq!((result.trials, result.batches), (4, 1));
    same(result.numerical_tolerance, T::ZERO);
    let error = Error::InvalidInput {
        name: "x",
        reason: "contract",
    };
    let typed: &dyn core::error::Error = &error;
    assert!(typed.source().is_none());
    assert_eq!(error.to_string(), "invalid input x: contract");
    assert_eq!(
        Error::NoValue { reason: "contract" }.to_string(),
        "no value: contract"
    );
    assert_eq!(
        Error::NoConvergence { reason: "contract" }.to_string(),
        "no convergence: contract"
    );
}

#[test]
fn shared_surface_both_types() {
    shared_contract::<f64>();
    shared_contract::<f32>();
    assert_eq!(ricemath_gum::VERSION, env!("CARGO_PKG_VERSION"));
    assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
    assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
    same(<f32 as Float>::MAX, f32::MAX);
    same(<f64 as Float>::MAX, f64::MAX);
    same(<f32 as Float>::MIN_POSITIVE, f32::MIN_POSITIVE);
    same(<f64 as Float>::MIN_POSITIVE, f64::MIN_POSITIVE);
}

#[test]
fn foreign_float_implementation_is_rejected_by_seal() {
    use std::io::Write;
    use std::process::{Command, Stdio};
    let executable = std::env::current_exe().unwrap();
    let profile = executable
        .ancestors()
        .find(|p| p.join("deps").is_dir() || p.join("build").is_dir())
        .unwrap();
    let mut directories = vec![profile.join("deps")];
    // Cargo may place each unit in build/<crate>/<hash>/out.
    if let Ok(crates) = std::fs::read_dir(profile.join("build")) {
        for entry in crates {
            let path = entry.unwrap().path();
            directories.push(path.join("out"));
            if let Ok(units) = std::fs::read_dir(path) {
                directories.extend(units.map(|u| u.unwrap().path().join("out")));
            }
        }
    }
    let library = directories
        .iter()
        .filter_map(|p| std::fs::read_dir(p).ok())
        .flatten()
        .map(|e| e.unwrap().path())
        .find(|p| {
            p.file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .starts_with("libricemath_gum-")
                && p.extension().is_some_and(|e| e == "rlib")
        })
        .unwrap();
    let mut command = Command::new("rustc");
    // A cross build (`--target T`) puts the rlib under <target-dir>/T/<profile>; rustc must then
    // read it for T, not for the host, or it fails with E0461 before the seal check.
    if let Some(triple) = cross_target_triple(profile, &rustc_target_list()) {
        command.arg("--target").arg(triple);
    }
    for directory in &directories {
        command
            .arg("-L")
            .arg(format!("dependency={}", directory.display()));
    }
    let mut compiler = command
        .args([
            "--edition=2024",
            "--crate-type=lib",
            "--emit=metadata",
            "-o",
        ])
        .arg(std::env::temp_dir().join(format!("sverif-seal-{}.rmeta", std::process::id())))
        .arg("--extern")
        .arg(format!("ricemath_gum={}", library.display()))
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    compiler
        .stdin
        .take()
        .unwrap()
        .write_all(b"struct Foreign; impl ricemath_gum::Float for Foreign {}\n")
        .unwrap();
    let output = compiler.wait_with_output().unwrap();
    let diagnostic = String::from_utf8(output.stderr).unwrap();
    assert!(!output.status.success());
    assert!(diagnostic.contains("Sealed"), "{diagnostic}");
    assert!(diagnostic.contains("sealed trait"), "{diagnostic}");
}

/// The target triples the `rustc` on the path knows.
fn rustc_target_list() -> Vec<String> {
    let output = std::process::Command::new("rustc")
        .args(["--print", "target-list"])
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

/// The triple of a cross build, read from the Cargo layout <target-dir>/<triple>/<profile>;
/// `None` for a host build (<target-dir>/<profile>).
fn cross_target_triple(profile: &std::path::Path, known: &[String]) -> Option<String> {
    let name = profile.parent()?.file_name()?.to_str()?;
    known.iter().any(|t| t == name).then(|| name.to_owned())
}

#[test]
fn seal_check_uses_the_cross_target_triple() {
    use std::path::Path;
    let known = rustc_target_list();
    for triple in [
        "aarch64-unknown-linux-gnu",
        "riscv64gc-unknown-linux-gnu",
        "s390x-unknown-linux-gnu",
    ] {
        let profile = Path::new("/work/target").join(triple).join("debug");
        assert_eq!(
            cross_target_triple(&profile, &known).as_deref(),
            Some(triple)
        );
    }
    assert_eq!(
        cross_target_triple(Path::new("/work/target/debug"), &known),
        None
    );
    assert_eq!(cross_target_triple(Path::new("/debug"), &known), None);
}

struct Word(u64);
impl RandomSource for Word {
    fn next_u64(&mut self) -> u64 {
        self.0
    }
}

fn missing_identities<T: Float>() {
    use ricemath_gum::combine::{output_correlation, output_covariance};
    use ricemath_gum::summary::gum_validation;
    let t = T::from_f64;
    let mut last = T::ZERO;
    for p in [0.25, 0.5, 0.75, 0.9] {
        let p = t(p);
        let k = coverage_factor(p, T::INFINITY).unwrap();
        assert!(k > last);
        same(k, -normal_quantile((T::ONE - p) * T::HALF).unwrap());
        last = k;
    }
    let c = [t(1.5), -T::TWO, T::HALF, t(3.0)];
    let v = [t(4.0), -T::ONE, -T::ONE, t(9.0)];
    let mut covariance = [T::ZERO; 4];
    output_covariance(&c, 2, &v, &mut covariance).unwrap();
    let scales = [T::TWO, t(4.0)];
    let scaled_c = [
        c[0] * scales[0],
        c[1] * scales[0],
        c[2] * scales[1],
        c[3] * scales[1],
    ];
    let mut transformed = [T::ZERO; 4];
    output_covariance(&scaled_c, 2, &v, &mut transformed).unwrap();
    for i in 0..2 {
        for j in 0..2 {
            same(
                transformed[2 * i + j],
                covariance[2 * i + j] * scales[i] * scales[j],
            );
        }
    }
    let mut a = [T::ZERO; 4];
    let mut b = a;
    output_correlation(&covariance, 2, &mut a).unwrap();
    output_correlation(&transformed, 2, &mut b).unwrap();
    for (a, b) in a.into_iter().zip(b) {
        same(a, b);
    }
    for (low, high) in [(t(7.5), t(12.0)), (t(8.0), t(12.5)), (t(8.0), t(12.0))] {
        let a = gum_validation(t(10.0), T::TWO, low, high, T::ONE, 1).unwrap();
        let shifted =
            gum_validation(t(26.0), T::TWO, low + t(16.0), high + t(16.0), T::ONE, 1).unwrap();
        let reflected = gum_validation(t(-10.0), T::TWO, -high, -low, T::ONE, 1).unwrap();
        same(a.d_low, shifted.d_low);
        same(a.d_high, shifted.d_high);
        same(a.d_low, reflected.d_high);
        same(a.d_high, reflected.d_low);
        same(a.delta, shifted.delta);
        same(a.delta, reflected.delta);
        assert_eq!(a.passed, a.d_low <= a.delta && a.d_high <= a.delta);
        assert_eq!(a.passed, shifted.passed);
        assert_eq!(a.passed, reflected.passed);
    }
}

struct Constant;
impl<T: Float> Model<T> for Constant {
    fn eval<S: Scalar<T>>(&self, _x: &[S]) -> S {
        S::constant(T::from_f64(3.0))
    }
}

/// D4.8: one assertion for each named coverage identity.
fn coverage_identities<T: Float>() {
    let t = T::from_f64;
    for p in [0.5, 0.9, 0.99] {
        let p = t(p);
        let mut last = T::INFINITY;
        for nu in [t(1.5), t(3.0), t(10.0), t(100.0), T::INFINITY] {
            let k = coverage_factor(p, nu).unwrap();
            // D4.8 nu: the coverage factor decreases as nu increases.
            assert!(k < last, "D4.8 nu monotonicity");
            last = k;
            // D4.8 inverse: the probability of the factor gives p back.
            let back = coverage_probability(k, nu).unwrap().to_f64();
            let tol = 1e4 * T::EPSILON.to_f64();
            assert!((back - p.to_f64()).abs() <= tol, "D4.8 inverse");
            // D4.8 U scaling: U = k u_c and U(2 u_c) = 2 U(u_c).
            let u = expanded_uncertainty(t(0.75), p, nu).unwrap();
            same(u, k * t(0.75));
            same(expanded_uncertainty(t(1.5), p, nu).unwrap(), T::TWO * u);
        }
        // D4.8 normal limit: nu = inf gives the normal factor and the normal probability.
        let k = coverage_factor(p, T::INFINITY).unwrap();
        same(k, -normal_quantile((T::ONE - p) * T::HALF).unwrap());
        let normal = (T::TWO * normal_cdf(k).unwrap() - T::ONE).to_f64();
        let limit = coverage_probability(k, T::INFINITY).unwrap().to_f64();
        let tol = 16.0 * T::EPSILON.to_f64();
        assert!((limit - normal).abs() <= tol, "D4.8 normal limit");
    }
}

/// D4.9: one assertion for each named budget identity.
fn budget_identities<T: Float>() {
    let t = T::from_f64;
    let dual = Dual {
        value: T::ZERO,
        derivative: T::ZERO,
    };
    let mut c = [T::ZERO; 2];
    let b: Budget<T> = ricemath_gum::uncertainty_budget(
        &Affine,
        &[t(1.25), t(0.5)],
        &[t(0.25), t(0.5)],
        &[T::INFINITY, T::INFINITY],
        None,
        t(0.95),
        &mut [dual, dual],
        &mut c,
    )
    .unwrap();
    // D4.9 U = k u_c.
    same(
        b.expanded_uncertainty,
        b.coverage_factor * b.combined_standard_uncertainty,
    );
    // D4.9 linear model: c equals the model coefficients (2, -1).
    same(c[0], T::TWO);
    same(c[1], -T::ONE);
    // D4.9 linear model: u_c = sqrt((2 * 0.25)^2 + (-1 * 0.5)^2), computed independently.
    let uc = 0.5_f64.sqrt();
    let tol = 8.0 * T::EPSILON.to_f64();
    assert!((b.combined_standard_uncertainty.to_f64() - uc).abs() <= tol);
    // D4.9 infinite nu selects the normal coverage factor.
    assert_eq!(b.effective_degrees_of_freedom.to_f64(), f64::INFINITY);
    same(
        b.coverage_factor,
        coverage_factor(t(0.95), T::INFINITY).unwrap(),
    );
}

/// One D4.10 law: the law, its bounded support, mean, variance, the largest distance from the
/// mean (bounded laws) and the seed.
type Law<T> = (
    Distribution<T>,
    Option<(f64, f64)>,
    f64,
    f64,
    Option<f64>,
    u64,
);

/// The five D4.10 laws with moments derived before sampling.
fn sampling_laws<T: Float>() -> [Law<T>; 5] {
    let t = T::from_f64;
    [
        (
            Distribution::Normal {
                mean: T::ONE,
                standard_deviation: T::TWO,
            },
            None,
            1.0,
            4.0,
            None,
            4101,
        ),
        (
            Distribution::Rectangular {
                lower: t(-1.5),
                upper: t(2.5),
            },
            Some((-1.5, 2.5)),
            0.5,
            16.0 / 12.0,
            Some(2.0),
            4102,
        ),
        (
            Distribution::Triangular {
                lower: T::ZERO,
                mode: T::ONE,
                upper: t(3.0),
            },
            Some((0.0, 3.0)),
            4.0 / 3.0,
            (9.0 + 1.0 - 3.0) / 18.0,
            Some(5.0 / 3.0),
            4103,
        ),
        (
            Distribution::Arcsine {
                lower: -T::ONE,
                upper: t(3.0),
            },
            Some((-1.0, 3.0)),
            1.0,
            2.0,
            Some(2.0),
            4104,
        ),
        (
            Distribution::StudentT {
                mean: T::HALF,
                scale: T::ONE,
                degrees_of_freedom: t(5.0),
            },
            None,
            0.5,
            5.0 / 3.0,
            None,
            4105,
        ),
    ]
}

/// D4.10: support, seed reproduction and moment bounds for each law.
fn sampling_identities<T: Float>() {
    use ricemath_gum::sample;
    let n = 10_000.0_f64;
    for (law, support, mean, var, radius, seed) in sampling_laws::<T>() {
        let draw = |seed: u64| -> Vec<T> {
            let mut rng = rng::SplitMix64::new(seed);
            (0..10_000)
                .map(|_| sample(&law, &mut rng).unwrap())
                .collect()
        };
        let a = draw(seed);
        // D4.10 seed reproduction: the same seed gives the same bits.
        for (x, y) in a.iter().zip(draw(seed)) {
            same(*x, y);
        }
        // D4.10 support: each sample is inside the bounded support.
        if let Some((low, high)) = support {
            let inside = a.iter().all(|x| x.to_f64() >= low && x.to_f64() <= high);
            assert!(inside, "D4.10 support");
        }
        let m = a.iter().map(|x| x.to_f64()).sum::<f64>() / n;
        let s2 = a.iter().map(|x| (x.to_f64() - m).powi(2)).sum::<f64>() / (n - 1.0);
        // D4.10 mean: seven standard errors, derived before sampling.
        assert!((m - mean).abs() <= 7.0 * (var / n).sqrt(), "D4.10 mean {m}");
        // D4.10 variance: bounded laws Var((X-mu)^2) <= R^4, normal 2 sigma^4. The t law
        // (nu = 5) has no finite fourth moment, so the variance bound is inapplicable there.
        let spread = match (radius, &law) {
            (Some(r), _) => Some(r.powi(4)),
            (None, Distribution::Normal { .. }) => Some(2.0 * var * var),
            _ => None,
        };
        if let Some(q) = spread {
            let bound = 7.0 * (q / n).sqrt() + 49.0 * var / n;
            assert!((s2 - var).abs() <= bound, "D4.10 variance {s2}");
        }
    }
}

/// D4.11: `mc_summary` sorts, keeps the mean between the extrema, shortest <= symmetric.
fn summary_identities<T: Float>() {
    let sets: [&[f64]; 3] = [
        &[3.0, -1.0, 7.0, 0.5, 2.0, 2.0, 9.5, -4.0, 1.0, 6.0],
        &[2.0, 2.0, 2.0, 1.0, 1.0, 5.0, 5.0, 5.0, 5.0, 0.0],
        &[0.1, 0.2, 0.15, 0.3, 0.25, 9.0, 0.05, 0.12, 20.0, 0.18],
    ];
    for set in sets {
        let mut values: Vec<T> = set.iter().map(|&x| T::from_f64(x)).collect();
        let s = ricemath_gum::mc_summary(&mut values, T::from_f64(0.8)).unwrap();
        // D4.11 sort: the caller slice is in ascending order after the call.
        assert!(values.windows(2).all(|w| w[0] <= w[1]), "D4.11 sort");
        // D4.11 mean between the extrema.
        let (low, high) = (values[0], values[values.len() - 1]);
        assert!(s.mean >= low && s.mean <= high, "D4.11 mean");
        // D4.11 shortest interval no wider than the symmetric interval.
        let shortest = s.shortest_high - s.shortest_low;
        assert!(
            shortest <= s.symmetric_high - s.symmetric_low,
            "D4.11 width"
        );
    }
}

/// D4.12: determinism, batch multiples and the constant model.
fn monte_carlo_identities<T: Float>() {
    use ricemath_gum::{monte_carlo_adaptive, monte_carlo_fixed};
    let t = T::from_f64;
    let inputs = [Distribution::Rectangular {
        lower: -T::ONE,
        upper: T::ONE,
    }];
    let run = || {
        let mut values = vec![T::ZERO; 2000];
        let mut rng = rng::SplitMix64::new(777);
        monte_carlo_fixed(
            &Affine,
            &inputs,
            &mut rng,
            t(0.9),
            &mut [T::ZERO],
            &mut values,
        )
        .unwrap()
    };
    // D4.12 determinism: the same seed gives the same bits in every field.
    for (a, b) in summary_fields(run()).into_iter().zip(summary_fields(run())) {
        same(a, b);
    }
    let mut values = vec![T::ZERO; 60_000];
    let mut rng = rng::SplitMix64::new(778);
    let r = monte_carlo_adaptive(
        &Affine,
        &inputs,
        &mut rng,
        t(0.75),
        1,
        &mut [T::ZERO],
        &mut values,
    )
    .unwrap();
    // D4.12 batches: trials = batches * m, with m = 10000 for p = 0.75.
    assert_eq!(r.trials, r.batches * 10_000, "D4.12 batch multiple");
    let mut rng = rng::SplitMix64::new(779);
    let c = monte_carlo_adaptive(
        &Constant,
        &inputs,
        &mut rng,
        t(0.75),
        3,
        &mut [T::ZERO],
        &mut values,
    )
    .unwrap();
    // D4.12 constant model: zero uncertainty, the exact value, a stop after two batches.
    assert_eq!(c.summary.standard_uncertainty.to_f64(), 0.0, "D4.12 zero u");
    same(c.summary.mean, t(3.0));
    assert_eq!((c.batches, c.trials), (2, 20_000), "D4.12 two batches");
}

/// D7.4: each Type B negative or out-of-range input returns `InvalidInput` with its declared field.
fn type_b_declared_errors<T: Float>() {
    let neg = T::from_f64(-0.5);
    assert!(invalid(
        type_b_degrees_of_freedom(neg),
        "relative_uncertainty"
    ));
    assert!(invalid(welch::type_b_rectangular(neg), "half_width"));
    assert!(invalid(welch::type_b_triangular(neg), "half_width"));
    assert!(invalid(welch::type_b_arcsine(neg), "half_width"));
    assert!(invalid(
        welch::type_b_trapezoidal(neg, T::HALF),
        "half_width"
    ));
    assert!(invalid(welch::type_b_trapezoidal(T::ONE, neg), "beta"));
    let curvilinear = welch::type_b_curvilinear_trapezoidal;
    assert!(invalid(curvilinear(neg, T::ZERO), "half_width"));
    assert!(invalid(curvilinear(T::ONE, neg), "d"));
}

#[test]
fn identities_both_types() {
    missing_identities::<f64>();
    missing_identities::<f32>();
    coverage_identities::<f64>();
    coverage_identities::<f32>();
    budget_identities::<f64>();
    budget_identities::<f32>();
    sampling_identities::<f64>();
    sampling_identities::<f32>();
    summary_identities::<f64>();
    summary_identities::<f32>();
    monte_carlo_identities::<f64>();
    monte_carlo_identities::<f32>();
}

#[test]
fn type_b_negative_input_declared_errors() {
    type_b_declared_errors::<f64>();
    type_b_declared_errors::<f32>();
}

struct Cubic;
impl<T: Float> Model<T> for Cubic {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        x[0].powi(3)
    }
}
#[test]
fn nonnegative_third_derivative_increases_variance() {
    fn check<T: Float>() {
        let mut work = [Jet {
            coefficients: [T::ZERO; 10],
        }];
        let d = ricemath_gum::mixed_derivatives(&Cubic, &[T::ONE], 0, 0, &mut work).unwrap();
        assert!(d.d_i * d.d_iii > T::ZERO);
        let first = ricemath_gum::combined_standard_uncertainty(&[d.d_i], &[T::HALF]).unwrap();
        let second = ricemath_gum::second_order_standard_uncertainty(
            &Cubic,
            &[T::ONE],
            &[T::HALF],
            &mut work,
        )
        .unwrap();
        // 9/4 + ((6^2)/2 + 3*6)/16 = 9/2. Omitting c*f''' leaves 27/8.
        assert!(
            (second * second - T::from_f64(4.5)).abs()
                <= T::from_u32(16) * T::EPSILON * T::from_f64(4.5)
        );
        assert!(second > first);
    }
    check::<f64>();
    check::<f32>();
}

fn boundary_contract<T: Float>() {
    use ricemath_gum::combine::combined_standard_uncertainty_correlated as correlated;
    use ricemath_gum::combined_standard_uncertainty as combine;
    for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
        for index in 0..2 {
            let mut c = [T::ONE; 2];
            c[index] = bad;
            assert!(invalid(combine(&c, &[-T::ONE; 2]), "c"));
            let mut u = [T::ONE; 2];
            u[index] = bad;
            assert!(invalid(combine(&[T::ONE; 2], &u), "u"));
        }
    }
    assert!(invalid(combine::<T>(&[], &[]), "c"));
    assert!(invalid(combine(&[T::ONE], &[]), "u"));
    assert!(invalid(combine(&[T::ONE], &[-T::ONE]), "u"));
    for c in [-T::ZERO, T::ZERO, -T::ONE, T::MIN_POSITIVE, T::MAX] {
        same(combine(&[c], &[T::ONE]).unwrap(), c.abs());
    }
    assert!(matches!(
        combine(&[T::MAX; 2], &[T::ONE; 2]),
        Err(Error::NoValue { .. })
    ));
    for r in [
        vec![],
        vec![T::ONE; 3],
        vec![T::TWO, T::ZERO, T::ZERO, T::ONE],
        vec![T::ONE, T::HALF, T::ZERO, T::ONE],
        vec![T::ONE, T::TWO, T::TWO, T::ONE],
        vec![T::ONE, T::NAN, T::NAN, T::ONE],
    ] {
        assert!(invalid(correlated(&[T::ONE; 2], &[T::ONE; 2], &r), "r"));
    }
}

fn scaled_boundaries<T: Float>() {
    use ricemath_gum::combine::combined_standard_uncertainty_covariance as covariance;
    use ricemath_gum::{
        combined_standard_uncertainty as combine, effective_degrees_of_freedom as welch,
    };
    let t = T::from_f64;
    let near = T::ONE + T::EPSILON;
    same(
        covariance(&[T::ONE, -T::ONE], &[T::ONE, near, near, T::ONE]).unwrap(),
        T::ZERO,
    );
    assert!(matches!(
        covariance(&[T::ONE, -T::ONE], &[T::ONE, T::TWO, T::TWO, T::ONE]),
        Err(Error::NoValue { .. })
    ));
    let tiny = T::MIN_POSITIVE;
    same(combine(&[T::ONE], &[tiny]).unwrap(), tiny);
    same(welch(&[T::ONE], &[tiny], &[t(8.0)]).unwrap(), t(8.0));
    for nu in [T::ZERO, -T::ZERO, -T::ONE, T::NAN, -T::INFINITY] {
        assert!(invalid(welch(&[T::ONE], &[T::ONE], &[nu]), "nu"));
    }
    assert!(matches!(
        welch(&[T::ZERO], &[T::ONE], &[T::ONE]),
        Err(Error::NoValue { .. })
    ));
    same(
        welch(&[T::ONE], &[T::ONE], &[T::INFINITY]).unwrap(),
        T::INFINITY,
    );
    assert!(matches!(
        type_b_degrees_of_freedom(tiny),
        Err(Error::NoValue { .. })
    ));
    same(student_t_cdf(-T::INFINITY, T::ONE).unwrap(), T::ZERO);
    same(student_t_cdf(T::INFINITY, T::ONE).unwrap(), T::ONE);
    assert!(invalid(student_t_cdf(T::NAN, T::ZERO), "t"));
    assert!(invalid(student_t_quantile(T::ZERO, T::ZERO), "p"));
    // Retained-bit boundaries of the exact midpoint uniform map.
    let shift = 65 - T::MANTISSA_DIGITS;
    let step = 1_u64 << shift;
    let first = ricemath_gum::uniform_open::<T>(0);
    let next = ricemath_gum::uniform_open::<T>(step);
    same(ricemath_gum::uniform_open::<T>(step - 1), first);
    same(ricemath_gum::uniform_open::<T>(step + 1), next);
    same(next, first * t(3.0));
    assert!(first > T::ZERO && ricemath_gum::uniform_open::<T>(u64::MAX) < T::ONE);
}

#[test]
fn boundaries_both_types() {
    boundary_contract::<f64>();
    boundary_contract::<f32>();
    scaled_boundaries::<f64>();
    scaled_boundaries::<f32>();
}

fn distribution_fields<T: Float>() {
    let (z, o, nan) = (T::ZERO, T::ONE, T::NAN);
    for (distribution, field) in [
        (
            Distribution::Normal {
                mean: nan,
                standard_deviation: -o,
            },
            "mean",
        ),
        (
            Distribution::Normal {
                mean: z,
                standard_deviation: -o,
            },
            "standard_deviation",
        ),
        (
            Distribution::Rectangular {
                lower: nan,
                upper: nan,
            },
            "lower",
        ),
        (Distribution::Rectangular { lower: z, upper: z }, "upper"),
        (Distribution::Arcsine { lower: z, upper: z }, "upper"),
        (
            Distribution::Triangular {
                lower: nan,
                mode: nan,
                upper: nan,
            },
            "lower",
        ),
        (
            Distribution::Triangular {
                lower: z,
                mode: -o,
                upper: nan,
            },
            "mode",
        ),
        (
            Distribution::Triangular {
                lower: z,
                mode: z,
                upper: z,
            },
            "upper",
        ),
        (
            Distribution::StudentT {
                mean: nan,
                scale: -o,
                degrees_of_freedom: z,
            },
            "mean",
        ),
        (
            Distribution::StudentT {
                mean: z,
                scale: -o,
                degrees_of_freedom: z,
            },
            "scale",
        ),
        (
            Distribution::StudentT {
                mean: z,
                scale: z,
                degrees_of_freedom: z,
            },
            "degrees_of_freedom",
        ),
    ] {
        assert!(invalid(
            ricemath_gum::sample(&distribution, &mut Word(1 << 62)),
            field
        ));
    }
}

fn degenerate_distributions<T: Float>() {
    let z = T::ZERO;
    let o = T::ONE;
    same(
        ricemath_gum::sample(
            &Distribution::Normal {
                mean: o,
                standard_deviation: z,
            },
            &mut Word(1 << 62),
        )
        .unwrap(),
        o,
    );
    for nu in [T::HALF, o, T::TWO] {
        same(
            ricemath_gum::sample(
                &Distribution::StudentT {
                    mean: o,
                    scale: z,
                    degrees_of_freedom: nu,
                },
                &mut Word(1 << 62),
            )
            .unwrap(),
            o,
        );
    }
    for mode in [z, o] {
        let got = ricemath_gum::sample(
            &Distribution::Triangular {
                lower: z,
                mode,
                upper: o,
            },
            &mut Word(1 << 62),
        )
        .unwrap();
        assert!(got >= z && got <= o);
    }
}
#[test]
fn distribution_parameter_order_both_types() {
    distribution_fields::<f64>();
    distribution_fields::<f32>();
    degenerate_distributions::<f64>();
    degenerate_distributions::<f32>();
}

#[test]
fn target_rounding_changes_contract_boundary() {
    let p = 1.0 - f64::from(f32::EPSILON) / 4.0;
    assert!(normal_quantile(p).is_ok());
    let single: f32 = Float::from_f64(p);
    assert!(invalid(normal_quantile(single), "p"));
    let width = f64::from(f32::MAX) * 2.0;
    assert!(welch::type_b_rectangular(width).is_ok());
    assert!(invalid(
        welch::type_b_rectangular(<f32 as Float>::from_f64(width)),
        "half_width"
    ));
    let tiny = f64::from(f32::from_bits(1));
    same(
        ricemath_gum::combined_standard_uncertainty(&[1.0_f32], &[f32::from_bits(1)]).unwrap(),
        f32::from_bits(1),
    );
    same(
        ricemath_gum::combined_standard_uncertainty(&[1.0_f64], &[tiny]).unwrap(),
        tiny,
    );
}

struct Negative;
impl Model<f64> for Negative {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        x[0] - x[0].powi(3)
    }
}
#[test]
fn derivative_and_mc_boundaries() {
    use ricemath_gum::{mixed_derivatives, sensitivity_coefficients};
    let mut jets = [Jet {
        coefficients: [0.0_f64; 10],
    }];
    for (x, i, j, name) in [
        (&[][..], 0, 0, "x"),
        (&[f64::NAN][..], 0, 0, "x"),
        (&[1.0][..], 1, 1, "i"),
        (&[1.0][..], 0, 1, "j"),
    ] {
        assert!(
            matches!(mixed_derivatives(&Cubic, x, i, j, &mut jets), Err(Error::InvalidInput { name: got, .. }) if got == name)
        );
    }
    assert!(matches!(
        mixed_derivatives(&Cubic, &[1.0], 0, 0, &mut []),
        Err(Error::InvalidInput { name: "work", .. })
    ));
    for x in [f64::MAX, f64::INFINITY, f64::NEG_INFINITY] {
        let result = sensitivity_coefficients(
            &Cubic,
            &[x],
            &mut [Dual {
                value: 0.0,
                derivative: 0.0,
            }],
            &mut [0.0],
        );
        if x.is_finite() {
            assert!(matches!(result, Err(Error::NoValue { .. })));
        } else {
            assert!(invalid(result, "x"));
        }
    }
    assert!(matches!(
        ricemath_gum::second_order_standard_uncertainty(&Negative, &[0.0], &[1.0], &mut jets),
        Err(Error::NoValue {
            reason: "the second-order variance is negative"
        })
    ));
}

#[test]
fn mc_digit_and_model_boundaries() {
    use ricemath_gum::{monte_carlo_adaptive, monte_carlo_fixed};
    let inputs = [Distribution::Normal {
        mean: 1.0_f64,
        standard_deviation: 0.0,
    }];
    assert!(matches!(
        monte_carlo_fixed(
            &Cubic,
            &inputs,
            &mut Word(1 << 62),
            0.5,
            &mut [],
            &mut [0.0; 4]
        ),
        Err(Error::InvalidInput { name: "x", .. })
    ));
    for digits in [0, 16] {
        assert!(matches!(
            monte_carlo_adaptive(
                &Cubic,
                &inputs,
                &mut Word(1 << 62),
                0.5,
                digits,
                &mut [0.0],
                &mut []
            ),
            Err(Error::InvalidInput {
                name: "significant_digits",
                ..
            })
        ));
    }
    for digits in [1, 15] {
        let r = monte_carlo_adaptive(
            &Cubic,
            &inputs,
            &mut Word(1 << 62),
            0.5,
            digits,
            &mut [0.0],
            &mut vec![0.0; 20_000],
        )
        .unwrap();
        assert_eq!((r.trials, r.batches), (20_000, 2));
        same(r.summary.standard_uncertainty, 0.0);
    }
    assert!(matches!(
        monte_carlo_fixed(
            &Cubic,
            &[Distribution::Normal {
                mean: f64::MAX,
                standard_deviation: 0.0
            }],
            &mut Word(1 << 62),
            0.5,
            &mut [0.0],
            &mut [0.0; 4]
        ),
        Err(Error::NoValue { .. })
    ));
}

#[test]
fn adaptive_adjacent_probability_batches() {
    // PLAN's integer multiple is stricter than the spec's max(10000,100/(1-p)) shorthand.
    // Each case states the rule it proves: "both" = the PLAN batch c*10000 equals the
    // spec shorthand ceil(max(10000, 100/(1-p))); "PLAN" = only the PLAN integer-multiple
    // rule gives the observed batch, and the shorthand would give a smaller count.
    for (center, rules) in [
        (0.99_f64, ["both", "both", "PLAN"]),
        (0.995, ["both", "both", "PLAN"]),
    ] {
        for (bits, rule) in (center.to_bits() - 1..=center.to_bits() + 1).zip(rules) {
            let p = f64::from_bits(bits);
            let shorthand = (100.0 / (1.0 - p)).max(10_000.0).ceil();
            let c = (1..=4)
                .find(|c| f64::from(10_000 * c) * (1.0 - p) >= 100.0)
                .unwrap();
            let batch = usize::try_from(c).unwrap() * 10_000;
            let r = ricemath_gum::monte_carlo_adaptive(
                &Cubic,
                &[Distribution::Normal {
                    mean: 1.0_f64,
                    standard_deviation: 0.0,
                }],
                &mut Word(1 << 62),
                p,
                1,
                &mut [0.0],
                &mut vec![0.0; batch * 2],
            )
            .unwrap();
            assert_eq!((r.trials, r.batches), (batch * 2, 2));
            let batch_f = f64::from(10_000 * c);
            let agree = (batch_f - shorthand).abs() < 0.5;
            assert_eq!(agree, rule == "both", "p={p:e}: rule {rule}");
            assert!(
                batch_f >= shorthand,
                "PLAN batch is never below the shorthand"
            );
        }
    }
}

struct Spread;
impl<T: Float> Model<T> for Spread {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        x[0]
    }
}

fn err_name<T>(r: &Result<T, Error>) -> &'static str {
    match r {
        Err(Error::InvalidInput { name, .. }) => name,
        Err(Error::NoValue { .. }) => "NoValue",
        Err(Error::NoConvergence { .. }) => "NoConvergence",
        Err(_) => "other",
        Ok(_) => "ok",
    }
}

const fn no_value<T>(r: &Result<T, Error>) -> bool {
    matches!(r, Err(Error::NoValue { .. }))
}

fn as_error(e: &dyn core::error::Error) -> String {
    e.to_string()
}

/// R3 conjunct map, D3.3, D3.10 and D3.15 (see report "D3 conjunct map").
fn missing_conjuncts_argument_order<T: Float>() {
    use ricemath_gum::coverage::coverage_factor_trapezoidal;
    use ricemath_gum::summary::gum_validation;
    use ricemath_gum::welch::{type_b_curvilinear_trapezoidal, type_b_trapezoidal};
    use ricemath_gum::{combined_standard_uncertainty as combine, effective_degrees_of_freedom};
    let (z, o, nan) = (T::ZERO, T::ONE, T::NAN);
    let t = T::from_f64;
    // D3.3: two invalid arguments report the first in argument order.
    assert!(invalid(combine(&[nan], &[nan]), "c"));
    assert!(invalid(
        effective_degrees_of_freedom(&[nan], &[-o], &[z]),
        "c"
    ));
    assert!(invalid(
        effective_degrees_of_freedom(&[o], &[-o], &[z]),
        "u"
    ));
    assert!(invalid(coverage_factor_trapezoidal(z, t(2.0)), "p"));
    assert!(invalid(type_b_trapezoidal(z, t(2.0)), "beta"));
    assert!(invalid(type_b_curvilinear_trapezoidal(z, o), "d"));
    let g = gum_validation(nan, -o, nan, nan, z, 0);
    assert!(matches!(g, Err(Error::InvalidInput { name: "y", .. })));
    // D3.10: invalid c/u for Welch.
    assert!(invalid(
        effective_degrees_of_freedom(&[nan], &[o], &[o]),
        "c"
    ));
    assert!(invalid(
        effective_degrees_of_freedom(&[o], &[nan], &[o]),
        "u"
    ));
    // D3.15: insufficient values and invalid p.
    assert!(matches!(
        ricemath_gum::mc_summary(&mut [o], t(0.5)),
        Err(Error::InvalidInput { name: "values", .. })
    ));
    for p in [z, o, nan] {
        assert!(matches!(
            ricemath_gum::mc_summary(&mut [z, o, t(2.0)], p),
            Err(Error::InvalidInput { name: "p", .. })
        ));
    }
}

/// R3 conjunct map, D3.18 (see report "D3 conjunct map").
fn missing_conjuncts_type_a_b<T: Float>() {
    use ricemath_gum::summary::{
        type_a_correlation, type_a_covariance_of_means, type_a_evaluation,
    };
    use ricemath_gum::welch::{type_b_curvilinear_trapezoidal, type_b_trapezoidal};
    let (z, o, nan) = (T::ZERO, T::ONE, T::NAN);
    let t = T::from_f64;
    // D3.18: Type A lengths, constants and pairs; Type B beta and d endpoints.
    assert_eq!(err_name(&type_a_evaluation::<T>(&[])), "values");
    assert_eq!(err_name(&type_a_evaluation(&[o])), "values");
    assert_eq!(err_name(&type_a_evaluation(&[nan, o])), "values");
    assert!(type_a_evaluation(&[o, t(2.0)]).is_ok());
    same(type_a_covariance_of_means(&[o, o], &[o, o]).unwrap(), z);
    assert!(no_value(&type_a_correlation(&[o, o], &[o, t(2.0)])));
    assert_eq!(err_name(&type_a_correlation(&[o, t(2.0)], &[o])), "y");
    for beta in [z, o] {
        assert!(type_b_trapezoidal(o, beta).is_ok());
    }
    for beta in [-T::EPSILON, o + T::EPSILON, nan] {
        assert!(invalid(type_b_trapezoidal(o, beta), "beta"));
    }
    for d in [z, o] {
        assert!(type_b_curvilinear_trapezoidal(o, d).is_ok());
    }
    for d in [-T::EPSILON, o + T::EPSILON] {
        assert!(invalid(type_b_curvilinear_trapezoidal(o, d), "d"));
    }
}

/// R3 conjunct map, D3.19 (see report "D3 conjunct map").
fn missing_conjuncts_budget<T: Float>() {
    use ricemath_gum::budget::{
        contribution_shares, relative_uncertainty_power_model, uncertainty_contributions,
    };
    let (z, o) = (T::ZERO, T::ONE);
    // D3.19: zero x, zero combined uncertainty and unequal inputs.
    assert!(invalid(
        relative_uncertainty_power_model(&[o], &[z], &[o]),
        "x"
    ));
    assert!(no_value(&contribution_shares(&[z], &[o], &mut [z])));
    assert_eq!(
        err_name(&uncertainty_contributions(&[o], &[o, o], &mut [z])),
        "u"
    );
    assert_eq!(
        err_name(&uncertainty_contributions(&[o], &[o], &mut [])),
        "out"
    );
    same(uncertainty_contributions(&[z], &[o], &mut [o]).unwrap(), z);
}

/// R3 conjunct map, D3.20 and D3.21 (see report "D3 conjunct map").
fn missing_conjuncts_coverage<T: Float>() {
    use ricemath_gum::coverage::{
        coverage_factor_trapezoidal, coverage_probability_trapezoidal, coverage_region_factor,
        coverage_region_probability,
    };
    let (z, o, nan, inf) = (T::ZERO, T::ONE, T::NAN, T::INFINITY);
    let p9 = T::from_f64(0.9);
    // D3.20: trapezoidal beta [0,1], p (0,1), k >= 0, infinite k gives one.
    for beta in [z, o] {
        assert!(coverage_factor_trapezoidal(p9, beta).is_ok());
    }
    for beta in [-T::EPSILON, o + T::EPSILON] {
        assert!(invalid(coverage_factor_trapezoidal(p9, beta), "beta"));
        assert!(invalid(coverage_probability_trapezoidal(o, beta), "beta"));
    }
    for p in [z, o, nan] {
        assert!(invalid(coverage_factor_trapezoidal(p, T::HALF), "p"));
    }
    assert!(invalid(coverage_probability_trapezoidal(-o, T::HALF), "k"));
    same(coverage_probability_trapezoidal(inf, T::HALF).unwrap(), o);
    // D3.21: m restricted to 1..=100, named p/k, infinite k gives one.
    for m in [0, 101] {
        assert!(invalid(coverage_region_factor(p9, m), "m"));
        assert!(invalid(coverage_region_probability(o, m), "m"));
    }
    for m in [1, 100] {
        assert!(coverage_region_factor(p9, m).is_ok());
        same(coverage_region_probability(inf, m).unwrap(), o);
    }
    for p in [z, o, nan] {
        assert!(invalid(coverage_region_factor(p, 2), "p"));
    }
    assert!(invalid(coverage_region_probability(-o, 2), "k"));
}

/// R3 conjunct map, D3.24 (see report "D3 conjunct map").
fn missing_conjuncts_validation<T: Float>() {
    use ricemath_gum::summary::gum_validation;
    let (z, o, inf) = (T::ZERO, T::ONE, T::INFINITY);
    let t = T::from_f64;
    // D3.24: finite ordered endpoints, nonnegative U, positive u_mc, digits 1..=6.
    let v = |y: T, u: T, low: T, high: T, u_mc: T, d: u32| gum_validation(y, u, low, high, u_mc, d);
    let name = |r: Result<_, Error>| match r {
        Err(Error::InvalidInput { name, .. }) => name,
        _ => "ok",
    };
    let half = T::HALF;
    assert_eq!(
        name(v(o, half, half, t(1.5), t(0.25), 0)),
        "significant_digits"
    );
    assert_eq!(
        name(v(o, half, half, t(1.5), t(0.25), 7)),
        "significant_digits"
    );
    assert!(v(o, half, half, t(1.5), t(0.25), 1).is_ok());
    assert!(v(o, half, half, t(1.5), t(0.25), 6).is_ok());
    assert_eq!(name(v(o, -half, half, t(1.5), t(0.25), 2)), "u_expanded");
    assert_eq!(name(v(o, half, inf, t(1.5), t(0.25), 2)), "low");
    assert_eq!(name(v(o, half, t(1.5), half, t(0.25), 2)), "high");
    assert_eq!(name(v(o, half, half, t(1.5), z, 2)), "u_mc");
}

/// R3 conjunct map, D3.26 (see report "D3 conjunct map").
fn missing_conjuncts_errors<T: Float>() {
    use ricemath_gum::combined_standard_uncertainty as combine;
    let (z, o) = (T::ZERO, T::ONE);
    // D3.26: each variant is reachable, with Display and core::error::Error.
    let e = normal_quantile(z).unwrap_err();
    assert!(as_error(&e).starts_with("invalid input p: "));
    let e = combine(&[T::MAX; 2], &[o; 2]).unwrap_err();
    assert!(as_error(&e).starts_with("no value: "));
    let e = ricemath_gum::monte_carlo_adaptive(
        &Spread,
        &[Distribution::Normal {
            mean: z,
            standard_deviation: o,
        }],
        &mut rng::SplitMix64::new(1),
        T::HALF,
        15,
        &mut [z],
        &mut [z; 20_000],
    )
    .unwrap_err();
    assert!(matches!(e, Error::NoConvergence { .. }));
    assert!(as_error(&e).starts_with("no convergence: "));
}

fn missing_conjuncts<T: Float>() {
    missing_conjuncts_argument_order::<T>();
    missing_conjuncts_type_a_b::<T>();
    missing_conjuncts_budget::<T>();
    missing_conjuncts_coverage::<T>();
    missing_conjuncts_validation::<T>();
    missing_conjuncts_errors::<T>();
}

#[test]
fn missing_conjuncts_both_types() {
    missing_conjuncts::<f64>();
    missing_conjuncts::<f32>();
}

#[test]
fn summary_adjacent_ranks_and_ties() {
    for (center, below, at) in [
        (0.3125_f64, [2.0, 4.0], [2.0, 5.0]),
        (0.4375, [2.0, 5.0], [1.0, 5.0]),
    ] {
        for (p, expected) in [
            (f64::from_bits(center.to_bits() - 1), below),
            (center, at),
            (f64::from_bits(center.to_bits() + 1), at),
        ] {
            let s =
                ricemath_gum::mc_summary(&mut [0.0, 1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0], p).unwrap();
            same(s.symmetric_low, expected[0]);
            same(s.symmetric_high, expected[1]);
            same(s.shortest_low, 0.0); // Equal widths choose the smallest s.
        }
    }
}

/// Documentation review records evidence or a finding; it does not certify doc quality.
#[test]
fn documentation_inventory_has_item_findings() {
    let Some(report) = repository_file("docs/sverif/report.md") else {
        return;
    };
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
    let Some(report) = repository_file("docs/sverif/report.md") else {
        return;
    };
    let Some(header) = repository_file("capi/include/ricemath_gum.h") else {
        return;
    };
    let mut count = 0;
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_gum_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap();
        if name == "error_kind"
            || name.ends_with("_f32")
            || ["_ratio", "_i64"].iter().any(|s| {
                name.strip_suffix(s)
                    .is_some_and(|base| header.contains(&format!("rm_gum_{base}(")))
            })
            || OWN_REPLAY.contains(&name)
        {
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
        let x = row.split("X:").nth(1).unwrap_or("");
        assert!(
            !x.trim_start().starts_with(';') && !x.trim_start().starts_with("P:"),
            "{name}: X must be named or marked unavailable"
        );
        if name.starts_with("coverage_region_") {
            assert!(
                row.contains("`tests/sverif.rs::coverage_region_route_p_f32` (f32)")
                    && !row.contains("f32 P unavailable"),
                "{name}: f32 coverage-region P must be mapped"
            );
        }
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
    let Some(report) = repository_file("docs/sverif/report.md") else {
        return;
    };
    check_source_members(&report);
    let Some(header) = repository_file("capi/include/ricemath_gum.h") else {
        return;
    };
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
    let Some(declarations) = repository_file("wasm/js/gum.d.ts") else {
        return;
    };
    let row = report
        .lines()
        .find(|line| line.starts_with("| `wasm/js/gum.d.ts` |"))
        .unwrap();
    for line in declarations
        .lines()
        .filter(|line| line.starts_with("  ") && !line.trim_start().starts_with(['/', '*']))
    {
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
        if path.extension().is_none_or(|ext| ext != "rs") {
            continue;
        }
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

/// Route P for f32 coverage regions: the one-output identity, the inverse relation and the
/// order in m and p, all in f32 (D7.3; `tests/coverage_region.rs` checks f64 only).
#[test]
fn coverage_region_route_p_f32() {
    use ricemath_gum::coverage::{coverage_region_factor, coverage_region_probability};
    let eps = f64::from(f32::EPSILON);
    for p in [0.5_f32, 0.6827, 0.95, 0.999] {
        let a = f64::from(coverage_region_factor(p, 1).unwrap());
        let b = f64::from(coverage_factor(p, f32::INFINITY).unwrap());
        assert!((a - b).abs() <= 64.0 * eps * b, "m 1 p {p}: {a} {b}");
    }
    for m in [1_u32, 2, 3, 7, 10, 50] {
        let mut last = 0.0_f32;
        for p in [0.1_f32, 0.5, 0.9, 0.99] {
            let k = coverage_region_factor(p, m).unwrap();
            assert!(k > last, "m {m} p {p}: factor does not rise with p");
            last = k;
            let back = coverage_region_probability(k, m).unwrap();
            let bound = 64.0 * eps * f64::from(k) * f64::from(m).sqrt();
            assert!(
                (f64::from(back) - f64::from(p)).abs() <= bound,
                "m {m} p {p}: inverse gives {back}"
            );
        }
        let next = coverage_region_factor(0.95_f32, m + 1).unwrap();
        assert!(next > coverage_region_factor(0.95_f32, m).unwrap(), "m {m}");
    }
}

/// D7.5 counterexample for an unscaled sum: squares of 3e200 overflow f64 and squares of
/// 3e-200 underflow, so only a scaled sum gives 5e200 and 5e-200 (the same in f32 with 1e30).
#[test]
fn unscaled_sum_counterexample_both_types() {
    fn check<T: Float>(big: f64, tiny: f64) {
        for s in [big, tiny] {
            let u = [T::from_f64(3.0 * s), T::from_f64(4.0 * s)];
            let one = [T::ONE, T::ONE];
            let got = combine::combined_standard_uncertainty(&one, &u)
                .unwrap()
                .to_f64();
            let want = 5.0 * s;
            assert!(
                (got - want).abs() <= 8.0 * T::EPSILON.to_f64() * want,
                "scale {s}: {got}"
            );
        }
    }
    check::<f64>(1e200, 1e-200);
    check::<f32>(1e30, 1e-30);
}

/// D7.1: every file of `tests/data/` names its own generator in its first line, and that
/// generator exists in `tools/oracle/`. The independent integrity check covers these tables.
#[test]
fn data_files_name_existing_generators() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("repository audit skipped: tools/ absent from package");
        return;
    }
    let mut generators = std::collections::BTreeSet::new();
    let mut count = 0;
    for entry in std::fs::read_dir(root.join("tests/data")).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_str().unwrap().to_owned();
        if name == "MANIFEST.sha256" {
            continue;
        }
        let stem = name
            .strip_suffix(".tsv")
            .unwrap_or_else(|| panic!("{name}: not a .tsv file"));
        let stem = stem.strip_suffix("_f32").unwrap_or(stem);
        let generator = format!("gen_{stem}.py");
        let text = std::fs::read_to_string(&path).unwrap();
        let first = text.lines().next().unwrap_or("");
        assert!(
            first.starts_with('#') && first.contains(&generator),
            "{name}: header does not name {generator}: {first}"
        );
        assert!(
            root.join("tools/oracle").join(&generator).is_file(),
            "{name}: {generator} missing"
        );
        assert!(
            text.lines()
                .any(|l| !l.starts_with('#') && !l.trim().is_empty()),
            "{name}: no rows"
        );
        generators.insert(generator);
        count += 1;
    }
    assert_eq!(generators.len(), 11, "eleven data generators");
    // gen_conformity.py writes one file for both types (a tolerance column for each);
    // gen_comparison.py writes one file too.
    assert_eq!(
        count, 20,
        "one f64 and one f32 file per generator, conformity and comparison one file"
    );
    let Some(report) = repository_file("docs/sverif/report.md") else {
        return;
    };
    assert!(
        report.contains("tools/oracle/data_manifest.py --check"),
        "report must name the data integrity check"
    );
}

/// D7.5: each named failure mode has a map row that names a suite file and a test in it.
#[test]
fn failure_modes_map_to_killing_tests() {
    let Some(report) = repository_file("docs/sverif/report.md") else {
        return;
    };
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    for mode in [
        "wrong formula",
        "missing third-order term",
        "unstable unscaled sum",
        "wrong interval rank",
        "incorrect error mapping",
    ] {
        let key = format!("| {mode} |");
        let row = report
            .lines()
            .find(|l| l.starts_with(&key))
            .unwrap_or_else(|| panic!("D7.5: no map row for {mode}"));
        let mut found = 0;
        for cell in row.split('`').skip(1).step_by(2) {
            let Some((file, test)) = cell.split_once("::") else {
                continue;
            };
            let source = std::fs::read_to_string(root.join(file))
                .unwrap_or_else(|_| panic!("{mode}: {file} missing"));
            assert!(
                source.contains(&format!("fn {test}(")),
                "{mode}: {file} has no test {test}"
            );
            found += 1;
        }
        assert!(found > 0, "{mode}: no suite::test named");
    }
}

/// Given generator-owned data, when one byte changes, then its integrity check names it.
#[test]
fn additional_data_digest_detects_edits() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("tools").is_dir() {
        println!("repository audit skipped: tools/ absent from package");
        return;
    }
    let status = std::process::Command::new("python3")
        .args(["-I", "tools/oracle/data_manifest.py", "--self-test"])
        .current_dir(root)
        .status()
        .unwrap();
    assert!(
        status.success(),
        "data digest must detect edited and unlisted files"
    );
}

/// Given mirrored signed zeros, when correlation is checked, then both types accept them.
#[test]
fn correlation_signed_zero_both_types() {
    fn check<T: Float>() {
        let c = [T::ONE, T::TWO];
        let u = [T::ONE, T::ONE];
        let r = [T::ONE, T::ZERO, -T::ZERO, T::ONE];
        same(
            combine::combined_standard_uncertainty_correlated(&c, &u, &r).unwrap(),
            combine::combined_standard_uncertainty(&c, &u).unwrap(),
        );
    }
    check::<f64>();
    check::<f32>();
}

/// Given public records and traits, when their local docs are read, then contracts and examples exist.
#[test]
fn public_type_contract_sections() {
    for (file, name) in [
        ("src/budget.rs", "Budget"),
        ("src/dual.rs", "Dual"),
        ("src/jet.rs", "Jet"),
        ("src/jet.rs", "Derivatives"),
        ("src/summary.rs", "TypeA"),
        ("src/summary.rs", "McSummary"),
        ("src/summary.rs", "GumValidation"),
        ("src/monte_carlo.rs", "McResult"),
        ("src/sampling.rs", "Distribution"),
        ("src/sampling.rs", "RandomSource"),
        ("src/scalar.rs", "Scalar"),
        ("src/scalar.rs", "Model"),
        ("src/float.rs", "Float"),
        ("src/error.rs", "Error"),
        ("src/batch.rs", "BatchError"),
    ] {
        let Some(source) = repository_file(file) else {
            return;
        };
        let prefix = ["struct", "enum", "trait"]
            .into_iter()
            .find_map(|kind| source.split_once(&format!("\npub {kind} {name}")))
            .unwrap()
            .0;
        let docs: Vec<_> = prefix
            .lines()
            .rev()
            .take_while(|line| {
                line.starts_with("///")
                    || line.starts_with("#[")
                    || line.starts_with("    +")
                    || line.is_empty()
            })
            .collect();
        for section in ["# Units", "# Domain", "# Examples"] {
            assert!(
                docs.iter().any(|line| line.contains(section)),
                "{name}: missing {section}"
            );
        }
    }
}

fn matrix_field(function: &str, group: usize, index: usize) -> Option<&'static str> {
    Some(match function {
        "normal_cdf" => "z",
        "normal_quantile" | "coverage_factor_arcsine" => "p",
        "student_t_cdf" => {
            if index == 0 {
                "t"
            } else {
                "nu"
            }
        }
        "student_t_quantile" | "coverage_factor" => {
            if index == 0 {
                "p"
            } else {
                "nu"
            }
        }
        "coverage_probability" => {
            if index == 0 {
                "k"
            } else {
                "nu"
            }
        }
        "expanded_uncertainty" => ["u_c", "p", "nu"][index],
        "type_b_degrees_of_freedom" => "relative_uncertainty",
        "combined_standard_uncertainty" | "uncertainty_contributions" | "contribution_shares" => {
            ["c", "u"][group]
        }
        "combined_standard_uncertainty_correlated" => ["c", "u", "r"][group],
        "combined_standard_uncertainty_covariance" => ["c", "v"][group],
        "effective_degrees_of_freedom" => ["c", "u", "nu"][group],
        "type_b_rectangular" | "type_b_triangular" | "type_b_arcsine" => "half_width",
        "type_b_trapezoidal" => ["half_width", "beta"][index],
        "type_b_curvilinear_trapezoidal" => ["half_width", "d"][index],
        "coverage_factor_trapezoidal" => ["p", "beta"][index],
        "coverage_probability_trapezoidal" => ["k", "beta"][index],
        "coverage_region_factor" | "coverage_region_probability" => {
            if index != 0 {
                return None;
            }
            if function == "coverage_region_factor" {
                "p"
            } else {
                "k"
            }
        }
        "relative_uncertainty_power_model" => ["p", "x", "u"][group],
        "type_a_evaluation" => "values",
        "type_a_covariance_of_means" | "type_a_correlation" => ["x", "y"][group],
        "mc_summary" => ["values", "p"][group],
        "gum_validation" => {
            if group != 0 {
                return None;
            }
            ["y", "u_expanded", "low", "high", "u_mc"][index]
        }
        "sensitivity_coefficients" | "mixed_derivatives" => "x",
        "second_order_standard_uncertainty" => ["x", "u"][group],
        "uncertainty_budget" => ["x", "u", "nu", "p"][group],
        "output_covariance" => {
            if group == 2 {
                return None;
            }
            ["c", "v"][group]
        }
        "output_correlation" => {
            if group != 0 {
                return None;
            }
            "u_y"
        }
        _ => panic!("unmapped {function}"),
    })
}

/// Each retained deterministic signature rejects nonfinite real arguments by field, in both types.
#[test]
fn deterministic_argument_matrix_both_types() {
    deterministic_matrix::<f64>();
    deterministic_matrix::<f32>();
}

fn deterministic_matrix<T: Float>() {
    for function in FUNCTIONS.into_iter().chain(DETERMINISTIC) {
        let line = table()
            .lines()
            .find(|line| line.split('\t').next().unwrap().split(':').next() == Some(function))
            .unwrap();
        let cells: Vec<_> = line.split('\t').collect();
        let original = groups::<T>(cells[1]);
        for (group, values) in original.iter().enumerate() {
            for index in 0..values.len() {
                let Some(field) = matrix_field(function, group, index) else {
                    continue;
                };
                for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
                    if !bad.is_nan()
                        && ((function == "normal_cdf" || function == "student_t_cdf") && index == 0
                            || field == "nu"
                                && bad > T::ZERO
                                && !function.starts_with("student_t_")
                            || field == "k"
                                && bad > T::ZERO
                                && matches!(
                                    function,
                                    "coverage_probability"
                                        | "coverage_probability_trapezoidal"
                                        | "coverage_region_probability"
                                ))
                    {
                        continue;
                    }
                    let mut g = original.clone();
                    g[group][index] = bad;
                    let result = if FUNCTIONS.contains(&function) {
                        call(function, &g[0])
                    } else {
                        call_grouped(cells[0], &g)
                    };
                    assert!(
                        matches!(result, Err(Error::InvalidInput { name, .. }) if name == field),
                        "{function} group {group} index {index}: {bad} => {result:?}, expected {field}"
                    );
                }
            }
        }
    }
}
fn matrix_nonfinite_values<T: Float>() {
    use ricemath_gum::monte_carlo::monte_carlo_fixed_correlated;
    use ricemath_gum::summary::{mc_coverage_region_factor, mc_multivariate_summary};
    let values = [T::ZERO, T::ONE, T::TWO, -T::ONE];
    let covariance = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
        for index in 0..values.len() {
            let mut data = values;
            data[index] = bad;
            assert_eq!(
                err_name(&mc_multivariate_summary(
                    &data,
                    2,
                    &mut [T::ZERO; 2],
                    &mut [T::ZERO; 4]
                )),
                "values"
            );
            assert_eq!(
                err_name(&mc_coverage_region_factor(
                    &data,
                    2,
                    &[T::ZERO; 2],
                    &covariance,
                    T::HALF,
                    &mut [T::ZERO; 6]
                )),
                "values"
            );
        }
        for index in 0..2 {
            let mut estimate = [T::ZERO; 2];
            estimate[index] = bad;
            assert_eq!(
                err_name(&mc_coverage_region_factor(
                    &values,
                    2,
                    &estimate,
                    &covariance,
                    T::HALF,
                    &mut [T::ZERO; 6]
                )),
                "estimate"
            );
            assert_eq!(
                err_name(&monte_carlo_fixed_correlated(
                    &Affine,
                    &estimate,
                    &covariance,
                    &mut rng::SplitMix64::new(7319),
                    T::HALF,
                    &mut [T::ZERO; 8],
                    &mut [T::ZERO; 8]
                )),
                "mean"
            );
        }
    }
}

fn matrix_nonfinite_covariances<T: Float>() {
    use ricemath_gum::monte_carlo::monte_carlo_fixed_correlated;
    use ricemath_gum::summary::mc_coverage_region_factor;
    let values = [T::ZERO, T::ONE, T::TWO, -T::ONE];
    let covariance = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    for bad in [T::NAN, T::INFINITY, -T::INFINITY] {
        for index in 0..4 {
            let mut cov = covariance;
            cov[index] = bad;
            assert_eq!(
                err_name(&mc_coverage_region_factor(
                    &values,
                    2,
                    &[T::ZERO; 2],
                    &cov,
                    T::HALF,
                    &mut [T::ZERO; 6]
                )),
                "covariance"
            );
            assert_eq!(
                err_name(&monte_carlo_fixed_correlated(
                    &Affine,
                    &[T::ZERO; 2],
                    &cov,
                    &mut rng::SplitMix64::new(7319),
                    T::HALF,
                    &mut [T::ZERO; 8],
                    &mut [T::ZERO; 8]
                )),
                "v"
            );
        }
    }
}

fn matrix_invalid_probabilities<T: Float>() {
    use ricemath_gum::monte_carlo::monte_carlo_fixed_correlated;
    use ricemath_gum::summary::mc_coverage_region_factor;
    let values = [T::ZERO, T::ONE, T::TWO, -T::ONE];
    let covariance = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    for p in [T::NAN, -T::INFINITY, T::INFINITY, -T::ONE, T::ZERO, T::ONE] {
        assert_eq!(
            err_name(&mc_coverage_region_factor(
                &values,
                2,
                &[T::ZERO; 2],
                &covariance,
                p,
                &mut [T::ZERO; 6]
            )),
            "p"
        );
        assert_eq!(
            err_name(&monte_carlo_fixed_correlated(
                &Affine,
                &[T::ZERO; 2],
                &covariance,
                &mut rng::SplitMix64::new(7319),
                p,
                &mut [T::ZERO; 8],
                &mut [T::ZERO; 8]
            )),
            "p"
        );
        assert_eq!(
            err_name(&ricemath_gum::monte_carlo_fixed(
                &Affine,
                &[distribution(1)],
                &mut rng::SplitMix64::new(7319),
                p,
                &mut [T::ZERO],
                &mut [T::ZERO; 8]
            )),
            "p"
        );
        assert_eq!(
            err_name(&ricemath_gum::monte_carlo_adaptive(
                &Affine,
                &[distribution(1)],
                &mut rng::SplitMix64::new(7319),
                p,
                1,
                &mut [T::ZERO],
                &mut [T::ZERO; 8]
            )),
            "p"
        );
    }
}

fn matrix_invalid_shapes<T: Float>() {
    use ricemath_gum::summary::mc_multivariate_summary;
    let values = [T::ZERO, T::ONE, T::TWO, -T::ONE];
    for m in [0, 3, 5] {
        assert_eq!(
            err_name(&mc_multivariate_summary(&values, m, &mut [], &mut [])),
            "m"
        );
    }
    for length in [1, 3] {
        assert_eq!(
            err_name(&mc_multivariate_summary(
                &values,
                2,
                &mut vec![T::NAN; length],
                &mut [T::ZERO; 4]
            )),
            "estimate"
        );
    }
    for length in [3, 5] {
        assert_eq!(
            err_name(&mc_multivariate_summary(
                &values,
                2,
                &mut [T::ZERO; 2],
                &mut vec![T::NAN; length]
            )),
            "covariance"
        );
    }
}

/// Stochastic/multivariate field, probability and shape witnesses, in both types.
#[test]
fn stochastic_argument_matrix_both_types() {
    matrix_nonfinite_values::<f64>();
    matrix_nonfinite_values::<f32>();
    matrix_nonfinite_covariances::<f64>();
    matrix_nonfinite_covariances::<f32>();
    matrix_invalid_probabilities::<f64>();
    matrix_invalid_probabilities::<f32>();
    matrix_invalid_shapes::<f64>();
    matrix_invalid_shapes::<f32>();
}

/// Given the inherited open findings, when the ledger is read, then none silently disappears.
#[test]
fn followups_retain_each_disposition() {
    let Some(ledger) = repository_file("docs/sverif/followups.md") else {
        return;
    };
    for finding in [
        "F1", "D1.27", "D3.1", "D3.2", "D3.4", "D3.22", "D6.1", "D6.2", "D6.3", "D6.4", "D6.5",
        "D7.1", "D7.3", "D7.5", "D7.7",
    ] {
        let key = format!("| {finding} |");
        let row = ledger
            .lines()
            .find(|line| line.starts_with(&key))
            .unwrap_or_else(|| panic!("missing disposition: {finding}"));
        assert!(
            row.contains("repaired") || row.contains("unavailable") || row.contains("remaining"),
            "{finding}: no disposition"
        );
        assert!(
            row.contains('`'),
            "{finding}: no evidence or named requirement"
        );
    }
}

/// Given every historical no/SKIPPED statement, the ledger retains a disposition by id.
#[test]
fn followups_cover_every_reported_statement() {
    let Some(report) = repository_file("docs/sverif/report.md") else {
        return;
    };
    let Some(ledger) = repository_file("docs/sverif/followups.md") else {
        return;
    };
    for row in report.lines().filter(|line| {
        line.starts_with("| D") && (line.contains("| no |") || line.contains("| SKIPPED |"))
    }) {
        let id = row.split('|').nth(1).unwrap().trim();
        if id.contains(' ') {
            continue; // Grouped historical rows have individual rows elsewhere.
        }
        assert!(
            ledger.contains(&format!("| {id} |")),
            "missing disposition: {id}"
        );
    }
}

/// Finite edge values are target rounded; both signs of zero and subnormal are distinct cases.
fn finite_edges<T: Float>() -> [T; 9] {
    let subnormal = T::MIN_POSITIVE * T::EPSILON;
    [
        T::ZERO,
        -T::ZERO,
        -T::ONE,
        subnormal,
        -subnormal,
        T::MIN_POSITIVE,
        -T::MIN_POSITIVE,
        T::MAX,
        -T::MAX,
    ]
}

/// Domain predicates from the public specifications, independent of numerical implementations.
fn finite_domain<T: Float>(
    function: &str,
    field: &str,
    g: &[Vec<T>],
    group: usize,
    index: usize,
) -> bool {
    let x = g[group][index];
    match field {
        "p" if function != "relative_uncertainty_power_model" => x > T::ZERO && x < T::ONE,
        "nu" | "u_mc" => x > T::ZERO,
        "u" | "u_c" | "u_expanded" | "half_width" | "relative_uncertainty" | "k" => x >= T::ZERO,
        "beta" => x >= T::ZERO && x <= T::ONE,
        "d" => x >= T::ZERO && x <= g[0][0],
        "x" if function == "relative_uncertainty_power_model" => x.abs() > T::ZERO,
        "high" => x >= g[0][2],
        "r" | "v" | "u_y" => {
            let n = g[group].len().isqrt();
            let i = index / n;
            let j = index % n;
            let symmetric = x.to_f64().to_bits() == g[group][j * n + i].to_f64().to_bits()
                || (x.abs() <= T::ZERO && g[group][j * n + i].abs() <= T::ZERO);
            symmetric
                && if i == j {
                    if field == "r" {
                        x.to_f64().to_bits() == T::ONE.to_f64().to_bits()
                    } else if field == "u_y" {
                        true
                    } else {
                        x >= T::ZERO
                    }
                } else {
                    field != "r" || x.abs() <= T::ONE
                }
        }
        _ => true,
    }
}

fn finite_argument_matrix<T: Float>() {
    for function in FUNCTIONS.into_iter().chain(DETERMINISTIC) {
        let line = table()
            .lines()
            .find(|line| line.split('\t').next().unwrap().split(':').next() == Some(function))
            .unwrap();
        let cells: Vec<_> = line.split('\t').collect();
        let original = groups::<T>(cells[1]);
        for (group, values) in original.iter().enumerate() {
            for index in 0..values.len() {
                let Some(field) = matrix_field(function, group, index) else {
                    continue;
                };
                for edge in finite_edges::<T>() {
                    let mut g = original.clone();
                    g[group][index] = edge;
                    let mut expected = None;
                    for (gi, group_values) in g.iter().enumerate() {
                        for ii in 0..group_values.len() {
                            if let Some(name) = matrix_field(function, gi, ii) {
                                if !finite_domain(function, name, &g, gi, ii) && expected.is_none()
                                {
                                    expected = Some(name);
                                }
                            }
                        }
                    }
                    if function == "mc_summary" && expected.is_none() {
                        let count = g[0].len().to_string().parse::<f64>().unwrap();
                        let rank = (g[1][0].to_f64() * count + 0.5).floor();
                        if rank < 1.0 || rank >= count {
                            expected = Some("values");
                        }
                    }
                    let result = if FUNCTIONS.contains(&function) {
                        call(function, &g[0])
                    } else {
                        call_grouped(cells[0], &g)
                    };
                    if expected.is_none() {
                        assert!(
                            !matches!(result, Err(Error::InvalidInput { .. })),
                            "{function} {field}[{index}]={edge}: {result:?}"
                        );
                        if let Ok(value) = result {
                            assert!(!value.is_nan(), "{function}: successful NaN");
                        }
                    } else {
                        assert!(
                            matches!(result, Err(Error::InvalidInput { name, .. }) if Some(name) == expected),
                            "{function} {field}[{index}]={edge}: {result:?}, expected {expected:?}"
                        );
                    }
                }
            }
        }
    }
}

/// Given each deterministic argument, finite extremes obey the specified validation domains.
#[test]
fn finite_argument_matrix_both_types() {
    finite_argument_matrix::<f64>();
    finite_argument_matrix::<f32>();
}

struct BufferModel;
impl<T: Float> Model<T> for BufferModel {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        x[0]
    }
}

fn capacity_result(result: Result<(), Error>, length: usize, required: usize, field: &str) {
    if length == required {
        result.unwrap();
    } else {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == field),
            "{field}: length {length}, required {required}: {result:?}"
        );
    }
}

fn derivative_capacities<T: Float>(len: usize) {
    let x = [T::ONE];
    let mut duals = vec![Dual::constant(T::ZERO); len];
    let mut jets = vec![Jet::constant(T::ZERO); len];
    let mut out = vec![T::NAN; len];
    capacity_result(
        dual::sensitivity_coefficients(&BufferModel, &x, &mut duals, &mut [T::ZERO]).map(|_| ()),
        len,
        1,
        "work",
    );
    capacity_result(
        dual::sensitivity_coefficients(&BufferModel, &x, &mut [Dual::constant(T::ZERO)], &mut out)
            .map(|_| ()),
        len,
        1,
        "c",
    );
    capacity_result(
        jet::mixed_derivatives(&BufferModel, &x, 0, 0, &mut jets).map(|_| ()),
        len,
        1,
        "work",
    );
    capacity_result(
        second_order::second_order_standard_uncertainty(&BufferModel, &x, &x, &mut jets)
            .map(|_| ()),
        len,
        1,
        "work",
    );
}

fn budget_capacities<T: Float>(len: usize) {
    let x = [T::ONE];
    let mut duals = vec![Dual::constant(T::ZERO); len];
    let mut out = vec![T::NAN; len];
    capacity_result(
        budget::uncertainty_budget(
            &BufferModel,
            &x,
            &x,
            &[T::INFINITY],
            None,
            T::HALF,
            &mut duals,
            &mut [T::ZERO],
        )
        .map(|_| ()),
        len,
        1,
        "work",
    );
    capacity_result(
        budget::uncertainty_budget(
            &BufferModel,
            &x,
            &x,
            &[T::INFINITY],
            None,
            T::HALF,
            &mut [Dual::constant(T::ZERO)],
            &mut out,
        )
        .map(|_| ()),
        len,
        1,
        "c",
    );
    capacity_result(
        budget::uncertainty_contributions(&x, &x, &mut out).map(|_| ()),
        len,
        1,
        "out",
    );
    capacity_result(
        budget::contribution_shares(&x, &x, &mut out).map(|_| ()),
        len,
        1,
        "out",
    );
}

fn output_capacities<T: Float>(len: usize) {
    let x = [T::ONE];
    let mut out = vec![T::NAN; len];
    capacity_result(
        combine::output_covariance(&x, 1, &x, &mut out),
        len,
        1,
        "out",
    );
    capacity_result(combine::output_correlation(&x, 1, &mut out), len, 1, "out");
    capacity_result(
        summary::mc_multivariate_summary(&[-T::ONE, T::ONE], 1, &mut out, &mut [T::ZERO]),
        len,
        1,
        "estimate",
    );
    capacity_result(
        summary::mc_multivariate_summary(&[-T::ONE, T::ONE], 1, &mut [T::ZERO], &mut out),
        len,
        1,
        "covariance",
    );
}

fn mc_capacities<T: Float>(len: usize) {
    let law = [Distribution::Normal {
        mean: T::ZERO,
        standard_deviation: T::ONE,
    }];
    let mut out = vec![T::NAN; len];
    capacity_result(
        ricemath_gum::monte_carlo_fixed(
            &BufferModel,
            &law,
            &mut rng::SplitMix64::new(17),
            T::HALF,
            &mut out,
            &mut [T::ZERO; 8],
        )
        .map(|_| ()),
        len,
        1,
        "x",
    );
    capacity_result(
        ricemath_gum::monte_carlo_adaptive(
            &BufferModel,
            &law,
            &mut rng::SplitMix64::new(17),
            T::HALF,
            1,
            &mut out,
            &mut [T::ZERO; 8],
        )
        .map(|_| ())
        .or_else(|error| {
            if len == 1 && matches!(error, Error::NoConvergence { .. }) {
                Ok(())
            } else {
                Err(error)
            }
        }),
        len,
        1,
        "x",
    );
}

fn buffer_capacity_matrix<T: Float>() {
    for len in [0, 1, 2] {
        derivative_capacities::<T>(len);
        budget_capacities::<T>(len);
        output_capacities::<T>(len);
        mc_capacities::<T>(len);
    }
    for len in [0, 2, 3, 4] {
        let mut work = vec![T::NAN; len];
        capacity_result(
            summary::mc_coverage_region_factor(
                &[-T::ONE, T::ONE],
                1,
                &[T::ZERO],
                &[T::ONE],
                T::HALF,
                &mut work,
            )
            .map(|_| ()),
            len,
            3,
            "work",
        );
        let result = ricemath_gum::monte_carlo::monte_carlo_fixed_correlated(
            &BufferModel,
            &[T::ZERO],
            &[T::ONE],
            &mut rng::SplitMix64::new(17),
            T::HALF,
            &mut work,
            &mut [T::ZERO; 8],
        );
        if len < 3 {
            assert_eq!(err_name(&result), "work");
        } else {
            result.unwrap();
        }
    }
}

/// Given exact-size outputs and minimum-size scratch, capacities at and around the bound are checked.
#[test]
fn buffer_capacity_matrix_both_types() {
    buffer_capacity_matrix::<f64>();
    buffer_capacity_matrix::<f32>();
}

/// Every audited public member links its enclosing contract and has a compiling local example.
#[test]
fn public_members_link_contracts_and_examples() {
    for file in [
        "float",
        "scalar",
        "dual",
        "jet",
        "budget",
        "summary",
        "monte_carlo",
        "error",
        "batch",
        "sampling",
    ] {
        let Some(source) = repository_file(&format!("src/{file}.rs")) else {
            return;
        };
        let mut owner = None;
        let mut depth = 0;
        let mut started = false;
        let mut docs = String::new();
        for line in source.lines().map(str::trim) {
            if let Some(text) = line.strip_prefix("///") {
                docs.push_str(text);
                docs.push('\n');
                continue;
            }
            if line.starts_with("//") || line.starts_with("#[") || line.is_empty() {
                continue;
            }
            if ["pub struct ", "pub enum ", "pub trait "]
                .iter()
                .any(|prefix| line.starts_with(prefix))
            {
                owner = line
                    .split_whitespace()
                    .nth(2)
                    .map(|name| name.split(['<', ':']).next().unwrap().to_string());
                if owner.as_deref() == Some("Sealed") {
                    owner = None;
                }
                depth = 0;
                started = false;
            } else if let Some(name) = &owner {
                let member = line.starts_with("pub ")
                    || line.starts_with("fn ")
                    || line.starts_with("const ")
                    || (line.contains(':') && !line.starts_with('+'))
                    || line.ends_with('{');
                if started && member && line != "{" {
                    assert!(
                        docs.contains(&format!("Contract: [`{name}`]")),
                        "{file}: {line}: missing contract link"
                    );
                    assert!(
                        docs.contains("```"),
                        "{file}: {line}: missing member example"
                    );
                }
            }
            if owner.is_some() {
                started |= line.contains('{');
                depth += line.chars().filter(|c| *c == '{').count();
                depth -= line.chars().filter(|c| *c == '}').count();
                if started && depth == 0 {
                    owner = None;
                }
            }
            docs.clear();
        }
    }
}

fn finite_distribution_matrix<T: Float>() {
    for edge in finite_edges::<T>() {
        for (kind, count) in [(0, 2), (1, 2), (2, 3), (3, 2), (4, 3)] {
            for field in 0..count {
                let mut a = match kind {
                    0 | 4 => [T::ZERO, T::ONE, T::TWO],
                    _ => [-T::TWO, T::ZERO, T::TWO],
                };
                if kind == 1 || kind == 3 {
                    a[1] = T::TWO;
                }
                a[field] = edge;
                let (law, expected) = match kind {
                    0 => (
                        Distribution::Normal {
                            mean: a[0],
                            standard_deviation: a[1],
                        },
                        (a[1] < T::ZERO).then_some("standard_deviation"),
                    ),
                    1 => (
                        Distribution::Rectangular {
                            lower: a[0],
                            upper: a[1],
                        },
                        (a[1] <= a[0]).then_some("upper"),
                    ),
                    2 => (
                        Distribution::Triangular {
                            lower: a[0],
                            mode: a[1],
                            upper: a[2],
                        },
                        if a[1] < a[0] || a[1] > a[2] {
                            Some("mode")
                        } else if a[2] <= a[0] {
                            Some("upper")
                        } else {
                            None
                        },
                    ),
                    3 => (
                        Distribution::Arcsine {
                            lower: a[0],
                            upper: a[1],
                        },
                        (a[1] <= a[0]).then_some("upper"),
                    ),
                    _ => (
                        Distribution::StudentT {
                            mean: a[0],
                            scale: a[1],
                            degrees_of_freedom: a[2],
                        },
                        if a[1] < T::ZERO {
                            Some("scale")
                        } else if a[2] <= T::ZERO {
                            Some("degrees_of_freedom")
                        } else {
                            None
                        },
                    ),
                };
                check_distribution_mc_paths(law, expected);
                check_distribution_sample(law, expected);
            }
        }
    }
}

fn check_distribution_sample<T: Float>(law: Distribution<T>, expected: Option<&str>) {
    let result = ricemath_gum::sample(&law, &mut rng::SplitMix64::new(17));
    if let Some(expected) = expected {
        assert!(
            matches!(result, Err(Error::InvalidInput { name, .. }) if name == expected),
            "{law:?}: {result:?}"
        );
    } else {
        assert!(
            !matches!(result, Err(Error::InvalidInput { .. })),
            "{law:?}: {result:?}"
        );
        if let Ok(value) = result {
            assert!(value.is_finite(), "{law:?}: {value}");
        }
    }
}

/// Each active distribution field receives all finite extreme categories separately in each type.
#[test]
fn finite_distribution_matrix_both_types() {
    finite_distribution_matrix::<f64>();
    finite_distribution_matrix::<f32>();
}

fn finite_multivariate_matrix<T: Float>() {
    let values = [-T::ONE, T::ZERO, T::ZERO, T::ONE, T::ONE, -T::ONE];
    for edge in finite_edges::<T>() {
        for index in 0..values.len() {
            let mut trials = values;
            trials[index] = edge;
            let result =
                summary::mc_multivariate_summary(&trials, 2, &mut [T::ZERO; 2], &mut [T::ZERO; 4]);
            assert!(
                !matches!(result, Err(Error::InvalidInput { .. })),
                "{trials:?}: {result:?}"
            );
            let result = summary::mc_coverage_region_factor(
                &trials,
                2,
                &[T::ZERO; 2],
                &[T::ONE, T::ZERO, T::ZERO, T::ONE],
                T::HALF,
                &mut [T::ZERO; 7],
            );
            assert!(
                !matches!(result, Err(Error::InvalidInput { .. })),
                "{trials:?}: {result:?}"
            );
        }
        for index in 0..2 {
            let mut mean = [T::ZERO; 2];
            mean[index] = edge;
            let result = summary::mc_coverage_region_factor(
                &values,
                2,
                &mean,
                &[T::ONE, T::ZERO, T::ZERO, T::ONE],
                T::HALF,
                &mut [T::ZERO; 7],
            );
            assert!(!matches!(result, Err(Error::InvalidInput { .. })));
            let result = ricemath_gum::monte_carlo::monte_carlo_fixed_correlated(
                &BufferModel,
                &mean,
                &[T::ONE, T::ZERO, T::ZERO, T::ONE],
                &mut rng::SplitMix64::new(17),
                T::HALF,
                &mut [T::ZERO; 8],
                &mut [T::ZERO; 8],
            );
            assert!(!matches!(result, Err(Error::InvalidInput { .. })));
        }
        for index in 0..4 {
            let mut covariance = [T::ONE, T::ZERO, T::ZERO, T::ONE];
            covariance[index] = edge;
            let result = summary::mc_coverage_region_factor(
                &values,
                2,
                &[T::ZERO; 2],
                &covariance,
                T::HALF,
                &mut [T::ZERO; 7],
            );
            assert!(!matches!(result, Err(Error::InvalidInput { .. })));
            let invalid = if index == 0 || index == 3 {
                edge < T::ZERO
            } else {
                edge.to_f64().to_bits() != T::ZERO.to_f64().to_bits()
            };
            let result = ricemath_gum::monte_carlo::monte_carlo_fixed_correlated(
                &BufferModel,
                &[T::ZERO; 2],
                &covariance,
                &mut rng::SplitMix64::new(17),
                T::HALF,
                &mut [T::ZERO; 8],
                &mut [T::ZERO; 8],
            );
            if invalid {
                assert_eq!(err_name(&result), "v");
            } else {
                assert!(!matches!(result, Err(Error::InvalidInput { .. })));
            }
        }
    }
}

/// Finite extreme trials, centers and covariance entries retain their declared error classes.
#[test]
fn finite_multivariate_matrix_both_types() {
    finite_multivariate_matrix::<f64>();
    finite_multivariate_matrix::<f32>();
}

/// Every audited C entry point must attach its own core contract link and local policy.
#[test]
fn c_binding_items_link_core_contracts() {
    let Some(header) = repository_file("capi/include/ricemath_gum.h") else {
        return;
    };
    for name in FUNCTIONS
        .iter()
        .chain(DETERMINISTIC.iter())
        .chain(STOCHASTIC.iter())
        .chain(MULTIVARIATE.iter())
    {
        for suffix in ["", "_f32"] {
            let declaration = format!("int32_t rm_gum_{name}{suffix}(");
            let prefix = header.split_once(&declaration).unwrap().0;
            let comment = prefix.rsplit_once("/* Contract:").unwrap().1;
            assert!(
                comment.contains(&format!("fn.{name}.html")),
                "{name}{suffix}"
            );
            for required in [
                "Units/domain/validation/mutation:",
                "Citation:",
                "Precision:",
                "Example:",
            ] {
                assert!(comment.contains(required), "{name}{suffix}: {required}");
            }
        }
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = std::process::Command::new("cc")
        .current_dir(root)
        .args([
            "-std=c99",
            "-Wall",
            "-Wextra",
            "-Werror",
            "-pedantic",
            "-Icapi/include",
            "-fsyntax-only",
            "capi/tests/sverif_contracts.c",
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Propagate each finite field probe through both MC entry points, not just sample.
fn check_distribution_mc_paths<T: Float>(law: Distribution<T>, expected: Option<&str>) {
    let fixed = ricemath_gum::monte_carlo_fixed(
        &BufferModel,
        &[law],
        &mut rng::SplitMix64::new(17),
        T::HALF,
        &mut [T::ZERO],
        &mut [T::ZERO; 8],
    );
    // One batch reaches distribution checks; a second batch is deliberately unavailable.
    // Valid draws can exhaust capacity, fail finite arithmetic, or the bounded gamma sampler.
    let adaptive = ricemath_gum::monte_carlo_adaptive(
        &BufferModel,
        &[law],
        &mut rng::SplitMix64::new(17),
        T::HALF,
        1,
        &mut [T::ZERO],
        &mut [T::ZERO; 10_000],
    );
    for result in [fixed.map(|_| ()), adaptive.map(|_| ())] {
        if let Some(expected) = expected {
            assert_eq!(err_name(&result), expected, "{law:?}: {result:?}");
        } else {
            assert!(
                !matches!(result, Err(Error::InvalidInput { .. })),
                "{law:?}: {result:?}"
            );
        }
    }
}

fn finite_stochastic_probabilities<T: Float>() {
    let covariance = [T::ONE, T::ZERO, T::ZERO, T::ONE];
    let trials = [-T::ONE, T::ZERO, T::ZERO, T::ONE, T::ONE, -T::ONE];
    for p in finite_edges::<T>()
        .into_iter()
        .chain([T::HALF, T::ONE - T::EPSILON])
    {
        let valid = p > T::ZERO && p < T::ONE;
        let fixed = ricemath_gum::monte_carlo_fixed(
            &BufferModel,
            &[distribution(1)],
            &mut rng::SplitMix64::new(17),
            p,
            &mut [T::ZERO],
            &mut [T::ZERO; 8],
        )
        .map(|_| ());
        let adaptive = ricemath_gum::monte_carlo_adaptive(
            &BufferModel,
            &[distribution(1)],
            &mut rng::SplitMix64::new(17),
            p,
            1,
            &mut [T::ZERO],
            &mut [T::ZERO; 8],
        )
        .map(|_| ());
        let correlated = ricemath_gum::monte_carlo::monte_carlo_fixed_correlated(
            &BufferModel,
            &[T::ZERO; 2],
            &covariance,
            &mut rng::SplitMix64::new(17),
            p,
            &mut [T::ZERO; 8],
            &mut [T::ZERO; 8],
        )
        .map(|_| ());
        let region = summary::mc_coverage_region_factor(
            &trials,
            2,
            &[T::ZERO; 2],
            &covariance,
            p,
            &mut [T::ZERO; 7],
        )
        .map(|_| ());
        for result in [fixed, adaptive, correlated, region] {
            if valid {
                if let Err(Error::InvalidInput { name, .. }) = result {
                    // A valid probability can round to an unavailable empirical rank.
                    assert_eq!(name, "values", "p={p}: {result:?}");
                }
            } else {
                assert_eq!(err_name(&result), "p", "p={p}: {result:?}");
            }
        }
    }
    for digits in [0, 1, 15, 16, u32::MAX] {
        let result = ricemath_gum::monte_carlo_adaptive(
            &BufferModel,
            &[distribution(1)],
            &mut rng::SplitMix64::new(17),
            T::HALF,
            digits,
            &mut [T::ZERO],
            &mut [T::ZERO; 8],
        );
        if (1..=15).contains(&digits) {
            assert!(matches!(result, Err(Error::NoConvergence { .. })));
        } else {
            assert_eq!(err_name(&result), "significant_digits");
        }
    }
}

/// Each finite probability category crosses all stochastic paths in both types.
#[test]
fn finite_stochastic_probabilities_both_types() {
    finite_stochastic_probabilities::<f64>();
    finite_stochastic_probabilities::<f32>();
}

/// Generated wrapper metadata stays attached to each audited callable in both precisions.
#[test]
fn binding_metadata_is_generated_and_attached() {
    let Some(typescript) = repository_file("wasm/js/gum.d.ts") else {
        return;
    };
    let Some(python) = repository_file("python/pyrmathgum/_contracts.py") else {
        return;
    };
    let Some(factory) = repository_file("python/pyrmathgum/_functions.py") else {
        return;
    };
    assert!(factory.contains("_contracts.DOCS.get(name"));
    for name in FUNCTIONS
        .iter()
        .chain(DETERMINISTIC.iter())
        .chain(STOCHASTIC.iter())
        .chain(MULTIVARIATE.iter())
    {
        let marker = format!("\"{name}\": \"\"\"");
        let doc = python
            .split_once(&marker)
            .unwrap()
            .1
            .split("\"\"\"")
            .next()
            .unwrap();
        for field in [
            "Units/domain/validation/mutation:",
            "Citation:",
            "Precision:",
        ] {
            assert!(doc.contains(field), "{name}: {field}");
        }
        assert!(typescript.contains(&format!("fn.{name}.html")), "{name}");
    }
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let output = std::process::Command::new("python3")
        .current_dir(root)
        .args(["-I", "tools/sverif/binding_contracts.py", "--check"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

/// Utility contracts must be attached locally, not inferred from a binding-wide guide.
#[test]
fn binding_helpers_have_local_contracts() {
    let Some(header) = repository_file("capi/include/ricemath_gum.h") else {
        return;
    };
    for name in [
        "RM_GUM_OK",
        "RM_GUM_MAX_INPUTS",
        "rm_gum_error_detail",
        "rm_gum_distribution",
        "rm_gum_mc_summary_values",
        "rm_gum_mc_result",
        "rm_gum_random_fn",
        "rm_gum_model_fn",
        "rm_gum_taylor_fn",
        "rm_gum_error_kind",
        "rm_gum_error_kind_name",
        "rm_gum_version",
    ] {
        assert!(
            header.contains(&format!("/* Binding contract: {name}\n")),
            "{name}"
        );
    }
    let Some(typescript) = repository_file("wasm/js/gum.d.ts") else {
        return;
    };
    for name in [
        "STATUS",
        "GumError",
        "Values",
        "McSummary",
        "McResult",
        "Budget",
        "Derivatives",
        "Sensitivity",
        "TypeA",
        "GumValidation",
        "Contributions",
        "Shares",
        "MultivariateSummary",
        "Functions",
        "GumModule",
        "load",
    ] {
        assert!(
            typescript.contains(&format!("/** Binding contract: {name}\n")),
            "{name}"
        );
    }
}

/// Each original export has a value-producing binding example, not just address access.
#[test]
fn binding_examples_cover_original_exports() {
    let Some(c) = repository_file("capi/tests/sverif_runtime.c") else {
        return;
    };
    let Some(python) = repository_file("python/examples/sverif_examples.py") else {
        return;
    };
    let Some(js) = repository_file("wasm/tests/sverif_examples.mjs") else {
        return;
    };
    let Some(members) = repository_file("wasm/js/gum.js") else {
        return;
    };
    let Some(go) = repository_file("go/sverif_examples_test.go") else {
        return;
    };
    for name in FUNCTIONS
        .iter()
        .chain(DETERMINISTIC.iter())
        .chain(STOCHASTIC.iter())
        .chain(MULTIVARIATE.iter())
    {
        assert!(c.contains(&format!("rm_gum_{name}##S(")), "C: {name}");
        assert!(python.contains(&format!("\"{name}\",")), "ctypes: {name}");
        let line = members
            .lines()
            .find(|line| line.contains(&format!("', '{name}',")))
            .unwrap();
        let public = line.split('\'').nth(1).unwrap();
        assert!(js.contains(&format!("f.{public}(")), "JS: {name}");
        let mut public = public[..1].to_uppercase() + &public[1..];
        if ["mc_summary", "gum_validation"].contains(name) {
            public.insert_str(0, "New");
        }
        assert!(go.contains(&format!("gum.{public}")), "Go: {name}");
    }
}

/// The early binding gate part must build its artifacts before their first use.
#[test]
fn binding_example_gate_builds_dependencies_before_use() {
    let Some(part) = repository_file("tools/gate.d/19-sverif-examples.sh") else {
        return;
    };
    let c_build = part
        .find("cargo build --offline --locked $J --release -p ricemath-gum-capi")
        .expect("build the C library without relying on later gate steps");
    let c_link = part.find("cc -std=c99").unwrap();
    assert!(c_build < c_link, "build the static library before linking");
    let python = part.find("python/examples/sverif_examples.py").unwrap();
    assert!(c_build < python, "build the shared library before ctypes");
    assert!(part.contains("RICEMATH_GUM_LIB=\"$PWD/target/release/libricemath_gum_capi.so\""));
    let wasm_build = part
        .find("cargo build --offline --locked $J --release -p ricemath-gum-wasm --target wasm32-unknown-unknown")
        .expect("build WebAssembly without relying on later gate steps");
    let node = part.find("node wasm/tests/sverif_examples.mjs").unwrap();
    assert!(
        wasm_build < node,
        "build the WebAssembly module before Node"
    );
    assert!(part.contains("node wasm/tests/sverif_examples.mjs target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm"));
}
