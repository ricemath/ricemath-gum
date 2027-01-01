//! Number-form inventories and exact-input boundary checks for the assigned modules.
#![cfg(test)]

mod common;

use ricemath_gum::{Error, Fraction};

#[test]
fn assigned_lists_have_examples_or_reasons_without_questions() {
    // Given the assigned lists, when inspected, then every generated form has an example
    // and every missing form has a reason (criterion 1).
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    if !root.join("docs/number-forms").is_dir() {
        eprintln!("SKIP: docs/number-forms is absent from the crate package");
        return;
    }
    for module in [
        "budget",
        "combine",
        "comparison",
        "conformity",
        "coverage",
        "dual",
        "jet",
        "monte_carlo",
        "normal",
        "sampling",
        "second_order",
        "student_t",
        "summary",
        "welch",
    ] {
        let text =
            std::fs::read_to_string(root.join(format!("docs/number-forms/{module}.tsv"))).unwrap();
        for row in text.lines().skip(1).filter(|line| !line.starts_with('#')) {
            let cells: Vec<_> = row.split('\t').collect();
            assert_eq!(cells.len(), 9, "{module}: {row}");
            assert!(!cells.contains(&"?"), "{module}: {row}");
            if cells[4] != "-" || cells[2] == "rounded" {
                assert!(!cells[7].is_empty(), "{module}: missing example: {row}");
            }
            if cells[1..6].contains(&"-") {
                assert!(!cells[8].is_empty(), "{module}: missing reason: {row}");
            }
        }
    }
}

#[test]
fn exact_scores_preserve_integers_and_validate_the_plain_domain() {
    // Given mixed exact inputs, when a score is calculated, then its fraction is exact,
    // including integers beyond f64 precision, and invalid plain inputs remain errors.
    use ricemath_gum::comparison::z_score_ratio;
    assert_eq!(
        z_score_ratio(7_i32, 1_u32, 4_i64),
        Ok(Fraction::new(3, 2).unwrap())
    );
    assert_eq!(
        z_score_ratio(9_007_199_254_740_993_i64, 9_007_199_254_740_992_u64, (1, 2)),
        Ok(Fraction::from_int(2))
    );
    assert!(matches!(
        z_score_ratio(1, 0, 0),
        Err(Error::InvalidInput { .. })
    ));
    assert!(matches!(
        z_score_ratio((1, 0), 0, 1),
        Err(Error::InvalidInput { .. })
    ));
}

#[test]
fn rounded_root_forms_match_plain_bits_and_refuse_inexact_integers() {
    // Given exact ratios, when rounded forms run, then their bits equal the plain call;
    // an integer f64 cannot represent is refused before the calculation (criterion 2).
    assert_eq!(
        ricemath_gum::normal_cdf_ratio((1, 3)).unwrap().to_bits(),
        ricemath_gum::normal_cdf(1.0_f64 / 3.0).unwrap().to_bits()
    );
    assert!(matches!(
        ricemath_gum::normal_cdf_ratio(9_007_199_254_740_993_i64),
        Err(Error::InvalidInput { name: "z", .. })
    ));
    assert_eq!(
        ricemath_gum::combined_standard_uncertainty_ratio(
            &[3_i32, 2],
            &[(1, 10), (1, 5)],
            &mut [0.0; 4]
        )
        .unwrap()
        .to_bits(),
        ricemath_gum::combined_standard_uncertainty(&[3.0_f64, 2.0], &[0.1, 0.2])
            .unwrap()
            .to_bits()
    );
}

#[test]
fn plain_normal_fixtures_still_replay_for_both_precisions() {
    // Given unchanged fixtures, when the plain function runs, then its original oracle bounds hold.
    let double =
        common::replay::<f64, _>("normal_cdf", |_, _, args| ricemath_gum::normal_cdf(args[0]));
    let single =
        common::replay::<f32, _>("normal_cdf", |_, _, args| ricemath_gum::normal_cdf(args[0]));
    assert_eq!((double.rows, double.error_rows, double.x_rows), (24, 1, 21));
    assert_eq!((single.rows, single.error_rows, single.x_rows), (22, 1, 19));
}
