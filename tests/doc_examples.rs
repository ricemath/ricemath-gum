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
        let (declaration, _) = export.split_once(";").unwrap();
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
