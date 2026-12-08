//! Accuracy guard for `normal_quantile` in the subnormal `f32` tail, written while
//! studying the mutant `normal.rs:148` (`newton < hi` to `newton <= hi`).
//!
//! The reference for an `f32` quantile is the `f64` quantile of the same exactly
//! converted probability. At these two probabilities the real code is 4 ulps from that
//! reference rounded to `f32` and the mutant is 0 ulps from it, so no correct test can
//! kill the mutant; see `docs/mutants/8-coverage-student-t.md`.
#![cfg(test)]
mod common;

use ricemath_gum::normal_quantile;

/// Bits of the subnormal `f32` probabilities `8.392791e-42` and `8.308665e-42`, found by a
/// sweep of 3 000 000 random inputs; they are the only two of the sweep where the mutant at
/// `normal.rs:148` changes the result.
const SUBNORMAL_P_BITS: [u32; 2] = [5989, 5929];

#[test]
fn normal_quantile_f32_subnormal_tail_is_near_f64_reference() {
    for bits in SUBNORMAL_P_BITS {
        let p = f32::from_bits(bits);
        assert!(p.is_subnormal());
        let got = normal_quantile(p).unwrap();
        let reference = normal_quantile(f64::from(p)).unwrap();
        assert!(got < 0.0 && reference < 0.0 && reference.is_finite());
        // One f32 ulp at `got` (the next value away from zero is one ulp larger in magnitude).
        let ulp = f64::from(f32::from_bits(got.to_bits() + 1)) - f64::from(got);
        let error = (f64::from(got) - reference).abs();
        assert!(
            error <= 4.5 * ulp.abs(),
            "p = {p:e}: got {got:e}, f64 reference {reference:e}, error {error:e}"
        );
    }
}

#[test]
fn normal_quantile_fixture_rows_still_replay() {
    let report = common::replay::<f64, _>("normal_quantile", |_, _, a| normal_quantile(a[0]));
    assert!(report.rows > 0);
    let report = common::replay::<f32, _>("normal_quantile", |_, _, a| normal_quantile(a[0]));
    assert!(report.rows > 0);
}
