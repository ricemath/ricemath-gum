//! SVERIF-2 checks: fresh oracle points (route O, `tests/sverif/generated/fresh_points.tsv`) for
//! f64 and f32, and edge, special-value and error-variant tests of the range notes of the specs.
//!
//! The helpers of `tests/common/` read only the fixture files, so this file applies the same bound
//! (`k * eps * scale`, k as in the fixture header) to its own table.
#![cfg(test)]

mod common;

use ricemath_gum::coverage::{coverage_factor, coverage_probability, expanded_uncertainty};
use ricemath_gum::{
    Error, Float, normal_cdf, normal_quantile, student_t_cdf, student_t_quantile,
    type_b_degrees_of_freedom,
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
            .split(',')
            .map(|v| T::from_f64(v.parse().unwrap()))
            .collect();
        let o: f64 = f[2].parse().unwrap();
        let scale: f64 = f[3].parse().unwrap();
        let bound = k_of(function) * T::EPSILON.to_f64() * scale;
        match call(function, &a) {
            Ok(y) => {
                let err = (y.to_f64() - o).abs();
                if err > bound {
                    failures.push(format!(
                        "{function}({}): got {:e}, oracle {o:e}, bound {bound:e}",
                        f[1],
                        y.to_f64()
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

#[test]
#[ignore = "F3 open: fresh replay silently accepts nonfinite oracle values and scales"]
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
