//! Executable README examples and documentation contract checks.
#![cfg(test)]

mod common;

use core::fmt::Write as _;

#[test]
fn readme_quick_start_replays_reference_values() {
    let report = common::replay::<f64, _>("combined_standard_uncertainty", |_, _, args| {
        let (c, u) = args.split_at(args.len() / 2);
        ricemath_gum::combined_standard_uncertainty(c, u)
    });
    assert_eq!((report.rows, report.error_rows, report.x_rows), (34, 7, 25));
    assert!(report.worst <= 1.0);
}

#[test]
fn readme_rust_blocks_have_exact_test_copies() {
    let readme = include_str!("../README.md");
    let test_source = include_str!("doc_examples.rs");
    let normalized = test_source
        .lines()
        .map(str::trim_start)
        .collect::<Vec<_>>()
        .join("\n");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), EXAMPLES.len());
    for block in blocks {
        let (body, _) = block.split_once("```").unwrap();
        let flat = body
            .lines()
            .map(str::trim_start)
            .collect::<Vec<_>>()
            .join("\n");
        assert!(normalized.contains(flat.trim_end()), "{flat}");
    }
}

#[test]
fn readme_examples_run_and_give_the_printed_result() {
    // Given each README example, when it runs, then its output equals the text block after it.
    let readme = include_str!("../README.md");
    let mut wrong = String::new();
    for (index, block) in readme.split("```rust\n").skip(1).enumerate() {
        let (_, after) = block.split_once("```\n").unwrap();
        let (_, printed) = after.split_once("```text\n").unwrap();
        let (printed, _) = printed.split_once("```").unwrap();
        PRINTED.with(|out| out.borrow_mut().clear());
        EXAMPLES[index]().unwrap();
        let actual = PRINTED.with(|out| out.borrow().clone());
        if actual != printed {
            writeln!(wrong, "example {index}: actual {actual:?}").unwrap();
        }
    }
    assert!(wrong.is_empty(), "{wrong}");
}

#[test]
fn readme_indexes_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    // Generated forms follow their plain function in the README index.
    let generated: std::collections::BTreeSet<String> =
        std::fs::read_dir(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/generated"))
            .unwrap()
            .map(|entry| std::fs::read_to_string(entry.unwrap().path()).unwrap())
            .flat_map(|source| {
                source
                    .lines()
                    .filter_map(|line| {
                        line.strip_prefix("pub fn ")?
                            .split_once('(')
                            .map(|(n, _)| n.to_owned())
                    })
                    .collect::<Vec<_>>()
            })
            .collect();
    let mut count = 0;
    for export in root.split("pub use ").skip(1) {
        let (declaration, _) = export.split_once(';').unwrap();
        let (_, names) = declaration.split_once("::").unwrap();
        for name in names.split(['{', '}', ',']).map(str::trim) {
            if name.starts_with(char::is_lowercase) && !generated.contains(name) {
                assert!(
                    readme.contains(&format!("- [`{name}`](#{name}): returns ")),
                    "missing {name}"
                );
                count += 1;
            }
        }
    }
    assert_eq!(count, 21);
}

fn quoted_values<'a>(document: &'a str, key: &str) -> Vec<&'a str> {
    let (_, tail) = document.split_once(&format!("{key} = ")).unwrap();
    let value = if tail.starts_with('[') {
        tail.split_once(']').unwrap().0
    } else {
        tail.lines().next().unwrap()
    };
    value.split('"').skip(1).step_by(2).collect()
}

#[test]
fn package_and_repository_metadata_meet_search_limits() {
    // Given package and repository metadata, when inspected, then search fields meet their limits.
    let package = include_str!("../Cargo.toml");
    let metadata = include_str!("../docs/metadata.toml");
    for (document, limit) in [(package, 200), (metadata, 350)] {
        let descriptions = quoted_values(document, "description");
        assert_eq!(descriptions.len(), 1);
        assert!(
            descriptions
                .iter()
                .all(|text| !text.is_empty() && text.len() <= limit)
        );
    }
    for (document, key, limit) in [(package, "keywords", 5), (metadata, "topics", 20)] {
        let values = quoted_values(document, key);
        assert!(!values.is_empty() && values.len() <= limit);
        assert!(values.iter().all(|value| {
            !value.is_empty()
                && value
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        }));
    }
    let phrases = quoted_values(metadata, "search_phrases");
    assert!((10..=20).contains(&phrases.len()));
    assert!(phrases.iter().all(|phrase| !phrase.is_empty()));
    let categories = quoted_values(package, "categories");
    assert_ne!(categories.len(), 0);
    assert!(categories.iter().all(|category| {
        [
            "science",
            "mathematics",
            "no-std",
            "embedded",
            "simulation",
            "algorithms",
        ]
        .contains(category)
    }));
}

#[test]
fn guide_pages_have_required_sections_and_exact_test_copies() {
    // Given README tasks, when guides are read, then each page has a tested example and input rules.
    let readme = include_str!("../README.md");
    let source = include_str!("doc_examples.rs");
    let normalized = source
        .lines()
        .map(str::trim_start)
        .collect::<Vec<_>>()
        .join("\n");
    for link in readme
        .split("](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/")
        .skip(1)
        .filter(|link| !link.starts_with("index.md)"))
    {
        let name = link.split_once(')').unwrap().0;
        let path = format!("{}/docs/guide/{name}", env!("CARGO_MANIFEST_DIR"));
        let page = std::fs::read_to_string(path).unwrap();
        for section in ["Inputs", "Errors", "Accuracy", "Pitfalls", "Related"] {
            let heading = format!("## {section}");
            assert!(page.contains(&heading), "{name}: missing {section}");
        }
        assert!(page.lines().count() <= 70, "{name}: too long");
        let blocks: Vec<_> = page.split("```rust\n").skip(1).collect();
        assert!(!blocks.is_empty(), "{name}: no example");
        for block in blocks {
            let (body, _) = block.split_once("```").unwrap();
            assert!(
                normalized.contains(flatten(body).trim_end()),
                "{name}: example differs from test"
            );
        }
    }
}

#[test]
fn combine_standard_uncertainties_block_1() -> Result<(), ricemath_gum::Error> {
    fn main() -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{
            combined_standard_uncertainty, combined_standard_uncertainty_correlated,
            combined_standard_uncertainty_covariance,
        };
        let c = [1.0_f64, 1.0]; // Add two lengths: sensitivities in m/m.
        let u = [0.1, 0.2]; // Chosen standard uncertainties in m.
        let r = [1.0, 0.0, 0.0, 1.0]; // Independent inputs, row-major.
        let v = [u[0] * u[0], 0.0, 0.0, u[1] * u[1]]; // m².
        let uc = combined_standard_uncertainty(&c, &u)?;
        let correlated = combined_standard_uncertainty_correlated(&c, &u, &r)?;
        let covariance = combined_standard_uncertainty_covariance(&c, &v)?;
        println!(
            "u_c = {uc} m; identity correlation = {correlated} m; covariance = {covariance} m"
        );
        assert!((uc - correlated).abs() <= f64::EPSILON);
        assert!((uc - covariance).abs() <= f64::EPSILON);
        Ok(())
    }
    main()
}

#[test]
fn sensitivity_coefficients_and_second_order_uncertainty_block_1() -> Result<(), ricemath_gum::Error>
{
    fn main() -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{
            Dual, Jet, Model, Scalar, mixed_derivatives, second_order_standard_uncertainty,
            sensitivity_coefficients,
        };
        struct Product;
        impl Model<f64> for Product {
            fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
                x[0] * x[1]
            }
        }
        let x = [0.0_f64, 0.0]; // Two length estimates in m.
        let u = [0.1, 0.2]; // Chosen standard uncertainties in m.
        let mut dual = [Dual::constant(0.0); 2];
        let mut jet = [Jet::constant(0.0); 2];
        let mut c = [0.0; 2];
        let y = sensitivity_coefficients(&Product, &x, &mut dual, &mut c)?;
        let derivatives = mixed_derivatives(&Product, &x, 0, 1, &mut jet)?;
        let uc = second_order_standard_uncertainty(&Product, &x, &u, &mut jet)?;
        println!(
            "area = {y} m²; c = {c:?} m; mixed derivative = {}; u_c = {uc} m²",
            derivatives.d_ij
        );
        assert!((uc - u[0] * u[1]).abs() <= f64::EPSILON);
        Ok(())
    }
    main()
}

#[test]
fn welch_satterthwaite_degrees_of_freedom_block_1() -> Result<(), ricemath_gum::Error> {
    fn main() -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{effective_degrees_of_freedom, type_b_degrees_of_freedom};
        let c = [1.0_f64]; // Sensitivity in m/m.
        let u = [0.1]; // Chosen standard uncertainty in m.
        let nu = [10.0]; // Chosen input degrees of freedom, dimensionless.
        let effective = effective_degrees_of_freedom(&c, &u, &nu)?;
        let type_b = type_b_degrees_of_freedom(0.5_f64)?; // Relative uncertainty, not percent.
        let known = type_b_degrees_of_freedom(0.0_f64)?;
        println!("effective degrees of freedom = {effective}; Type B = {type_b}; known = {known}");
        assert!((effective - nu[0]).abs() <= f64::EPSILON * effective);
        assert!(known.is_infinite());
        Ok(())
    }
    main()
}

#[test]
fn normal_and_student_t_quantiles_block_1() -> Result<(), ricemath_gum::Error> {
    fn main() -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{normal_cdf, normal_quantile, student_t_cdf, student_t_quantile};
        let p = 0.5_f64; // Cumulative probability, dimensionless.
        let nu = 1.0_f64; // Degrees of freedom, dimensionless.
        let z = normal_quantile(p)?;
        let t = student_t_quantile(p, nu)?;
        let normal_probability = normal_cdf(z)?;
        let t_probability = student_t_cdf(t, nu)?;
        println!(
            "normal quantile = {z}; t quantile = {t}; CDFs = {normal_probability}, {t_probability}"
        );
        assert!((normal_probability - p).abs() <= f64::EPSILON);
        assert!((t_probability - p).abs() <= f64::EPSILON);
        Ok(())
    }
    main()
}

#[test]
fn coverage_factors_and_expanded_uncertainty_block_1() -> Result<(), ricemath_gum::Error> {
    fn main() -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{coverage_factor, coverage_probability, expanded_uncertainty};
        let uc = 0.1_f64; // Chosen combined standard uncertainty in m.
        let p = 0.95_f64; // Chosen central coverage probability, dimensionless.
        let nu = f64::INFINITY; // Normal coverage; finite positive nu selects Student t.
        let k = coverage_factor(p, nu)?;
        let expanded = expanded_uncertainty(uc, p, nu)?;
        let probability = coverage_probability(k, nu)?;
        println!("k = {k}; expanded uncertainty = {expanded} m; coverage = {probability}");
        assert!((expanded - k * uc).abs() <= f64::EPSILON);
        assert!((probability - p).abs() <= f64::EPSILON);
        Ok(())
    }
    main()
}

#[test]
fn guide_index_covers_readme_tasks_and_questions() {
    // Given README task groups, when the index is read, then every group and question map is present.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let index = std::fs::read_to_string(root.join("docs/guide/index.md")).unwrap();
    let readme = include_str!("../README.md");
    let tasks = readme;
    for link in tasks
        .split("](https://github.com/ricemath/ricemath-gum/blob/main/docs/guide/")
        .skip(1)
        .filter(|link| !link.starts_with("index.md)"))
    {
        let name = link.split_once(')').unwrap().0;
        assert!(index.contains(name), "unindexed task: {name}");
    }
    assert!(index.contains("## Which function do I need?"));
    for question in [
        "correlation",
        "derivatives",
        "Type B",
        "quantile",
        "expanded",
        "budget",
        "Monte Carlo",
    ] {
        assert!(index.contains(question), "missing question: {question}");
    }
}

#[test]
fn worked_examples_page_has_verified_outputs() {
    // Given worked examples, when the page contract runs, then every printed result matches the checked cases.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let pages = root.join("docs/pages");
    if !pages.is_dir() {
        eprintln!(
            "worked examples page check skipped: docs/pages/ is absent from the packaged crate"
        );
        return;
    }
    let page = std::fs::read_to_string(pages.join("examples.md"))
        .expect("worked examples page is missing from docs/");
    for heading in [
        "## Estimate uncertainty in a rectangular plate area",
        "## Check a calibration result with finite degrees of freedom",
        "## Find a voltage limit for a 95 percent normal interval",
    ] {
        assert!(page.contains(heading), "missing example: {heading}");
    }
    for result in [
        "combined standard uncertainty = 0.5 m²",
        "effective degrees of freedom = 10; expanded uncertainty = 0.2228138851986275 mm",
        "coverage factor = 1.9599639845400538; expanded uncertainty = 0.3919927969080108 V",
    ] {
        assert!(page.contains(result), "missing expected result: {result}");
    }
    let uc = ricemath_gum::combined_standard_uncertainty(&[3.0_f64, 2.0], &[0.1, 0.2]).unwrap();
    let area_result = format!("combined standard uncertainty = {uc} m²");
    assert!(
        page.contains(&area_result),
        "wrong area result: {area_result}"
    );

    let effective =
        ricemath_gum::effective_degrees_of_freedom(&[1.0_f64], &[0.1], &[10.0]).unwrap();
    let expanded = ricemath_gum::expanded_uncertainty(0.1_f64, 0.95, effective).unwrap();
    let calibration_result =
        format!("effective degrees of freedom = {effective}; expanded uncertainty = {expanded} mm");
    assert!(
        page.contains(&calibration_result),
        "wrong calibration result: {calibration_result}"
    );

    let k = ricemath_gum::coverage_factor(0.95_f64, f64::INFINITY).unwrap();
    let expanded = ricemath_gum::expanded_uncertainty(0.2_f64, 0.95, f64::INFINITY).unwrap();
    let voltage_result = format!("coverage factor = {k}; expanded uncertainty = {expanded} V");
    assert!(
        page.contains(&voltage_result),
        "wrong voltage result: {voltage_result}"
    );
}

#[test]
fn measurement_uncertainty_budget_block_1() -> Result<(), ricemath_gum::Error> {
    fn main() -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{Dual, Model, Scalar, uncertainty_budget};
        struct Product;
        impl Model<f64> for Product {
            fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
                x[0] * x[1]
            }
        }
        let x = [2.0_f64, 3.0]; // Chosen length estimates in m; output area in m².
        let u = [0.1, 0.2]; // Chosen standard uncertainties in m.
        let nu = [f64::INFINITY; 2]; // Exactly known standard uncertainties.
        let mut work = [Dual::constant(0.0); 2];
        let mut c = [0.0; 2]; // Sensitivities will have units m²/m.
        let b = uncertainty_budget(&Product, &x, &u, &nu, None, 0.95, &mut work, &mut c)?;
        println!(
            "area = {} m²; u_c = {} m²; U = {} m²; c = {c:?} m",
            b.y, b.combined_standard_uncertainty, b.expanded_uncertainty
        );
        assert!((b.y - x[0] * x[1]).abs() <= f64::EPSILON);
        assert!((c[0] - x[1]).abs() <= f64::EPSILON);
        assert!((c[1] - x[0]).abs() <= f64::EPSILON);
        assert!(
            (b.expanded_uncertainty - b.coverage_factor * b.combined_standard_uncertainty).abs()
                <= f64::EPSILON
        );
        Ok(())
    }
    main()
}

#[test]
fn monte_carlo_uncertainty_propagation_block_1() -> Result<(), ricemath_gum::Error> {
    fn main() -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{
            Distribution, Model, RandomSource, Scalar, mc_summary, monte_carlo_fixed,
        };
        struct First;
        impl Model<f64> for First {
            fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
                x[0]
            }
        }
        // A deterministic demonstration stream, as in the crate's rustdoc example.
        struct Counter(u64);
        impl RandomSource for Counter {
            fn next_u64(&mut self) -> u64 {
                self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
                self.0
            }
        }
        let inputs = [Distribution::Rectangular {
            lower: 0.0,
            upper: 1.0,
        }]; // m.
        let mut rng = Counter(0); // Supply a tested random generator for actual measurements.
        let mut x = [0.0]; // One input value in m.
        let mut values = [0.0; 1000]; // Chosen trial count; output values in m.
        let s = monte_carlo_fixed(&First, &inputs, &mut rng, 0.95, &mut x, &mut values)?;
        let replay = mc_summary(&mut values, 0.95)?; // Summarize existing values directly.
        println!("Monte Carlo summary (m): {s:?}");
        assert_eq!(s.mean.to_bits(), replay.mean.to_bits());
        assert!(s.symmetric_low <= s.symmetric_high);
        assert!(s.shortest_low <= s.shortest_high);
        Ok(())
    }
    main()
}

#[test]
fn guide_errors_identify_correlation_and_buffer_limits() {
    // Given documented invalid inputs, when evaluated, then errors identify the constraint.
    use ricemath_gum::{
        Distribution, Dual, Error, Model, RandomSource, Scalar, mc_summary, monte_carlo_adaptive,
        uncertainty_budget,
    };
    struct First;
    impl Model<f64> for First {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0]
        }
    }
    struct NoDraw;
    impl RandomSource for NoDraw {
        fn next_u64(&mut self) -> u64 {
            panic!("insufficient capacity must fail before sampling")
        }
    }
    let result = uncertainty_budget(
        &First,
        &[1.0],
        &[0.1],
        &[10.0],
        Some(&[1.0]),
        0.95,
        &mut [Dual::constant(0.0)],
        &mut [0.0],
    );
    assert!(matches!(
        result,
        Err(Error::InvalidInput { name: "nu", .. })
    ));
    assert!(matches!(
        mc_summary(&mut [1.0_f64], 0.95),
        Err(Error::InvalidInput { name: "values", .. })
    ));
    let inputs = [Distribution::Normal {
        mean: 1.0,
        standard_deviation: 0.1,
    }];
    let result = monte_carlo_adaptive(
        &First,
        &inputs,
        &mut NoDraw,
        0.95,
        2,
        &mut [0.0],
        &mut [0.0; 1],
    );
    assert!(matches!(result, Err(Error::NoConvergence { .. })));
    let result = monte_carlo_adaptive(
        &First,
        &inputs,
        &mut NoDraw,
        0.95,
        0,
        &mut [0.0],
        &mut [0.0; 1],
    );
    assert!(matches!(
        result,
        Err(Error::InvalidInput {
            name: "significant_digits",
            ..
        })
    ));
}

// Generated copies of the README examples: each one prints into a buffer that the test compares.
use core::cell::RefCell;

thread_local! {
    static PRINTED: RefCell<String> = const { RefCell::new(String::new()) };
}

macro_rules! println {
    ($($arg:tt)*) => {
        {
            let text = format!($($arg)*);
            PRINTED.with(|out| {
                let mut out = out.borrow_mut();
                out.push_str(&text);
                out.push('\n');
            });
        }
    };
}

#[rustfmt::skip]
fn readme_example_0() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{combined_standard_uncertainty, expanded_uncertainty};
    // y = x1 * x2 at x1 = 2, x2 = 3; c = (3, 2).
    let c = [3.0_f64, 2.0];
    // Standard uncertainties in the respective input units.
    let u = [0.1, 0.2];
    let uc = combined_standard_uncertainty(&c, &u)?;
    let expanded = expanded_uncertainty(uc, 0.95, f64::INFINITY)?;
    // uc and expanded have the unit of y;
    // probability and factor have no unit.
    println!("combined = {uc}, expanded = {expanded}");
    Ok(())
}

#[rustfmt::skip]
fn readme_example_1() -> Result<(), ricemath_gum::Error> {
    let run = || -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{Error, combined_standard_uncertainty};
        let c = [3.0_f64, 2.0];
        let u = [0.1, -0.2]; // A negative standard uncertainty is not valid.
        match combined_standard_uncertainty(&c, &u) {
            Ok(uc) => println!("combined = {uc}"),
            Err(Error::InvalidInput { name, reason }) => {
                println!("bad input {name}: {reason}");
            }
            Err(error) => println!("error: {error}"),
        }
        Ok(())
    };
    run()
}

#[rustfmt::skip]
fn readme_example_2() -> Result<(), ricemath_gum::Error> {
    let run = || -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::{Model, Scalar};
        struct Product;
        impl Model<f64> for Product {
            fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
                x[0] * x[1]
            }
        }
        println!("eval = {}", Product.eval(&[2.0_f64, 3.0]));
        Ok(())
    };
    run()
}

#[rustfmt::skip]
fn readme_example_3() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::combined_standard_uncertainty;
    let c = [3.0_f64, 2.0];
    let u = [0.1, 0.2];
    println!("{}", combined_standard_uncertainty(&c, &u)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_4() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::combined_standard_uncertainty_correlated;
    let c = [1.0_f64, 1.0];
    let u = [0.1, 0.2];
    let r = [1.0, 0.5, 0.5, 1.0]; // Row by row.
    println!("{}", combined_standard_uncertainty_correlated(&c, &u, &r)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_5() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::combined_standard_uncertainty_covariance;
    let c = [1.0_f64, 1.0];
    let v = [0.01, 0.01, 0.01, 0.04]; // Row by row.
    println!("{}", combined_standard_uncertainty_covariance(&c, &v)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_6() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{Dual, Model, Scalar, sensitivity_coefficients};
    struct Product;
    impl Model<f64> for Product {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0] * x[1]
        }
    }
    let x = [2.0_f64, 3.0];
    let mut work = [Dual::constant(0.0); 2];
    let mut c = [0.0; 2];
    let y = sensitivity_coefficients(&Product, &x, &mut work, &mut c)?;
    println!("y = {y}, c = {c:?}");
    Ok(())
}

#[rustfmt::skip]
fn readme_example_7() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{Jet, Model, Scalar, mixed_derivatives};
    struct Product;
    impl Model<f64> for Product {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0] * x[1]
        }
    }
    let x = [2.0_f64, 3.0];
    let mut work = [Jet::constant(0.0); 2];
    let d = mixed_derivatives(&Product, &x, 0, 1, &mut work)?;
    println!("{d:?}");
    Ok(())
}

#[rustfmt::skip]
fn readme_example_8() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{
        Jet, Model, Scalar, second_order_standard_uncertainty,
    };
    struct Product;
    impl Model<f64> for Product {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0] * x[1]
        }
    }
    let x = [2.0_f64, 3.0];
    let u = [0.1, 0.2];
    let mut work = [Jet::constant(0.0); 2];
    println!(
        "{}",
        second_order_standard_uncertainty(&Product, &x, &u, &mut work)?
    );
    Ok(())
}

#[rustfmt::skip]
fn readme_example_9() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::effective_degrees_of_freedom;
    let c = [3.0_f64, 2.0];
    let u = [0.1, 0.2];
    let nu = [4.0, 9.0];
    println!("{}", effective_degrees_of_freedom(&c, &u, &nu)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_10() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::type_b_degrees_of_freedom;
    println!("{}", type_b_degrees_of_freedom(0.25_f64)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_11() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::normal_cdf;
    println!("{}", normal_cdf(1.96_f64)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_12() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::normal_quantile;
    println!("{}", normal_quantile(0.975_f64)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_13() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::student_t_cdf;
    println!("{}", student_t_cdf(2.0_f64, 5.0)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_14() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::student_t_quantile;
    println!("{}", student_t_quantile(0.975_f64, 5.0)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_15() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::coverage_factor;
    println!("{}", coverage_factor(0.95_f64, 10.0)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_16() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::expanded_uncertainty;
    println!("{}", expanded_uncertainty(0.5_f64, 0.95, 10.0)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_17() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::coverage_probability;
    println!("{}", coverage_probability(2.0_f64, 10.0)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_18() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{Dual, Model, Scalar, uncertainty_budget};
    struct Product;
    impl Model<f64> for Product {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0] * x[1]
        }
    }
    let x = [2.0_f64, 3.0];
    let u = [0.1, 0.2];
    let nu = [f64::INFINITY; 2]; // The standard uncertainties are exact.
    let mut work = [Dual::constant(0.0); 2];
    let mut c = [0.0; 2];
    let b = uncertainty_budget(
        &Product,
        &x,
        &u,
        &nu,
        None,
        0.95,
        &mut work,
        &mut c,
    )?;
    println!("{b:?}");
    Ok(())
}

#[rustfmt::skip]
fn readme_example_19() -> Result<(), ricemath_gum::Error> {
    let run = || -> Result<(), ricemath_gum::Error> {
        use ricemath_gum::uniform_open;
        println!(
            "{} {}",
            uniform_open::<f64>(0),
            uniform_open::<f64>(u64::MAX)
        );
        Ok(())
    };
    run()
}

#[rustfmt::skip]
fn readme_example_20() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{Distribution, RandomSource, sample};
    // A simple stream of numbers for the demonstration.
    struct Counter(u64);
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let distribution = Distribution::Normal {
        mean: 10.0_f64,
        standard_deviation: 0.5,
    };
    // Use a tested random generator for real work.
    let mut rng = Counter(0);
    println!("{}", sample(&distribution, &mut rng)?);
    Ok(())
}

#[rustfmt::skip]
fn readme_example_21() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::mc_summary;
    let mut values = [
        9.8_f64, 10.1, 10.0, 9.9, 10.3, 10.2, 9.7, 10.0, 10.1, 9.9, 10.4,
        9.6, 10.0, 10.2, 9.8,
        10.1, 9.9, 10.0, 10.3, 9.7,
    ];
    let s = mc_summary(&mut values, 0.9)?;
    println!("{s:?}");
    Ok(())
}

#[rustfmt::skip]
fn readme_example_22() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{
        Distribution, Model, RandomSource, Scalar, monte_carlo_fixed,
    };
    struct First;
    impl Model<f64> for First {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0]
        }
    }
    struct Counter(u64);
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let inputs = [Distribution::Rectangular {
        lower: 0.0,
        upper: 1.0,
    }];
    // Use a tested random generator for real work.
    let mut rng = Counter(0);
    let mut x = [0.0];
    let mut values = [0.0; 1000]; // 1000 trials.
    let s = monte_carlo_fixed(
        &First,
        &inputs,
        &mut rng,
        0.95,
        &mut x,
        &mut values,
    )?;
    println!("{s:?}");
    Ok(())
}

#[rustfmt::skip]
fn readme_example_23() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{
        Distribution, Model, RandomSource, Scalar, monte_carlo_adaptive,
    };
    struct First;
    impl Model<f64> for First {
        fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
            x[0]
        }
    }
    struct Counter(u64);
    impl RandomSource for Counter {
        fn next_u64(&mut self) -> u64 {
            self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
            self.0
        }
    }
    let inputs = [Distribution::Rectangular {
        lower: 0.0,
        upper: 1.0,
    }];
    // Use a tested random generator for real work.
    let mut rng = Counter(0);
    let mut x = [0.0];
    let mut values = vec![0.0; 50_000]; // At most 50 000 trials.
    let r = monte_carlo_adaptive(
        &First,
        &inputs,
        &mut rng,
        0.95,
        1,
        &mut x,
        &mut values,
    )?;
    println!("{r:?}");
    Ok(())
}

const EXAMPLES: [fn() -> Result<(), ricemath_gum::Error>; 24] = [
    readme_example_0,
    readme_example_1,
    readme_example_2,
    readme_example_3,
    readme_example_4,
    readme_example_5,
    readme_example_6,
    readme_example_7,
    readme_example_8,
    readme_example_9,
    readme_example_10,
    readme_example_11,
    readme_example_12,
    readme_example_13,
    readme_example_14,
    readme_example_15,
    readme_example_16,
    readme_example_17,
    readme_example_18,
    readme_example_19,
    readme_example_20,
    readme_example_21,
    readme_example_22,
    readme_example_23,
];

fn flatten(body: &str) -> String {
    body.lines()
        .map(str::trim_start)
        .collect::<Vec<_>>()
        .join("\n")
}
