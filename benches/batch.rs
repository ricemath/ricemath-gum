//! Given benchmark documentation and README, check the measurements and feature contract.
#![cfg(all(test, feature = "simd"))]

#[cfg(test)]
#[path = "../tests/common/mod.rs"]
mod common;

#[test]
fn benchmark_table_has_each_function_type_size_and_three_measurements() {
    // Given the document, when parsed, then every batch case has three positive timings.
    let doc = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/docs/benchmarks.md"))
        .unwrap();
    assert!(
        doc.contains("cargo test --offline --locked -j 2 --release --features simd --bench batch")
    );
    assert!(doc.contains("rustc "));
    assert!(doc.contains("Processor family:"));
    assert!(doc.contains(
        "| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |"
    ));
    let rows: Vec<_> = doc
        .lines()
        .filter(|line| line.starts_with("| type_b_"))
        .collect();
    assert_eq!(rows.len(), 24);
    for function in ["rectangular", "triangular", "arcsine", "degrees_of_freedom"] {
        for kind in ["f32", "f64"] {
            for size in [64, 1000, 100_000] {
                let prefix = format!("| type_b_{function}_batch | {kind} | {size} | ");
                let matches: Vec<_> = rows.iter().filter(|row| row.starts_with(&prefix)).collect();
                assert_eq!(matches.len(), 1, "{prefix}");
                let values: Vec<_> = matches[0]
                    .trim_matches('|')
                    .split('|')
                    .map(str::trim)
                    .collect();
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

type Batch<T> = fn(&[T], &mut [T]) -> Result<(), ricemath_gum::batch::BatchError>;
type Scalar<T> = fn(T) -> Result<T, ricemath_gum::Error>;

#[cfg(test)]
fn measure<T: ricemath_gum::Float>(kind: &str) {
    use core::hint::black_box;
    use core::time::Duration;
    use ricemath_gum::{batch, welch};
    use std::time::Instant;

    let functions: [(&str, Scalar<T>, Batch<T>); 4] = [
        (
            "rectangular",
            welch::type_b_rectangular,
            batch::type_b_rectangular_batch,
        ),
        (
            "triangular",
            welch::type_b_triangular,
            batch::type_b_triangular_batch,
        ),
        (
            "arcsine",
            welch::type_b_arcsine,
            batch::type_b_arcsine_batch,
        ),
        (
            "degrees_of_freedom",
            welch::type_b_degrees_of_freedom,
            batch::type_b_degrees_of_freedom_batch,
        ),
    ];
    for (name, scalar, batch_fn) in functions {
        for size in [64, 1000, 100_000] {
            let input: Vec<T> = (0..size)
                .map(|i| T::from_f64(f64::from(u32::try_from(i % 997).unwrap() + 1) / 1000.0))
                .collect();
            let mut output = vec![T::ZERO; size];
            let mut times = [0.0; 3];
            for (mode, time) in times.iter_mut().enumerate() {
                batch::force_scalar_kernel(mode == 1);
                // Verify all lanes before timing. Allocation and comparisons are not timed.
                batch_fn(&input, &mut output).unwrap();
                for (x, y) in input.iter().zip(&output) {
                    assert_eq!(scalar(*x).unwrap().to_f64().to_bits(), y.to_f64().to_bits());
                }
                let mut run = || {
                    if mode == 0 {
                        for (x, y) in black_box(input.as_slice()).iter().zip(&mut output) {
                            *y = black_box(scalar)(*x).unwrap();
                        }
                    } else {
                        black_box(batch_fn)(black_box(&input), &mut output).unwrap();
                    }
                    black_box(&output);
                };
                run();
                let mut samples = [0.0_f64; 5];
                for sample in &mut samples {
                    let start = Instant::now();
                    let mut repeats = 0_u32;
                    loop {
                        run();
                        repeats += 1;
                        if start.elapsed() >= Duration::from_millis(10) {
                            break;
                        }
                    }
                    *sample = start.elapsed().as_secs_f64() * 1.0e9 / f64::from(repeats);
                }
                samples.sort_by(f64::total_cmp);
                *time = samples[2];
            }
            println!(
                "| type_b_{name}_batch | {kind} | {size} | {:.1} | {:.1} | {:.1} |",
                times[0], times[1], times[2]
            );
        }
    }
    batch::force_scalar_kernel(false);
}

#[cfg(test)]
#[test]
#[ignore = "manual timing run; see docs/benchmarks.md"]
fn benchmark() {
    use ricemath_gum::batch;

    common::replay::<f64, _>("type_b_degrees_of_freedom", |_, _, args| {
        ricemath_gum::welch::type_b_degrees_of_freedom(args[0])
    });
    batch::force_scalar_kernel(false);
    let kernel = batch::batch_kernel();
    assert!(
        kernel != "scalar",
        "this run needs AVX2 or NEON; detected {kernel}"
    );
    println!("Kernel: {kernel}");
    println!(
        "| Function | Type | Elements | Scalar loop (ns) | Scalar batch (ns) | SIMD batch (ns) |"
    );
    println!("| --- | --- | ---: | ---: | ---: | ---: |");
    measure::<f32>("f32");
    measure::<f64>("f64");
}
