//! Accuracy guard for `normal_quantile` in the subnormal `f32` tail, written while
//! studying the mutant `normal.rs:148` (`newton < hi` to `newton <= hi`).
//!
//! The reference for an `f32` quantile is the `f64` quantile of the same exactly
//! converted probability, rounded once to `f32`. At these two probabilities the real
//! code is 4 ulps from that reference and the mutant is 0 ulps from it, so no correct
//! test can kill the mutant; see `docs/mutants/8-coverage-student-t.md`.
#![cfg(test)]
mod common;

use ricemath_gum::normal_quantile;

/// Subnormal `f32` probabilities found by a sweep of 3 000 000 random inputs; they are
/// the only two of the sweep where the mutant at `normal.rs:148` changes the result.
fn subnormal_probabilities() -> [f32; 2] {
    [8.392_791e-42_f32, 8.308_665e-42_f32]
}

#[test]
fn normal_quantile_f32_subnormal_tail_is_near_f64_rounded() {
    for p in subnormal_probabilities() {
        assert!(p.is_subnormal());
        let got = normal_quantile(p).unwrap();
        let reference = normal_quantile(f64::from(p)).unwrap();
        assert!(reference < 0.0 && reference.is_finite());
        let rounded = reference as f32;
        let ulps = (i64::from(got.to_bits()) - i64::from(rounded.to_bits())).abs();
        assert!(
            ulps <= 4,
            "p = {p:e}: got {got:e}, f64 reference {reference:e}, ulps {ulps}"
        );
        assert!(got < 0.0);
    }
}
