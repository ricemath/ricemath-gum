//! Symmetry check of a 3 by 3 covariance matrix with distinct off-diagonal entries.
use ricemath_gum::combine::combined_standard_uncertainty_covariance;

#[test]
fn symmetric_three_by_three_matrix_is_accepted() {
    let v = [4.0_f64, 1.0, 2.0, 1.0, 5.0, 0.5, 2.0, 0.5, 6.0];
    // sum of all entries: 4+5+6 + 2*(1+2+0.5) = 22
    let r = combined_standard_uncertainty_covariance(&[1.0, 1.0, 1.0], &v).unwrap();
    assert!((r - 22.0_f64.sqrt()).abs() < 1e-12);
}

#[test]
fn asymmetric_lower_entry_is_rejected() {
    let v = [4.0_f64, 1.0, 2.0, 1.0, 5.0, 0.5, 2.0, 0.75, 6.0];
    assert!(combined_standard_uncertainty_covariance(&[1.0, 1.0, 1.0], &v).is_err());
}
