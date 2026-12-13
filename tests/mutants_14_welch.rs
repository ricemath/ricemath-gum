//! Guard test for the equivalent mutant of `src/welch.rs` line 118 (see `docs/mutants/14-welch.md`).
use ricemath_gum::effective_degrees_of_freedom;

#[test]
fn equal_contributions_give_exact_result() {
    // Two equal contributions, each with 4 degrees of freedom: nu_eff = 8.
    let v = effective_degrees_of_freedom(&[1.0_f64, 1.0], &[1.0, 1.0], &[4.0, 4.0]).unwrap();
    assert_eq!(v.to_bits(), 8.0_f64.to_bits());
    let v = effective_degrees_of_freedom(&[1.0_f32, 1.0], &[1.0, 1.0], &[4.0, 4.0]).unwrap();
    assert_eq!(v.to_bits(), 8.0_f32.to_bits());
}

#[test]
fn single_contribution_keeps_its_degrees_of_freedom() {
    let v = effective_degrees_of_freedom(&[2.0_f64], &[0.5], &[7.0]).unwrap();
    assert_eq!(v.to_bits(), 7.0_f64.to_bits());
}
