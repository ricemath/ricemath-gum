//! Thin C layer over ricemath-gum, with no formulas or mutable state of its own.
//! Status zero means success; otherwise the low byte is the error kind and the
//! upper bytes encode the one-based argument position, if known. Outputs are
//! written once on success and kept unchanged on error. Returned strings are static.
//! The four model-derivative functions (`sensitivity_coefficients`, `mixed_derivatives`,
//! `second_order_standard_uncertainty`, `uncertainty_budget`) require Rust `Scalar` models:
//! C callbacks cannot evaluate dual numbers or jets. C callers supply coefficients.
#![cfg_attr(not(feature = "std"), no_std)]

use core::ffi::c_char;
use ricemath_gum::Error;

// The core functions return errors and do not panic. A static library is the last Rust artifact of a firmware image, so it must hold the handler.
#[cfg(all(not(feature = "std"), target_os = "none"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// Success.
pub const RM_GUM_OK: i32 = 0;
/// `InvalidInput` from the core.
pub const RM_GUM_INVALID_INPUT: i32 = 1;
/// `NoValue` from the core.
pub const RM_GUM_NO_VALUE: i32 = 2;
/// `NoConvergence` from the core.
pub const RM_GUM_NO_CONVERGENCE: i32 = 3;
/// A required pointer is null, including an empty slice pointer.
pub const RM_GUM_NULL_POINTER: i32 = 4;
/// A panic caught with the std feature.
pub const RM_GUM_PANIC: i32 = 5;
/// An error variant unknown to this version.
pub const RM_GUM_UNKNOWN_ERROR: i32 = 6;

/// Caller-owned details, shared by the f64 and f32 entry points.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RmGumErrorDetail {
    /// Encoded status, or zero on success.
    pub code: i32,
    /// Bits indicating which numeric fields are valid.
    pub set: u32,
    /// Expected count, valid only with `RM_GUM_DETAIL_EXPECTED`.
    pub expected: u64,
    /// Actual count, valid only with `RM_GUM_DETAIL_FOUND`.
    pub found: u64,
    /// Element index, valid only with `RM_GUM_DETAIL_INDEX`.
    pub index: u64,
    /// Expected value, valid only with `RM_GUM_DETAIL_EXPECTED_VALUE`.
    pub expected_value: f64,
    /// Actual value, valid only with `RM_GUM_DETAIL_FOUND_VALUE`.
    pub found_value: f64,
    /// Core input name as NUL-terminated UTF-8.
    pub field: [c_char; 32],
    /// Reason as NUL-terminated UTF-8.
    pub reason: [c_char; 128],
}
/// The expected count is valid.
pub const RM_GUM_DETAIL_EXPECTED: u32 = 1;
/// The actual count is valid.
pub const RM_GUM_DETAIL_FOUND: u32 = 2;
/// The element index is valid.
pub const RM_GUM_DETAIL_INDEX: u32 = 4;
/// The expected value is valid.
pub const RM_GUM_DETAIL_EXPECTED_VALUE: u32 = 8;
/// The actual value is valid.
pub const RM_GUM_DETAIL_FOUND_VALUE: u32 = 16;

/// Compact error for C boundary operations, with no stored state.
#[derive(Clone, Copy, Debug)]
pub struct Fault {
    code: i32,
    field: &'static str,
    reason: &'static str,
}
impl Fault {
    /// Expand this fault to a fully initialized caller detail value.
    #[must_use]
    pub fn detail(&self) -> RmGumErrorDetail {
        let mut d = RmGumErrorDetail {
            code: self.code,
            set: 0,
            expected: 0,
            found: 0,
            index: 0,
            expected_value: 0.0,
            found_value: 0.0,
            field: [0; 32],
            reason: [0; 128],
        };
        copy_text(self.field, &mut d.field);
        copy_text(self.reason, &mut d.reason);
        d
    }
}
fn copy_text(text: &str, dst: &mut [c_char]) {
    let mut end = text.len().min(dst.len().saturating_sub(1));
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    for (byte, slot) in text.bytes().take(end).zip(dst.iter_mut()) {
        *slot = c_char::from_ne_bytes([byte]);
    }
}
/// Preserve the core name and reason alongside the existing C status code.
#[must_use]
pub fn fault_of(e: &Error, inputs: &[&str]) -> Fault {
    let (field, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    Fault {
        code: error_code(e, inputs),
        field,
        reason,
    }
}
fn finish(result: Result<(), Fault>, detail: *mut RmGumErrorDetail) -> i32 {
    let fault = result.err().unwrap_or(Fault {
        code: 0,
        field: "",
        reason: "",
    });
    if !detail.is_null() {
        // SAFETY: the export requires aligned writable storage disjoint from other arguments.
        unsafe { detail.write(fault.detail()) };
    }
    fault.code
}

/// Encode a core error and its position among the C argument names.
#[must_use]
pub fn error_code(e: &Error, inputs: &[&str]) -> i32 {
    match e {
        Error::InvalidInput { name, .. } => {
            let position = inputs
                .iter()
                .position(|input| input == name)
                .and_then(|k| i32::try_from(k).ok())
                .and_then(|k| k.checked_add(1))
                .and_then(|k| k.checked_mul(256))
                .and_then(|k| k.checked_add(RM_GUM_INVALID_INPUT));
            position.unwrap_or(RM_GUM_INVALID_INPUT)
        }
        Error::NoValue { .. } => RM_GUM_NO_VALUE,
        Error::NoConvergence { .. } => RM_GUM_NO_CONVERGENCE,
        _ => RM_GUM_UNKNOWN_ERROR,
    }
}

/// Return the low-byte status kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_error_kind(code: i32) -> i32 {
    code & 255
}

/// Return the static NUL-terminated name of the status kind.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_error_kind_name(code: i32) -> *const c_char {
    match rm_gum_error_kind(code) {
        RM_GUM_OK => c"ok".as_ptr(),
        RM_GUM_INVALID_INPUT => c"invalid_input".as_ptr(),
        RM_GUM_NO_VALUE => c"no_value".as_ptr(),
        RM_GUM_NO_CONVERGENCE => c"no_convergence".as_ptr(),
        RM_GUM_NULL_POINTER => c"null_pointer".as_ptr(),
        RM_GUM_PANIC => c"panic".as_ptr(),
        RM_GUM_UNKNOWN_ERROR => c"unknown_error".as_ptr(),
        _ => c"unknown".as_ptr(),
    }
}

/// Return the static NUL-terminated core version.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_version() -> *const c_char {
    static VERSION: [u8; ricemath_gum::VERSION.len() + 1] = const {
        let mut bytes = [0; ricemath_gum::VERSION.len() + 1];
        let mut src = ricemath_gum::VERSION.as_bytes();
        let mut dst: &mut [u8] = &mut bytes;
        while let ([head, tail @ ..], [slot, rest @ ..]) = (src, dst) {
            *slot = *head;
            src = tail;
            dst = rest;
        }
        bytes
    };
    VERSION.as_ptr().cast()
}

fn call<T>(out: *mut T, names: &[&str], f: impl FnOnce() -> Result<T, Error>) -> Result<(), Fault> {
    #[cfg(feature = "std")]
    let Ok(result) = std::panic::catch_unwind(core::panic::AssertUnwindSafe(f)) else {
        return Err(Fault {
            code: RM_GUM_PANIC,
            field: "",
            reason: "the library had an internal error",
        });
    };
    #[cfg(not(feature = "std"))]
    let result = f();
    match result {
        Ok(value) => {
            // SAFETY: every caller checks null and requires aligned, writable storage.
            unsafe { out.write(value) };
            Ok(())
        }
        Err(e) => Err(fault_of(&e, names)),
    }
}

macro_rules! scalar {
    ($doc:literal, $f:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar!(@one $doc, $f, f64, $core, $($arg),+);
        scalar!(@one $doc, $f32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $f:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// A non-null out must be aligned and writable for one result.
        /// `detail` is null, or aligned and valid for a write of one struct, and
        /// does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $ty,)+ out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &[$(stringify!($arg),)+ "out"];
            let result = if out.is_null() {
                Err(Fault { code: RM_GUM_NULL_POINTER + 256 * i32::try_from(names.len()).unwrap_or(0),
                    field: "out", reason: "the pointer is null" })
            } else { call(out, names, || $core($($arg),+)) };
            finish(result, detail)
        }
    };
}
macro_rules! slices {
    ($doc:literal, $f:ident, $f32:ident, $core:path, $($arg:ident, $len:ident),+) => {
        slices!(@one $doc, $f, f64, $core, $($arg, $len),+);
        slices!(@one $doc, $f32, f32, $core, $($arg, $len),+);
    };
    (@one $doc:literal, $f:ident, $ty:ty, $core:path, $($arg:ident, $len:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// Non-null inputs must be aligned, readable for their lengths, and within
        /// one allocation with byte size at most `isize::MAX`. Out must be aligned,
        /// writable for one result, and disjoint from all inputs.
        /// `detail` is null, or aligned and valid for a write of one struct, and
        /// does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: *const $ty, $len: usize,)+ out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &[$(stringify!($arg), stringify!($len),)+ "out"];
            let result = (|| {
                for ((k, name), null) in names.iter().enumerate().zip([$($arg.is_null(), false,)+ out.is_null()]) {
                    if null { return Err(Fault {
                        code: RM_GUM_NULL_POINTER + 256 * (i32::try_from(k).unwrap_or(0) + 1),
                        field: name, reason: "the pointer is null" }); }
                }
                $(// SAFETY: the caller guarantees a readable allocation and valid slice size; null was checked.
                let $arg = unsafe { core::slice::from_raw_parts($arg, $len) };)+
                call(out, names, || $core($($arg),+))
            })();
            finish(result, detail)
        }
    };
}
macro_rules! bits {
    ($doc:literal, $f:ident, $f32:ident, $core:path, $arg:ident) => {
        bits!(@one $doc, $f, f64, $core, $arg);
        bits!(@one $doc, $f32, f32, $core, $arg);
    };
    (@one $doc:literal, $f:ident, $ty:ty, $core:path, $arg:ident) => {
        #[doc = $doc]
        /// # Safety
        /// A non-null out must be aligned and writable for one result.
        /// `detail` is null, or aligned and valid for a write of one struct, and
        /// does not overlap another argument. The library does not check overlap.
        /// A thread or task uses its own struct for each call in progress.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($arg: u64, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let result = if out.is_null() {
                Err(Fault { code: RM_GUM_NULL_POINTER + 512, field: "out", reason: "the pointer is null" })
            } else { call(out, &[stringify!($arg), "out"], || Ok($core($arg))) };
            finish(result, detail)
        }
    };
}

scalar! { "Standard normal CDF.", rm_gum_normal_cdf, rm_gum_normal_cdf_f32, ricemath_gum::normal::normal_cdf, z }
scalar! { "Standard normal quantile.", rm_gum_normal_quantile, rm_gum_normal_quantile_f32, ricemath_gum::normal::normal_quantile, p }
scalar! { "Student t CDF.", rm_gum_student_t_cdf, rm_gum_student_t_cdf_f32, ricemath_gum::student_t::student_t_cdf, t, nu }
scalar! { "Student t quantile.", rm_gum_student_t_quantile, rm_gum_student_t_quantile_f32, ricemath_gum::student_t::student_t_quantile, p, nu }
scalar! { "Coverage factor.", rm_gum_coverage_factor, rm_gum_coverage_factor_f32, ricemath_gum::coverage::coverage_factor, p, nu }
scalar! { "Expanded uncertainty.", rm_gum_expanded_uncertainty, rm_gum_expanded_uncertainty_f32, ricemath_gum::coverage::expanded_uncertainty, u_c, p, nu }
scalar! { "Coverage probability.", rm_gum_coverage_probability, rm_gum_coverage_probability_f32, ricemath_gum::coverage::coverage_probability, k, nu }
scalar! { "Type B degrees of freedom.", rm_gum_type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom_f32, ricemath_gum::welch::type_b_degrees_of_freedom, relative_uncertainty }
slices! { "Combined standard uncertainty.", rm_gum_combined_standard_uncertainty, rm_gum_combined_standard_uncertainty_f32, ricemath_gum::combine::combined_standard_uncertainty, c, c_len, u, u_len }
slices! { "Combined uncertainty with correlations.", rm_gum_combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated_f32, ricemath_gum::combine::combined_standard_uncertainty_correlated, c, c_len, u, u_len, r, r_len }
slices! { "Combined uncertainty with covariances.", rm_gum_combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance_f32, ricemath_gum::combine::combined_standard_uncertainty_covariance, c, c_len, v, v_len }
slices! { "Effective degrees of freedom.", rm_gum_effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom_f32, ricemath_gum::welch::effective_degrees_of_freedom, c, c_len, u, u_len, nu, nu_len }
bits! { "Uniform value in the open unit interval.", rm_gum_uniform_open, rm_gum_uniform_open_f32, ricemath_gum::sampling::uniform_open, bits }
#[cfg(test)]
mod tests {
    use super::*;
    use core::ffi::CStr;

    fn check_detail(d: &RmGumErrorDetail, code: i32, field: &str, reason: &str) {
        assert_eq!(d.code, code);
        assert_eq!((d.set, d.expected, d.found, d.index), (0, 0, 0, 0));
        assert_eq!(
            (d.expected_value.to_bits(), d.found_value.to_bits()),
            (0, 0)
        );
        for (bytes, text) in [(d.field.as_slice(), field), (d.reason.as_slice(), reason)] {
            let mut expected = text.bytes().map(|b| c_char::from_ne_bytes([b]));
            for byte in bytes {
                assert_eq!(*byte, expected.next().unwrap_or(0));
            }
            assert!(expected.next().is_none());
        }
    }
    fn dirty_detail() -> RmGumErrorDetail {
        RmGumErrorDetail {
            code: -1,
            set: 31,
            expected: 1,
            found: 2,
            index: 3,
            expected_value: 4.0,
            found_value: 5.0,
            field: [1; 32],
            reason: [1; 128],
        }
    }
    #[test]
    fn detail_layout() {
        use core::mem::{offset_of, size_of};
        assert_eq!(size_of::<RmGumErrorDetail>(), 208);
        assert_eq!(
            [
                offset_of!(RmGumErrorDetail, code),
                offset_of!(RmGumErrorDetail, set),
                offset_of!(RmGumErrorDetail, expected),
                offset_of!(RmGumErrorDetail, found),
                offset_of!(RmGumErrorDetail, index),
                offset_of!(RmGumErrorDetail, expected_value),
                offset_of!(RmGumErrorDetail, found_value),
                offset_of!(RmGumErrorDetail, field),
                offset_of!(RmGumErrorDetail, reason)
            ],
            [0, 4, 8, 16, 24, 32, 40, 48, 80]
        );
        assert_eq!(
            [
                RM_GUM_DETAIL_EXPECTED,
                RM_GUM_DETAIL_FOUND,
                RM_GUM_DETAIL_INDEX,
                RM_GUM_DETAIL_EXPECTED_VALUE,
                RM_GUM_DETAIL_FOUND_VALUE
            ],
            [1, 2, 4, 8, 16]
        );
    }
    macro_rules! detail_calls {
        ($test:ident, $ty:ty, $quantile:ident, $t:ident, $combined:ident, $uniform:ident) => {
            #[test]
            fn $test() {
                let c: [$ty; 2] = [1.0, 2.0];
                let u: [$ty; 1] = [0.1];
                let marker: $ty = -123.0;
                for case in 0..5 {
                    let mut d = dirty_detail();
                    let mut out = marker;
                    let (code, field, reason) = match case {
                        0 => (257, "p", "must be finite and strictly between 0 and 1"),
                        1 => (513, "nu", "must be finite and positive"),
                        2 => (769, "u", "has the wrong length"),
                        3 => (772, "u", "the pointer is null"),
                        _ => (516, "out", "the pointer is null"),
                    };
                    for detail in [&raw mut d, core::ptr::null_mut()] {
                        // SAFETY: non-null pointers refer to live disjoint storage; nulls are checked.
                        let status = unsafe {
                            match case {
                                0 => $quantile(1.5, &mut out, detail),
                                1 => $t(0.0, 0.0, &mut out, detail),
                                2 => $combined(c.as_ptr(), 2, u.as_ptr(), 1, &mut out, detail),
                                3 => {
                                    $combined(c.as_ptr(), 2, core::ptr::null(), 1, &mut out, detail)
                                }
                                _ => $uniform(0, core::ptr::null_mut(), detail),
                            }
                        };
                        assert_eq!(status, code);
                        assert_eq!(out.to_bits(), marker.to_bits());
                    }
                    check_detail(&d, code, field, reason);
                    // SAFETY: out and detail are writable and disjoint.
                    assert_eq!(unsafe { $uniform(0, &mut out, &mut d) }, 0);
                    check_detail(&d, 0, "", "");
                }
            }
        };
    }
    detail_calls!(
        details_double,
        f64,
        rm_gum_normal_quantile,
        rm_gum_student_t_cdf,
        rm_gum_combined_standard_uncertainty,
        rm_gum_uniform_open
    );
    detail_calls!(
        details_single,
        f32,
        rm_gum_normal_quantile_f32,
        rm_gum_student_t_cdf_f32,
        rm_gum_combined_standard_uncertainty_f32,
        rm_gum_uniform_open_f32
    );
    #[test]
    fn core_faults_and_text() {
        for (e, inputs, code, field, reason) in [
            (
                Error::InvalidInput {
                    name: "nu",
                    reason: "r",
                },
                &["t", "nu", "out"][..],
                513,
                "nu",
                "r",
            ),
            (
                Error::InvalidInput {
                    name: "zz",
                    reason: "r",
                },
                &["z"][..],
                1,
                "zz",
                "r",
            ),
            (
                Error::NoValue {
                    reason: "the result is not a finite value of the type",
                },
                &[][..],
                2,
                "",
                "the result is not a finite value of the type",
            ),
            (
                Error::NoConvergence {
                    reason: "quantile iteration",
                },
                &[][..],
                3,
                "",
                "quantile iteration",
            ),
        ] {
            check_detail(&fault_of(&e, inputs).detail(), code, field, reason);
        }
        for (text, cut) in [
            (
                "1234567890123456789012345678901",
                "1234567890123456789012345678901",
            ),
            (
                "12345678901234567890123456789012",
                "1234567890123456789012345678901",
            ),
            (
                "1234567890123456789012345678901234567890",
                "1234567890123456789012345678901",
            ),
            (
                "123456789012345678901234567890é",
                "123456789012345678901234567890",
            ),
        ] {
            check_detail(
                &Fault {
                    code: 1,
                    field: text,
                    reason: text,
                }
                .detail(),
                1,
                cut,
                text,
            );
        }
    }
    #[cfg(feature = "std")]
    #[test]
    fn independent_threads() {
        let handles = [(0, 257, "p"), (1, 513, "nu"), (2, 769, "u"), (3, 772, "u")].map(
            |(case, code, field)| {
                std::thread::spawn(move || {
                    let mut d = dirty_detail();
                    let mut out = -123.0;
                    let c = [1.0, 2.0];
                    let u = [0.1];
                    // SAFETY: each thread owns all storage; null inputs are checked.
                    let status = unsafe {
                        match case {
                            0 => rm_gum_normal_quantile(1.5, &mut out, &mut d),
                            1 => rm_gum_student_t_cdf_f32(0.0, 0.0, &mut 0.0, &mut d),
                            2 => rm_gum_combined_standard_uncertainty(
                                c.as_ptr(),
                                2,
                                u.as_ptr(),
                                1,
                                &mut out,
                                &mut d,
                            ),
                            _ => rm_gum_combined_standard_uncertainty_f32(
                                [1.0, 2.0].as_ptr(),
                                2,
                                core::ptr::null(),
                                1,
                                &mut 0.0,
                                &mut d,
                            ),
                        }
                    };
                    assert_eq!(status, code);
                    let expected = fault_of(
                        &Error::InvalidInput {
                            name: field,
                            reason: "",
                        },
                        &[],
                    )
                    .detail();
                    assert_eq!(d.field, expected.field);
                    assert_eq!(d.code, code);
                })
            },
        );
        for handle in handles {
            handle.join().unwrap();
        }
    }

    macro_rules! fixture {
        ($test:ident, $test32:ident, $core:path, $c:ident, $c32:ident, ($($a:expr),*), ($($b:expr),*)) => {
            fixture!(@one $test, f64, $core, $c, ($($a),*));
            fixture!(@one $test32, f32, $core, $c32, ($($b),*));
        };
        (@one $test:ident, $ty:ty, $core:path, $c:ident, ($($a:expr),*)) => {
            #[test]
            fn $test() {
                use $core as function;
                let expected = function::<$ty>($($a),*).unwrap();
                let mut out: $ty = -123.0;
                // SAFETY: arguments are live arrays or values, and out is writable.
                let status = unsafe { $c($($a),*, &mut out, core::ptr::null_mut()) };
                assert_eq!(status, RM_GUM_OK);
                assert_eq!(out.to_bits(), expected.to_bits());
            }
        };
        (@slice $test:ident, $test32:ident, $core:path, $c:ident, $c32:ident, ($($a:expr),*), ($($b:expr),*)) => {
            fixture!(@slice_one $test, f64, $core, $c, ($($a),*));
            fixture!(@slice_one $test32, f32, $core, $c32, ($($b),*));
        };
        (@slice_one $test:ident, $ty:ty, $core:path, $c:ident, ($($a:expr),*)) => {
            #[test]
            fn $test() {
                use $core as function;
                let expected = function::<$ty>($(&$a),*).unwrap();
                let mut out: $ty = -123.0;
                // SAFETY: the arrays are readable for their lengths and out is writable.
                let status = unsafe { $c($($a.as_ptr(), $a.len()),*, &mut out, core::ptr::null_mut()) };
                assert_eq!(status, RM_GUM_OK);
                assert_eq!(out.to_bits(), expected.to_bits());
            }
        };
    }
    fixture! { normal_cdf, normal_cdf_f32, ricemath_gum::normal::normal_cdf, rm_gum_normal_cdf, rm_gum_normal_cdf_f32, (-37.5), (<f32 as ricemath_gum::Float>::from_f64(-10.0)) }
    fixture! { normal_quantile, normal_quantile_f32, ricemath_gum::normal::normal_quantile, rm_gum_normal_quantile, rm_gum_normal_quantile_f32, (1e-300), (<f32 as ricemath_gum::Float>::from_f64(1.000_000_003_171_076_9e-30)) }
    fixture! { student_t_cdf, student_t_cdf_f32, ricemath_gum::student_t::student_t_cdf, rm_gum_student_t_cdf, rm_gum_student_t_cdf_f32, (-100_000_000.0, 0.5), (<f32 as ricemath_gum::Float>::from_f64(-100_000_000.0), <f32 as ricemath_gum::Float>::from_f64(0.5)) }
    fixture! { student_t_quantile, student_t_quantile_f32, ricemath_gum::student_t::student_t_quantile, rm_gum_student_t_quantile, rm_gum_student_t_quantile_f32, (1e-10, 0.5), (<f32 as ricemath_gum::Float>::from_f64(1.000_000_013_351_432e-10), <f32 as ricemath_gum::Float>::from_f64(0.5)) }
    fixture! { coverage_factor, coverage_factor_f32, ricemath_gum::coverage::coverage_factor, rm_gum_coverage_factor, rm_gum_coverage_factor_f32, (0.5, 1.0), (<f32 as ricemath_gum::Float>::from_f64(0.5), <f32 as ricemath_gum::Float>::from_f64(1.0)) }
    fixture! { expanded_uncertainty, expanded_uncertainty_f32, ricemath_gum::coverage::expanded_uncertainty, rm_gum_expanded_uncertainty, rm_gum_expanded_uncertainty_f32, (0.0, 0.95, 2.0), (<f32 as ricemath_gum::Float>::from_f64(0.0), <f32 as ricemath_gum::Float>::from_f64(0.949_999_988_079_071), <f32 as ricemath_gum::Float>::from_f64(2.0)) }
    fixture! { coverage_probability, coverage_probability_f32, ricemath_gum::coverage::coverage_probability, rm_gum_coverage_probability, rm_gum_coverage_probability_f32, (0.0, 1.0), (<f32 as ricemath_gum::Float>::from_f64(0.0), <f32 as ricemath_gum::Float>::from_f64(1.0)) }
    fixture! { type_b_degrees_of_freedom, type_b_degrees_of_freedom_f32, ricemath_gum::welch::type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom_f32, (0.5), (<f32 as ricemath_gum::Float>::from_f64(0.5)) }
    fixture!(@slice effective_degrees_of_freedom, effective_degrees_of_freedom_f32, ricemath_gum::welch::effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom_f32, ([1.039_603_601_593_170_2], [3.824_731_940_323_824_5], [50.0]), ([<f32 as ricemath_gum::Float>::from_f64(1.039_603_590_965_271)], [<f32 as ricemath_gum::Float>::from_f64(3.824_731_826_782_226_6)], [<f32 as ricemath_gum::Float>::from_f64(50.0)]));
    fixture!(@slice combined_standard_uncertainty, combined_standard_uncertainty_f32, ricemath_gum::combine::combined_standard_uncertainty, rm_gum_combined_standard_uncertainty, rm_gum_combined_standard_uncertainty_f32, ([-0.002_173_083_131_720_221], [0.008_765_454_478_991_595]), ([<f32 as ricemath_gum::Float>::from_f64(-0.002_173_083_135_858_178)], [<f32 as ricemath_gum::Float>::from_f64(0.008_765_454_404_056_072)]));
    fixture!(@slice combined_standard_uncertainty_correlated, combined_standard_uncertainty_correlated_f32, ricemath_gum::combine::combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated_f32, ([-0.110_637_903_123_053_38], [0.001_950_708_251_940_169_2], [1.0]), ([<f32 as ricemath_gum::Float>::from_f64(-0.110_637_903_213_500_98)], [<f32 as ricemath_gum::Float>::from_f64(0.001_950_708_217_918_872_8)], [<f32 as ricemath_gum::Float>::from_f64(1.0)]));
    fixture!(@slice combined_standard_uncertainty_covariance, combined_standard_uncertainty_covariance_f32, ricemath_gum::combine::combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance_f32, ([-0.018_203_144_528_501_282], [0.163_390_774_042_848_94]), ([<f32 as ricemath_gum::Float>::from_f64(-0.018_203_144_893_050_194)], [<f32 as ricemath_gum::Float>::from_f64(0.163_390_770_554_542_54)]));
    macro_rules! checks {
        ($module:ident, $ty:ty, $cdf:ident, $quantile:ident, $t:ident, $expanded:ident, $combined:ident, $uniform:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn boundary_rules() {
                    let mut out: $ty = -123.0;
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $cdf(0.0, &mut out, core::ptr::null_mut()) }, 0);
                    assert_eq!(out.to_bits(), {
                        let half: $ty = 0.5;
                        half.to_bits()
                    });
                    // SAFETY: out points to a live writable float.
                    assert_eq!(
                        unsafe { $quantile(0.5, &mut out, core::ptr::null_mut()) },
                        0
                    );
                    assert_eq!(
                        out.to_bits(),
                        ricemath_gum::normal_quantile::<$ty>(0.5).unwrap().to_bits()
                    );
                    let marker: $ty = -123.0;
                    out = marker;
                    // SAFETY: out points to a live writable float.
                    assert_eq!(
                        unsafe { $quantile(1.5, &mut out, core::ptr::null_mut()) },
                        257
                    );
                    assert_eq!(out.to_bits(), marker.to_bits());
                    // SAFETY: out points to a live writable float.
                    assert_eq!(
                        unsafe { $t(0.0, 0.0, &mut out, core::ptr::null_mut()) },
                        513
                    );
                    assert_eq!(out.to_bits(), marker.to_bits());
                    // SAFETY: out points to a live writable float.
                    assert_eq!(
                        unsafe { $expanded(-1.0, 0.95, 2.0, &mut out, core::ptr::null_mut()) },
                        257
                    );
                    assert_eq!(out.to_bits(), marker.to_bits());
                    let c: [$ty; 2] = [1.0, 2.0];
                    let u: [$ty; 1] = [0.1];
                    assert_eq!(
                        // SAFETY: arrays are readable for the supplied lengths; out is writable.
                        unsafe {
                            $combined(
                                c.as_ptr(),
                                2,
                                u.as_ptr(),
                                1,
                                &mut out,
                                core::ptr::null_mut(),
                            )
                        },
                        769
                    );
                    assert_eq!(
                        // SAFETY: the empty slice has a non-null pointer; out is writable.
                        unsafe {
                            $combined(
                                c.as_ptr(),
                                0,
                                u.as_ptr(),
                                1,
                                &mut out,
                                core::ptr::null_mut(),
                            )
                        },
                        257
                    );
                    assert_eq!(
                        // SAFETY: null is rejected before dereferencing; other pointers are live.
                        unsafe {
                            $combined(
                                c.as_ptr(),
                                2,
                                core::ptr::null(),
                                0,
                                &mut out,
                                core::ptr::null_mut(),
                            )
                        },
                        772
                    );
                    assert_eq!(
                        // SAFETY: null out is rejected before dereferencing; arrays are live.
                        unsafe {
                            $combined(
                                c.as_ptr(),
                                2,
                                u.as_ptr(),
                                1,
                                core::ptr::null_mut(),
                                core::ptr::null_mut(),
                            )
                        },
                        1284
                    );
                    assert_eq!(out.to_bits(), {
                        let marker: $ty = -123.0;
                        marker.to_bits()
                    });
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $uniform(0, &mut out, core::ptr::null_mut()) }, 0);
                    assert_eq!(
                        out.to_bits(),
                        ricemath_gum::sampling::uniform_open::<$ty>(0).to_bits()
                    );
                }
            }
        };
    }
    checks! { double, f64, rm_gum_normal_cdf, rm_gum_normal_quantile, rm_gum_student_t_cdf, rm_gum_expanded_uncertainty, rm_gum_combined_standard_uncertainty, rm_gum_uniform_open }
    checks! { single, f32, rm_gum_normal_cdf_f32, rm_gum_normal_quantile_f32, rm_gum_student_t_cdf_f32, rm_gum_expanded_uncertainty_f32, rm_gum_combined_standard_uncertainty_f32, rm_gum_uniform_open_f32 }

    #[cfg(feature = "std")]
    #[test]
    fn panic_keeps_output() {
        let mut out = -123.0_f64;
        let mut d = dirty_detail();
        let result = call(&raw mut out, &[], || -> Result<f64, Error> {
            panic!("boundary probe")
        });
        assert_eq!(finish(result, &raw mut d), RM_GUM_PANIC);
        check_detail(&d, 5, "", "the library had an internal error");
        assert_eq!(out.to_bits(), (-123.0_f64).to_bits());
    }

    #[test]
    fn status_and_static_strings() {
        assert_eq!(error_code(&Error::NoValue { reason: "r" }, &["z"]), 2);
        assert_eq!(
            error_code(
                &Error::InvalidInput {
                    name: "zz",
                    reason: "r"
                },
                &["z"]
            ),
            1
        );
        assert_eq!(error_code(&Error::NoConvergence { reason: "r" }, &[]), 3);
        assert_eq!(rm_gum_error_kind(769), 1);
        for (code, name) in [
            (0, c"ok"),
            (1, c"invalid_input"),
            (2, c"no_value"),
            (3, c"no_convergence"),
            (4, c"null_pointer"),
            (5, c"panic"),
            (6, c"unknown_error"),
            (99, c"unknown"),
        ] {
            assert_eq!(
                // SAFETY: each returned string is static and NUL-terminated.
                unsafe { CStr::from_ptr(rm_gum_error_kind_name(code)) },
                name
            );
        }
        assert_eq!(
            // SAFETY: the returned version is static and NUL-terminated.
            unsafe { CStr::from_ptr(rm_gum_version()) }
                .to_str()
                .unwrap(),
            ricemath_gum::VERSION
        );
    }
}
