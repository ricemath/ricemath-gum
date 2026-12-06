//! Tests that kill the mutants of the Taylor and second-order callbacks in `capi/src/lib.rs`.
//! Each C result is compared with the core crate result for the same model and inputs.
#![cfg(test)]
use core::ffi::CStr;
use core::ffi::c_void;
use core::ops::{Add, Mul};
use core::ptr;
use ricemath_gum::{Dual, Jet, Model, Scalar};
use ricemath_gum_capi::*;

/// Monomial exponents (of s, t) of the ten slots of a Taylor polynomial of degree 3 in two variables.
const MONO: [(usize, usize); 10] = [
    (0, 0),
    (1, 0),
    (0, 1),
    (2, 0),
    (1, 1),
    (0, 2),
    (3, 0),
    (2, 1),
    (1, 2),
    (0, 3),
];

/// A polynomial in s and t, cut after degree 3.
#[derive(Clone, Copy)]
struct Poly([f64; 10]);
impl Add for Poly {
    type Output = Poly;
    fn add(self, o: Poly) -> Poly {
        let mut r = self.0;
        for (slot, v) in r.iter_mut().zip(o.0) {
            *slot += v;
        }
        Poly(r)
    }
}
impl Mul for Poly {
    type Output = Poly;
    fn mul(self, o: Poly) -> Poly {
        let mut r = [0.0; 10];
        for (ia, &(sa, ta)) in MONO.iter().enumerate() {
            for (ib, &(sb, tb)) in MONO.iter().enumerate() {
                if let Some(ir) = MONO.iter().position(|&m| m == (sa + sb, ta + tb)) {
                    r[ir] += self.0[ia] * o.0[ib];
                }
            }
        }
        Poly(r)
    }
}

/// The test model, written once for any arithmetic type: every input counts, with terms up to degree 3.
fn formula<S: Copy + Add<Output = S> + Mul<Output = S>>(x: &[S], k: impl Fn(f64) -> S) -> S {
    let mut y = k(0.0);
    let mut w = 1.0;
    for a in x {
        y = y + k(w) * *a;
        w += 0.5;
    }
    let (a0, a1, al) = (x[0], x[1], x[x.len() - 1]);
    y + a0 * a0 * a0
        + k(2.0) * a0 * a0 * al
        + k(3.0) * a0 * al * al
        + k(5.0) * al * al * al
        + a1 * a0
}

struct Core;
impl Model<f64> for Core {
    fn eval<S: Scalar<f64>>(&self, x: &[S]) -> S {
        formula(x, |v| S::constant(v))
    }
}

/// Callback body: reads `n` inputs of `stride` numbers, writes the nine coefficients.
unsafe fn body(x: *const f64, n: usize, stride: usize, out: *mut f64) -> f64 {
    // SAFETY: the library passes n inputs of stride numbers each.
    let raw = unsafe { core::slice::from_raw_parts(x, n * stride) };
    let polys: Vec<Poly> = raw
        .chunks(stride)
        .map(|c| {
            let mut p = [0.0; 10];
            p[0] = c[0];
            p[1] = c[1];
            if stride == 10 {
                p[2] = c[2];
            }
            Poly(p)
        })
        .collect();
    let y = formula(&polys, |v| {
        let mut p = [0.0; 10];
        p[0] = v;
        Poly(p)
    });
    // SAFETY: the library gives room for nine coefficients.
    let o = unsafe { core::slice::from_raw_parts_mut(out, 9) };
    o.copy_from_slice(&y.0[1..]);
    y.0[0]
}
unsafe extern "C" fn dual_cb(x: *const f64, n: usize, _: *mut c_void, out: *mut f64) -> f64 {
    // SAFETY: stride 2 is the dual contract.
    unsafe { body(x, n, 2, out) }
}
unsafe extern "C" fn jet_cb(x: *const f64, n: usize, _: *mut c_void, out: *mut f64) -> f64 {
    // SAFETY: stride 10 is the jet contract.
    unsafe { body(x, n, 10, out) }
}

fn close(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= 1e-9 * (1.0 + b.abs()),
        "{what}: {a} vs {b}"
    );
}
fn inputs(n: usize) -> Vec<f64> {
    let mut v = 0.7;
    (0..n)
        .map(|_| {
            v += 0.35;
            if v > 2.0 {
                v -= 1.9;
            }
            v
        })
        .collect()
}

fn check_jet(n: usize, i: usize, j: usize) {
    let x = inputs(n);
    let mut out = [0.0_f64; 10];
    // SAFETY: x holds n values, out ten; the callback follows the jet contract.
    let code = unsafe {
        rm_gum_mixed_derivatives(
            Some(jet_cb),
            ptr::null_mut(),
            x.as_ptr(),
            n,
            i,
            j,
            out.as_mut_ptr(),
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let mut work = vec![Jet::constant(0.0); n];
    let d = ricemath_gum::mixed_derivatives(&Core, &x, i, j, &mut work).unwrap();
    let want = [
        d.value, d.d_i, d.d_j, d.d_ii, d.d_ij, d.d_jj, d.d_iii, d.d_iij, d.d_ijj, d.d_jjj,
    ];
    for (k, (a, b)) in out.iter().zip(want).enumerate() {
        close(*a, b, &format!("n={n} i={i} j={j} field {k}"));
    }
}

#[test]
fn jet_directions_match_core() {
    for (i, j) in [(0, 2), (2, 0), (1, 1), (0, 0), (0, 1), (1, 2), (2, 2)] {
        check_jet(3, i, j);
    }
}

#[test]
fn jet_with_max_inputs_matches_core() {
    check_jet(64, 63, 62);
    check_jet(64, 0, 63);
    check_jet(8, 7, 0);
    check_jet(9, 8, 3);
}

fn check_dual(n: usize) {
    let x = inputs(n);
    let (mut c, mut y) = (vec![0.0_f64; n], 0.0_f64);
    // SAFETY: x and c hold n values, y one; the callback follows the dual contract.
    let code = unsafe {
        rm_gum_sensitivity_coefficients(
            Some(dual_cb),
            ptr::null_mut(),
            x.as_ptr(),
            n,
            c.as_mut_ptr(),
            n,
            &raw mut y,
            ptr::null_mut(),
        )
    };
    assert_eq!(code, 0);
    let mut work = vec![Dual::constant(0.0); n];
    let mut want = vec![0.0; n];
    let wy = ricemath_gum::sensitivity_coefficients(&Core, &x, &mut work, &mut want).unwrap();
    close(y, wy, "value");
    for (k, (a, b)) in c.iter().zip(&want).enumerate() {
        close(*a, *b, &format!("n={n} coefficient {k}"));
    }
}

#[test]
fn dual_sensitivities_match_core() {
    for n in [2, 3, 5] {
        check_dual(n);
    }
}

#[test]
fn dual_with_many_inputs_matches_core() {
    for n in [37, 38, 40, 64] {
        check_dual(n);
    }
}

#[test]
fn second_order_matches_core() {
    for n in [2, 3, 4] {
        let x = inputs(n);
        let u: Vec<f64> = [0.1, 0.17, 0.24, 0.31][..n].to_vec();
        let mut out = 0.0_f64;
        // SAFETY: x and u hold n values; the callback follows the jet contract.
        let code = unsafe {
            rm_gum_second_order_standard_uncertainty(
                Some(jet_cb),
                ptr::null_mut(),
                x.as_ptr(),
                n,
                u.as_ptr(),
                n,
                &raw mut out,
                ptr::null_mut(),
            )
        };
        assert_eq!(code, 0);
        let mut work = vec![Jet::constant(0.0); n];
        let want =
            ricemath_gum::second_order_standard_uncertainty(&Core, &x, &u, &mut work).unwrap();
        close(out, want, &format!("n={n}"));
    }
}

#[test]
fn positioned_kinds_and_names_are_exact() {
    for (kind, name) in [
        (0, c"ok"),
        (1, c"invalid_input"),
        (2, c"no_value"),
        (3, c"no_convergence"),
        (4, c"null_pointer"),
        (5, c"panic"),
        (6, c"unknown_error"),
        (255, c"unknown"),
    ] {
        for high in [0, 256, 65_536, i32::MIN, -256] {
            let code = high | kind;
            assert_eq!(rm_gum_error_kind(code), kind);
            // SAFETY: the export returns a static NUL-terminated string.
            let actual = unsafe { CStr::from_ptr(rm_gum_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}

#[test]
fn detail_text_truncates_at_exact_capacity() {
    let field = "abcdefghijklmnopqrstuvwxyz0123456789";
    let reason = "é".repeat(64);
    // Error text is static in the core; leak only this small test-owned string.
    let reason = Box::leak(reason.into_boxed_str());
    let error = ricemath_gum::Error::InvalidInput {
        name: field,
        reason,
    };
    let detail = fault_of(&error, &["other", field]).detail();
    assert_eq!(detail.code, 513);
    assert_eq!(
        (detail.set, detail.expected, detail.found, detail.index),
        (0, 0, 0, 0)
    );
    assert_eq!(
        (
            detail.expected_value.to_bits(),
            detail.found_value.to_bits()
        ),
        (0, 0)
    );
    // SAFETY: both detail arrays are initialized with a terminating NUL.
    let actual_field = unsafe { CStr::from_ptr(detail.field.as_ptr()) };
    assert_eq!(actual_field.to_bytes(), &field.as_bytes()[..31]);
    // SAFETY: the initialized reason array contains a terminating NUL.
    let actual_reason = unsafe { CStr::from_ptr(detail.reason.as_ptr()) };
    assert_eq!(actual_reason.to_str().unwrap(), "é".repeat(63));
    assert_eq!(detail.field[31], 0);
    assert_eq!(&detail.reason[126..], &[0, 0]);
}

unsafe extern "C" fn bad_jet(_: *const f64, _: usize, _: *mut c_void, out: *mut f64) -> f64 {
    // SAFETY: jet exports supply nine writable coefficient slots.
    unsafe { core::slice::from_raw_parts_mut(out, 9) }.fill(f64::NAN);
    f64::NAN
}

#[test]
fn derivative_errors_preserve_output_and_report_position() {
    let good: RmGumTaylorFn<f64> = Some(jet_cb);
    for (n, model, expected) in [
        (65, good, 769),
        (3, None, 260),
        (3, Some(bad_jet), 2),
        (0, good, 772),
    ] {
        let x = inputs(n);
        let mut out = [-123.0_f64; 10];
        let mut detail = fault_of(&ricemath_gum::Error::NoValue { reason: "dirty" }, &[]).detail();
        // SAFETY: disjoint live buffers cover all lengths; null callback is checked.
        let code = unsafe {
            rm_gum_mixed_derivatives(
                model,
                ptr::null_mut(),
                if n == 0 { ptr::null() } else { x.as_ptr() },
                n,
                0,
                1,
                out.as_mut_ptr(),
                &raw mut detail,
            )
        };
        assert_eq!(code, expected);
        assert_eq!(detail.code, expected);
        assert_eq!(rm_gum_error_kind(code), expected & 255);
        assert_eq!(detail.set, 0);
        assert_eq!(out.map(f64::to_bits), [-123.0_f64; 10].map(f64::to_bits));
    }
}

#[test]
fn error_details_name_kind_argument_and_reason() {
    for (error, kind, position, field, reason) in [
        (
            ricemath_gum::Error::InvalidInput {
                name: "p",
                reason: "outside domain",
            },
            1,
            Some(1),
            "p",
            "outside domain",
        ),
        (
            ricemath_gum::Error::NoValue {
                reason: "nonfinite model",
            },
            2,
            None,
            "",
            "nonfinite model",
        ),
        (
            ricemath_gum::Error::NoConvergence {
                reason: "iteration limit",
            },
            3,
            None,
            "",
            "iteration limit",
        ),
    ] {
        let d = fault_of(&error, &["x", "p"]).detail();
        assert_eq!(rm_gum_error_kind(d.code), kind);
        let argument = (d.code > 255).then(|| (d.code >> 8) - 1);
        assert_eq!(argument, position);
        // SAFETY: detail arrays are initialized, NUL-terminated strings.
        let actual_field = unsafe { CStr::from_ptr(d.field.as_ptr()) };
        // SAFETY: detail reason is initialized and NUL-terminated.
        let actual_reason = unsafe { CStr::from_ptr(d.reason.as_ptr()) };
        assert_eq!(actual_field.to_str().unwrap(), field);
        assert_eq!(actual_reason.to_str().unwrap(), reason);
    }
    let mut d = fault_of(&ricemath_gum::Error::NoValue { reason: "dirty" }, &[]).detail();
    // SAFETY: null out is validated; detail is live writable storage.
    let code = unsafe { rm_gum_normal_cdf(0.0, ptr::null_mut(), &raw mut d) };
    assert_eq!((rm_gum_error_kind(code), (code >> 8) - 1), (4, 1));
    // SAFETY: the C boundary writes initialized NUL-terminated text arrays.
    let field = unsafe { CStr::from_ptr(d.field.as_ptr()) };
    // SAFETY: the boundary writes initialized NUL-terminated reason text.
    let reason = unsafe { CStr::from_ptr(d.reason.as_ptr()) };
    assert_eq!(field, c"out");
    assert_eq!(reason, c"the pointer is null");
    // Kinds 5 and 6 have no argument: panic is boundary-generated and unknown is reserved.
    for (code, name) in [(5, c"panic"), (6, c"unknown_error")] {
        assert_eq!(rm_gum_error_kind(code), code);
        assert_eq!(code >> 8, 0);
        // SAFETY: the name export returns a static NUL-terminated string.
        let actual = unsafe { CStr::from_ptr(rm_gum_error_kind_name(code)) };
        assert_eq!(actual, name);
    }
}
