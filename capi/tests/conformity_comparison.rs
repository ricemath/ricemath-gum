//! Replay the reference rows of tests/data through the C exports, and test invalid input and null pointers.
#![cfg(test)]
use ricemath_gum_capi::*;
use std::ptr;

const CONFORMITY: &str = include_str!("../../tests/data/conformity.tsv");
const COMPARISON: &str = include_str!("../../tests/data/comparison.tsv");

fn nums(s: &str) -> Vec<f64> {
    if s == "-" {
        Vec::new()
    } else {
        s.split([',', ' ']).map(|v| v.parse().unwrap()).collect()
    }
}
fn detail() -> RmGumErrorDetail {
    // SAFETY: an all-zero detail record is valid (integers, floats and char arrays).
    unsafe { core::mem::zeroed() }
}
fn field(d: &RmGumErrorDetail) -> String {
    let b: Vec<u8> = d
        .field
        .iter()
        .take_while(|c| **c != 0)
        .map(|c| c.to_ne_bytes()[0])
        .collect();
    String::from_utf8(b).unwrap()
}
fn near(g: f64, w: f64, mode: &str, tol: f64) -> bool {
    g.to_bits() == w.to_bits() || (g - w).abs() <= if mode == "rel" { tol * w.abs() } else { tol }
}

/// Call one conformity export; returns (status, outputs, decision letter, detail).
fn conformity(name: &str, a: &[f64]) -> (i32, Vec<f64>, Option<char>, RmGumErrorDetail) {
    let mut d = detail();
    let mut o = [f64::NAN; 2];
    let p = o.as_mut_ptr();
    let dp: *mut RmGumErrorDetail = &mut d;
    // SAFETY: every pointer is valid for the stated count and the arguments follow the header.
    let (s, n, letter) = unsafe {
        match name {
            "conformity_probability" => (
                rm_gum_conformity_probability(a[0], a[1], a[2], a[3], a[4], p, dp),
                1,
                None,
            ),
            "nonconformance_probability" => (
                rm_gum_nonconformance_probability(a[0], a[1], a[2], a[3], a[4], p, dp),
                1,
                None,
            ),
            "acceptance_limits" => (
                rm_gum_acceptance_limits(a[0], a[1], a[2], a[3], p, dp),
                2,
                None,
            ),
            "guard_band_simple" => (rm_gum_guard_band_simple(a[0], a[1], p, dp), 1, None),
            "acceptance_limits_guarded" => (
                rm_gum_acceptance_limits_guarded(a[0], a[1], a[2], p, dp),
                2,
                None,
            ),
            "measurement_capability_index" => (
                rm_gum_measurement_capability_index(a[0], a[1], a[2], p, dp),
                1,
                None,
            ),
            "test_uncertainty_ratio" => (
                rm_gum_test_uncertainty_ratio(a[0], a[1], a[2], p, dp),
                1,
                None,
            ),
            "consumer_risk" => (
                rm_gum_consumer_risk(a[0], a[1], a[2], a[3], a[4], a[5], a[6], p, dp),
                1,
                None,
            ),
            "producer_risk" => (
                rm_gum_producer_risk(a[0], a[1], a[2], a[3], a[4], a[5], a[6], p, dp),
                1,
                None,
            ),
            "decision" => {
                let mut dec = -1_i32;
                let s = rm_gum_conformity_decision(
                    a[0],
                    a[1],
                    a[2],
                    a[3],
                    a[4] as i32,
                    a[5],
                    &mut dec,
                    p,
                    dp,
                );
                (
                    s,
                    1,
                    if s == 0 {
                        Some(if dec == 0 { 'A' } else { 'R' })
                    } else {
                        None
                    },
                )
            }
            other => panic!("unknown function {other}"),
        }
    };
    (s, o[..n].to_vec(), letter, d)
}

#[test]
fn conformity_rows_through_c() {
    let (mut values, mut errors) = (0, 0);
    for line in CONFORMITY.lines().filter(|s| !s.starts_with('#')) {
        let f: Vec<&str> = line.split('\t').collect();
        let (s, got, letter, d) = conformity(f[0], &nums(f[1]));
        if f[2] != "-" {
            errors += 1;
            assert_ne!(s, 0, "{line}");
            let kind = rm_gum_error_kind(s);
            if f[2] == "NoValue" {
                assert_eq!(kind, RM_GUM_NO_VALUE, "{line}");
            } else {
                assert_eq!(kind, RM_GUM_INVALID_INPUT, "{line}");
                assert_eq!(field(&d), f[2], "{line}");
            }
            continue;
        }
        values += 1;
        assert_eq!(s, 0, "{line}");
        let tol: f64 = f[6].parse().unwrap();
        let outputs: Vec<&str> = f[3].split(',').collect();
        let want = if letter.is_some() {
            assert_eq!(letter, outputs[0].chars().next(), "{line}");
            &outputs[1..]
        } else {
            &outputs[..]
        };
        assert_eq!(got.len(), want.len(), "{line}");
        for (g, w) in got.iter().zip(want) {
            assert!(near(*g, w.parse().unwrap(), f[5], tol), "{line}: got {g}");
        }
    }
    assert!(values >= 60 && errors >= 20, "{values} {errors}");
}

#[test]
fn absent_limit_as_nan_and_invalid_input() {
    let (s, v, _, _) = conformity(
        "conformity_probability",
        &[0.0, 1.0, f64::INFINITY, f64::NAN, 2.0],
    );
    let (s2, w, _, _) = conformity(
        "conformity_probability",
        &[0.0, 1.0, f64::INFINITY, f64::NEG_INFINITY, 2.0],
    );
    assert_eq!((s, s2), (0, 0));
    assert_eq!(v[0].to_bits(), w[0].to_bits());
    let (s, _, _, d) = conformity("guard_band_simple", &[-1.0, 1.0]);
    assert_eq!(rm_gum_error_kind(s), RM_GUM_INVALID_INPUT);
    assert_eq!(field(&d), "expanded_uncertainty");
    // a bad rule code is invalid input, a null output is a null pointer error, and nothing is written
    let mut d = detail();
    let mut p = 0.5_f64;
    let mut dec = 7_i32;
    // SAFETY: valid pointers; null out_decision is tested on purpose.
    unsafe {
        let s = rm_gum_conformity_decision(0.0, 0.5, -2.0, 2.0, 9, 0.0, &mut dec, &mut p, &mut d);
        assert_eq!(rm_gum_error_kind(s), RM_GUM_INVALID_INPUT);
        assert_eq!((dec, p), (7, 0.5));
        let s = rm_gum_conformity_decision(
            0.0,
            0.5,
            -2.0,
            2.0,
            0,
            0.0,
            ptr::null_mut(),
            &mut p,
            ptr::null_mut(),
        );
        assert_eq!(rm_gum_error_kind(s), RM_GUM_NULL_POINTER);
        let s = rm_gum_en_number(1.0, 1.0, 1.0, 1.0, ptr::null_mut(), &mut d);
        assert_eq!(rm_gum_error_kind(s), RM_GUM_NULL_POINTER);
    }
}

fn comparison(
    f: &str,
    variant: &str,
    p: &[f64],
    q: &[f64],
    i: usize,
) -> (i32, Vec<f64>, RmGumErrorDetail) {
    let mut d = detail();
    let mut o = [f64::NAN; 3];
    let op = o.as_mut_ptr();
    let dp: *mut RmGumErrorDetail = &mut d;
    let mut class = -1_i32;
    // SAFETY: every pointer is valid for the stated count and the arguments follow the header.
    let (s, n) = unsafe {
        match f {
            "en_number" => (rm_gum_en_number(p[0], p[1], p[2], p[3], op, dp), 1),
            "zeta_score" => (rm_gum_zeta_score(p[0], p[1], p[2], p[3], op, dp), 1),
            "z_score" => (rm_gum_z_score(p[0], p[1], p[2], op, dp), 1),
            "z_prime_score" => (rm_gum_z_prime_score(p[0], p[1], p[2], p[3], op, dp), 1),
            "degree_of_equivalence" => (
                rm_gum_degree_of_equivalence(p[0], p[1], p[2], p[3], p[4], op, dp),
                3,
            ),
            "pairwise_degree_of_equivalence" => (
                rm_gum_pairwise_degree_of_equivalence(p[0], p[1], p[2], p[3], op, dp),
                3,
            ),
            "degree_of_equivalence_to_weighted_mean" => (
                rm_gum_degree_of_equivalence_to_weighted_mean(
                    p.as_ptr(),
                    p.len(),
                    q.as_ptr(),
                    q.len(),
                    i,
                    op,
                    dp,
                ),
                3,
            ),
            "score_class" => {
                let kind = ["En", "Zeta", "Z", "ZPrime"]
                    .iter()
                    .position(|k| *k == variant)
                    .unwrap() as i32;
                let s = rm_gum_score_class(p[0], kind, &mut class, dp);
                o[0] = f64::from(class);
                (s, 1)
            }
            "consistency_chi_square" => (
                rm_gum_consistency_chi_square(p.as_ptr(), p.len(), q.as_ptr(), q.len(), op, dp),
                3,
            ),
            "consensus_dersimonian_laird" => (
                rm_gum_consensus_dersimonian_laird(
                    p.as_ptr(),
                    p.len(),
                    q.as_ptr(),
                    q.len(),
                    op,
                    dp,
                ),
                3,
            ),
            "consensus_mandel_paule" => (
                rm_gum_consensus_mandel_paule(p.as_ptr(), p.len(), q.as_ptr(), q.len(), op, dp),
                3,
            ),
            other => panic!("unknown function {other}"),
        }
    };
    (s, o[..n].to_vec(), d)
}

#[test]
fn comparison_rows_through_c() {
    let (mut ok, mut errs) = (0, 0);
    for line in COMPARISON.lines().filter(|s| !s.starts_with('#')).skip(1) {
        let f: Vec<&str> = line.split('\t').collect();
        let (s, got, d) = comparison(f[0], f[1], &nums(f[2]), &nums(f[3]), f[4].parse().unwrap());
        if f[5] != "-" {
            errs += 1;
            assert_ne!(s, 0, "{line}");
            match f[5].strip_prefix("InvalidInput:") {
                Some(name) => {
                    assert_eq!(rm_gum_error_kind(s), RM_GUM_INVALID_INPUT, "{line}");
                    assert_eq!(field(&d), name, "{line}");
                }
                None => assert_eq!(rm_gum_error_kind(s), RM_GUM_NO_VALUE, "{line}"),
            }
            continue;
        }
        ok += 1;
        assert_eq!(s, 0, "{line}");
        let want = nums(f[6]);
        assert_eq!(got.len(), want.len(), "{line}");
        for (g, w) in got.iter().zip(&want) {
            if *w == 0.0 {
                assert!(g.abs() <= 1e-14, "{line}: {g}");
            } else if f[0] == "consistency_chi_square" && *g < 1e-30 {
                assert!(*w < 1e-29, "{line}");
            } else {
                assert!((g - w).abs() <= 1e-12 * w.abs() + 1e-300, "{line}: {g}");
            }
        }
    }
    assert!(ok > 400 && errs >= 24, "{ok} {errs}");
}

#[test]
fn f32_exports_agree() {
    let mut d = detail();
    let (mut a, mut b) = (0.0_f32, 0.0_f64);
    // SAFETY: valid pointers.
    unsafe {
        assert_eq!(
            rm_gum_zeta_score_f32(10.3, 0.2, 10.0, 0.1, &mut a, &mut d),
            0
        );
        assert_eq!(rm_gum_zeta_score(10.3, 0.2, 10.0, 0.1, &mut b, &mut d), 0);
    }
    assert!((f64::from(a) - b).abs() <= 1e-4 * b.abs());
}
