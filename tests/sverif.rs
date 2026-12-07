//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`) for
//! f64 and f32, and edge, special-value and error-variant tests of the range notes of the specs.
//!
//! The helpers of `tests/common/` read only the fixture files, so this file applies the same bound
//! (`k * eps * scale`, k as in the fixture header) to its own table.
#![cfg(test)]

mod common;

use ricemath_gum::coverage::{coverage_factor, coverage_probability, expanded_uncertainty};
use ricemath_gum::{
    Error, Float, effective_degrees_of_freedom, normal_cdf, normal_quantile, student_t_cdf,
    student_t_quantile, type_b_degrees_of_freedom,
};

const TABLE: &str = include_str!("sverif/generated/fresh_points.tsv");

/// The factor `k` of the fixture header for each function (64 `normal_cdf`, 256 the others).
fn k_of(function: &str) -> f64 {
    match function {
        "normal_cdf" => 64.0,
        "type_b_degrees_of_freedom" => 16.0,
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

fn replay_table<T: Float>(table: &str, function: &str) -> usize {
    let mut rows = 0;
    let mut failures = Vec::new();
    for line in table.lines().filter(|l| !l.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        if f[0] != function {
            continue;
        }
        rows += 1;
        let a: Vec<T> = f[1]
            .split([',', '|'])
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let o: f64 = f[2].parse().unwrap();
        match call(function, &a) {
            Ok(y) => {
                if !reference_matches(y.to_f64(), o, f[3], T::EPSILON.to_f64(), k_of(function)) {
                    failures.push(format!(
                        "{function}({}): got {:e}, oracle {o:e}, scale {}",
                        f[1],
                        y.to_f64(),
                        f[3]
                    ));
                }
            }
            Err(e) => failures.push(format!("{function}({}): error {e:?}", f[1])),
        }
    }
    assert!(failures.is_empty(), "failed rows:\n{}", failures.join("\n"));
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
    for f in FUNCTIONS {
        assert!(replay_fresh::<f64>(f) >= 3, "{f}: fewer than 3 rows");
    }
}

#[test]
fn fresh_points_f32() {
    for f in FUNCTIONS {
        assert!(replay_fresh::<f32>(f) >= 3, "{f}: fewer than 3 rows");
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

fn corrupt_references<T: Float>() {
    let row = TABLE.lines().find(|line| !line.starts_with('#')).unwrap();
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
    let row = TABLE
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

#[test]
#[ignore = "F1 open: fresh replay dispatch covers eight of 43 numerical functions"]
fn fresh_replay_covers_every_numerical_export() {
    let header = include_str!("../capi/include/ricemath_gum.h");
    let mut missing = Vec::new();
    for line in header.lines() {
        let Some(rest) = line.strip_prefix("int32_t rm_gum_") else {
            continue;
        };
        let name = rest.split('(').next().unwrap();
        if name != "error_kind" && !name.ends_with("_f32") && !FUNCTIONS.contains(&name) {
            missing.push(name);
        }
    }
    assert_eq!(missing.len() + FUNCTIONS.len(), 43);
    assert!(missing.is_empty(), "F1: no fresh replay for {missing:?}");
}
