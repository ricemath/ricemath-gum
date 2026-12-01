//! Executable README examples and documentation contract checks.
#![cfg(test)]

mod common;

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
fn readme_quick_start_block_1() -> Result<(), ricemath_gum::Error> {
    use ricemath_gum::{combined_standard_uncertainty, expanded_uncertainty};
    // y = x1 * x2 at x1 = 2, x2 = 3; c = (3, 2).
    let c = [3.0_f64, 2.0];
    let u = [0.1, 0.2]; // Standard uncertainties in the respective input units.
    let uc = combined_standard_uncertainty(&c, &u)?;
    let expanded = expanded_uncertainty(uc, 0.95, f64::INFINITY)?;
    assert!((uc - 0.5).abs() <= 4.0 * f64::EPSILON);
    assert!(expanded > uc);
    // uc and expanded have the unit of y; probability and factor have no unit.
    Ok(())
}

#[test]
fn readme_rust_blocks_have_exact_test_copies() {
    let readme = include_str!("../README.md");
    let test_source = include_str!("doc_examples.rs");
    let normalized = test_source
        .lines()
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    let blocks: Vec<_> = readme.split("```rust\n").skip(1).collect();
    assert_eq!(blocks.len(), 1);
    for block in blocks {
        let (body, _) = block.split_once("```").unwrap();
        assert!(normalized.contains(body.trim_end()));
    }
}

#[test]
fn readme_indexes_every_root_function() {
    let root = include_str!("../src/lib.rs");
    let readme = include_str!("../README.md");
    let mut count = 0;
    for export in root.split("pub use ").skip(1) {
        let (declaration, _) = export.split_once(';').unwrap();
        let (_, names) = declaration.split_once("::").unwrap();
        for name in names.split(['{', '}', ',']).map(str::trim) {
            if name.starts_with(char::is_lowercase) {
                assert!(readme.contains(&format!("| `{name}` |")), "missing {name}");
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
        .map(|line| line.strip_prefix("    ").unwrap_or(line))
        .collect::<Vec<_>>()
        .join("\n");
    for link in readme
        .split("](docs/guide/")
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
                normalized.contains(body.trim_end()),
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
    let (tasks, _) = readme.split_once("## Install").unwrap();
    for link in tasks
        .split("](docs/guide/")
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
fn readme_and_guide_links_resolve_inside_repository() {
    // Given README and guide links, when resolved relative to each page, then every target exists locally.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .canonicalize()
        .unwrap();
    let mut pages = vec![root.join("README.md")];
    for entry in std::fs::read_dir(root.join("docs/guide")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_some_and(|extension| extension == "md") {
            pages.push(path);
        }
    }
    for page in pages {
        let text = std::fs::read_to_string(&page).unwrap();
        for link in text.split("](").skip(1) {
            let target = link.split_once(')').unwrap().0;
            let target = target.split(['#', '?']).next().unwrap();
            let resolved = page
                .parent()
                .unwrap()
                .join(target)
                .canonicalize()
                .unwrap_or_else(|error| panic!("{}: {target}: {error}", page.display()));
            assert!(
                resolved.starts_with(&root),
                "link leaves repository: {target}"
            );
        }
    }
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
        println!(
            "mean = {} m; u = {} m; symmetric = [{}, {}] m; shortest = [{}, {}] m",
            s.mean,
            s.standard_uncertainty,
            s.symmetric_low,
            s.symmetric_high,
            s.shortest_low,
            s.shortest_high
        );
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
