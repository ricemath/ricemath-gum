//! Given benchmark documentation and README, check the measurements and feature contract.
#![cfg(test)]

mod common;

#[test]
fn benchmark_table_has_each_function_type_size_and_three_measurements() {
    // Given the document, when parsed, then every batch case has three positive timings.
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
        .unwrap();
    assert!(doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch"));
    assert!(doc.contains("rustc "));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains("| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |"));
    let rows: Vec<_> = doc.lines().filter(|line| line.starts_with("| type_b_")).collect();
    assert_eq!(rows.len(), 24);
    for function in ["rectangular", "triangular", "arcsine", "degrees_of_freedom"] {
        for kind in ["f32", "f64"] {
            for size in [64, 1000, 100_000] {
                let prefix = format!("| type_b_{function}_batch | {kind} | {size} | ");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "{prefix}");
                let values: Vec<_> = matches[0].trim_matches('|').split('|').map(str::trim).collect();
                assert_eq!(values.len(), 6);
                for value in &values[3..] {
                    let timing: f64 = value.parse().unwrap();
                    assert!(timing.is_finite() && timing > 0.0);
                }
            }
        }
    }
}

#[test]
fn readme_explains_simd_activation_and_equal_bits() {
    // Given the README, when read, then activation and the result contract are explicit.
    let readme = include_str!("../README.md");
    assert!(readme.contains("features = [\"simd\"]"));
    assert!(readme.contains("same bits as the scalar function"));
    assert!(readme.contains("docs/benchmarks.md"));
}
