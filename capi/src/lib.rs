//! Thin C layer over ricemath-gum, with no formulas or mutable state of its own.
//! Status zero means success; otherwise the low byte is the error kind and the
//! upper bytes encode the one-based argument position, if known. Outputs are
//! written once on success and kept unchanged on error. Returned strings are static.
//! Derivative callbacks evaluate seeded dual or jet inputs and return Taylor coefficients.
#![cfg_attr(not(feature = "std"), no_std)]

// Hosted C artifacts need the host panic runtime even when the core is no_std.
#[cfg(all(not(feature = "std"), not(target_os = "none")))]
extern crate std;

use core::ffi::{c_char, c_void};
use ricemath_gum::{Distribution, Error, Float, McResult, McSummary, Model, RandomSource, Scalar};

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
            let distribution_field =
                matches!(*name, "kind" | "mean" | "standard_deviation" | "lower")
                    || matches!(*name, "mode" | "upper" | "scale" | "degrees_of_freedom");
            let position = inputs
                .iter()
                .position(|input| {
                    input == name
                        || (distribution_field && matches!(*input, "distribution" | "inputs"))
                })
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
/// Normal distribution tag.
pub const RM_GUM_DIST_NORMAL: i32 = 0;
/// Rectangular distribution tag.
pub const RM_GUM_DIST_RECTANGULAR: i32 = 1;
/// Triangular distribution tag.
pub const RM_GUM_DIST_TRIANGULAR: i32 = 2;
/// Arcsine distribution tag.
pub const RM_GUM_DIST_ARCSINE: i32 = 3;
/// Student t distribution tag.
pub const RM_GUM_DIST_STUDENT_T: i32 = 4;
/// Maximum number of independent inputs at the C boundary.
pub const RM_GUM_MAX_INPUTS: usize = 64;
macro_rules! record {
    ($doc:literal, $name:ident, $($field:ident: $ty:ty => $field_doc:literal),+ $(,)?) => {
        #[doc = $doc]
        #[repr(C)]
        #[derive(Clone, Copy, Debug, PartialEq)]
        pub struct $name<T> { $(#[doc = $field_doc] pub $field: $ty,)+ }
    };
}
record! { "Tagged distribution; unused parameter fields are ignored.", RmGumDistribution,
    a: T => "Mean for normal and t, lower bound otherwise.",
    b: T => "Standard deviation for normal, scale for t, mode for triangular, upper bound otherwise.",
    c: T => "Upper bound for triangular, degrees of freedom for t, ignored otherwise.",
    kind: i32 => "One of the `RM_GUM_DIST_*` tags.",
}
record! { "Summary of Monte Carlo model values.", RmGumMcSummary,
    mean: T => "Estimate.", standard_uncertainty: T => "Standard uncertainty.",
    symmetric_low: T => "Low symmetric interval endpoint.", symmetric_high: T => "High symmetric interval endpoint.",
    shortest_low: T => "Low shortest interval endpoint.", shortest_high: T => "High shortest interval endpoint.",
}
record! { "Adaptive Monte Carlo result.", RmGumMcResult,
    summary: RmGumMcSummary<T> => "Summary of completed trials.",
    trials: u64 => "Completed trial count.", batches: u64 => "Completed batch count.",
    numerical_tolerance: T => "Achieved numerical tolerance.",
}
/// Convert the tag and used fields; the core validates parameters when sampling.
/// # Errors
/// Returns `InvalidInput` for an unknown kind.
pub fn distribution_of<T: Float>(d: &RmGumDistribution<T>) -> Result<Distribution<T>, Error> {
    match d.kind {
        RM_GUM_DIST_NORMAL => Ok(Distribution::Normal {
            mean: d.a,
            standard_deviation: d.b,
        }),
        RM_GUM_DIST_RECTANGULAR => Ok(Distribution::Rectangular {
            lower: d.a,
            upper: d.b,
        }),
        RM_GUM_DIST_TRIANGULAR => Ok(Distribution::Triangular {
            lower: d.a,
            mode: d.b,
            upper: d.c,
        }),
        RM_GUM_DIST_ARCSINE => Ok(Distribution::Arcsine {
            lower: d.a,
            upper: d.b,
        }),
        RM_GUM_DIST_STUDENT_T => Ok(Distribution::StudentT {
            mean: d.a,
            scale: d.b,
            degrees_of_freedom: d.c,
        }),
        _ => Err(Error::InvalidInput {
            name: "kind",
            reason: "must be 0 (normal), 1 (rectangular), 2 (triangular), 3 (arcsine) or 4 (student t)",
        }),
    }
}
/// Copy the core summary without changing floating point bits.
#[must_use]
pub fn summary_of<T: Float>(s: &McSummary<T>) -> RmGumMcSummary<T> {
    RmGumMcSummary {
        mean: s.mean,
        standard_uncertainty: s.standard_uncertainty,
        symmetric_low: s.symmetric_low,
        symmetric_high: s.symmetric_high,
        shortest_low: s.shortest_low,
        shortest_high: s.shortest_high,
    }
}
/// Copy the core adaptive result; supported targets have at most 64-bit usize.
#[must_use]
pub fn mc_result_of<T: Float>(r: &McResult<T>) -> RmGumMcResult<T> {
    RmGumMcResult {
        summary: summary_of(&r.summary),
        trials: u64::try_from(r.trials).unwrap_or(u64::MAX),
        batches: u64::try_from(r.batches).unwrap_or(u64::MAX),
        numerical_tolerance: r.numerical_tolerance,
    }
}
/// Next random word callback. Must not unwind; context may be null.
pub type RmGumRandomFn = Option<unsafe extern "C" fn(ctx: *mut c_void) -> u64>;
/// Model callback over n readable values. Must not unwind or retain x; context may be null.
pub type RmGumModelFn<T> =
    Option<unsafe extern "C" fn(x: *const T, n: usize, ctx: *mut c_void) -> T>;
struct RandomCallback {
    f: unsafe extern "C" fn(*mut c_void) -> u64,
    ctx: *mut c_void,
}
impl RandomSource for RandomCallback {
    fn next_u64(&mut self) -> u64 {
        // SAFETY: exports require a callable function and its valid context for the call duration.
        unsafe { (self.f)(self.ctx) }
    }
}
/// Gives no derivatives. Used only by the two Monte Carlo functions, on plain numbers.
struct ModelCallback<T> {
    f: unsafe extern "C" fn(*const T, usize, *mut c_void) -> T,
    ctx: *mut c_void,
}
impl<T: Float> Model<T> for ModelCallback<T> {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        let mut plain = [T::ZERO; RM_GUM_MAX_INPUTS];
        for (slot, v) in plain.iter_mut().zip(x) {
            *slot = v.value();
        }
        // SAFETY: exports limit inputs to 64 and require a valid callback/context; storage lives through this call.
        S::constant(unsafe { (self.f)(plain.as_ptr(), x.len(), self.ctx) })
    }
}
fn null_fault(names: &[&str], field: &'static str) -> Fault {
    let position = names
        .iter()
        .position(|n| *n == field)
        .and_then(|n| i32::try_from(n + 1).ok())
        .unwrap_or(0);
    Fault {
        code: RM_GUM_NULL_POINTER + 256 * position,
        field,
        reason: "the pointer is null",
    }
}
macro_rules! pointers {
    ($names:expr, $($name:ident => $null:expr),+) => {
        $(if $null { return Err(null_fault($names, stringify!($name))); })+
    };
}
macro_rules! summary {
    ($f:ident, $f32:ident) => { summary!(@one $f, f64); summary!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Summarize values, sorting them in place; buffers retain core mutations on error.
        /// # Safety
        /// Values must be writable for `values_len` elements in one allocation of at most `isize::MAX` bytes.
        /// All non-null pointers must be aligned and disjoint. Out is writable for one result.
        /// Detail may be null, otherwise it is writable for one detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(values: *mut $ty, values_len: usize, p: $ty, out: *mut RmGumMcSummary<$ty>, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["values", "values_len", "p", "out"];
            let result = (|| {
                pointers!(names, values => values.is_null(), out => out.is_null());
                call(out, names, || {
                    // SAFETY: caller guarantees writable storage and valid length; null was checked.
                    let values = unsafe { core::slice::from_raw_parts_mut(values, values_len) };
                    ricemath_gum::mc_summary(values, p).map(|s| summary_of(&s))
                })
            })();
            finish(result, detail)
        }
    };
}
macro_rules! sample {
    ($f:ident, $f32:ident) => { sample!(@one $f, f64); sample!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Draw one sample; unused distribution fields are ignored.
        /// # Safety
        /// Distribution is readable for one struct; out is writable for one float.
        /// All non-null pointers are aligned and disjoint. Rng must not unwind and its context must be valid.
        /// Context and detail may be null; otherwise detail is writable for one detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(distribution: *const RmGumDistribution<$ty>, rng: RmGumRandomFn, rng_ctx: *mut c_void, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["distribution", "rng", "rng_ctx", "out"];
            let result = (|| {
                pointers!(names, distribution => distribution.is_null(), rng => rng.is_none(), out => out.is_null());
                let f = rng.ok_or_else(|| null_fault(names, "rng"))?;
                call(out, names, || {
                    // SAFETY: caller guarantees a readable aligned struct; null was checked.
                    let d = unsafe { &*distribution };
                    ricemath_gum::sample(&distribution_of(d)?, &mut RandomCallback { f, ctx: rng_ctx })
                })
            })();
            finish(result, detail)
        }
    };
}
macro_rules! monte_carlo {
    ($f:ident, $f32:ident, $core:ident, $result:ident, $convert:ident $(, $digits:ident)?) => {
        monte_carlo! { @one $f, f64, $core, $result, $convert $(, $digits)? }
        monte_carlo! { @one $f32, f32, $core, $result, $convert $(, $digits)? }
    };
    (@one $f:ident, $ty:ty, $core:ident, $result:ident, $convert:ident $(, $digits:ident)?) => {
        /// Propagate independent inputs through a C model; work buffers retain core mutations on error.
        /// # Safety
        /// Inputs are readable for `inputs_len` structs; x and values are writable for their lengths.
        /// Each slice lies in one allocation of at most `isize::MAX` bytes. Out is writable for one result.
        /// All non-null pointers are aligned and buffers disjoint, including detail when supplied.
        /// Callbacks must not unwind, retain input pointers, or access the buffers; contexts may be null.
        /// Contexts must be valid for their callbacks. Detail may be null or writable for one detail struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(model: RmGumModelFn<$ty>, model_ctx: *mut c_void, inputs: *const RmGumDistribution<$ty>, inputs_len: usize, rng: RmGumRandomFn, rng_ctx: *mut c_void, p: $ty, $($digits: u32,)? x: *mut $ty, x_len: usize, values: *mut $ty, values_len: usize, out: *mut $result<$ty>, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["model", "model_ctx", "inputs", "inputs_len", "rng", "rng_ctx", "p", $(stringify!($digits),)? "x", "x_len", "values", "values_len", "out"];
            let result = (|| {
                pointers!(names, model => model.is_none(), inputs => inputs.is_null(), rng => rng.is_none(), x => x.is_null(), values => values.is_null(), out => out.is_null());
                let model = ModelCallback { f: model.ok_or_else(|| null_fault(names, "model"))?, ctx: model_ctx };
                let mut rng = RandomCallback { f: rng.ok_or_else(|| null_fault(names, "rng"))?, ctx: rng_ctx };
                call(out, names, || {
                    if inputs_len > RM_GUM_MAX_INPUTS { return Err(Error::InvalidInput { name: "inputs", reason: "more than 64 inputs in the C library" }); }
                    // SAFETY: caller guarantees readable storage and valid length; null was checked.
                    let inputs = unsafe { core::slice::from_raw_parts(inputs, inputs_len) };
                    let mut converted = [Distribution::Normal { mean: 0.0, standard_deviation: 0.0 }; RM_GUM_MAX_INPUTS];
                    for (slot, d) in converted.iter_mut().zip(inputs) { *slot = distribution_of(d)?; }
                    // SAFETY: caller guarantees exclusive writable storage and valid length; null was checked.
                    let x = unsafe { core::slice::from_raw_parts_mut(x, x_len) };
                    // SAFETY: caller guarantees exclusive writable storage and valid length; null was checked.
                    let values = unsafe { core::slice::from_raw_parts_mut(values, values_len) };
                    ricemath_gum::$core(&model, converted.get(..inputs_len).unwrap_or(&[]), &mut rng, p, $($digits,)? x, values).map(|r| $convert(&r))
                })
            })();
            finish(result, detail)
        }
    };
}
summary!(rm_gum_mc_summary, rm_gum_mc_summary_f32);
sample!(rm_gum_sample, rm_gum_sample_f32);
monte_carlo! { rm_gum_monte_carlo_fixed, rm_gum_monte_carlo_fixed_f32, monte_carlo_fixed, RmGumMcSummary, summary_of }
monte_carlo! { rm_gum_monte_carlo_adaptive, rm_gum_monte_carlo_adaptive_f32, monte_carlo_adaptive, RmGumMcResult, mc_result_of, significant_digits }

/// Taylor model callback: flattened seeded inputs; returns value and writes the nonconstant coefficients.
/// Dual exports use stride 2 and one output coefficient; jet exports use stride 10 and nine.
/// Must not unwind or retain pointers; context may be null.
pub type RmGumTaylorFn<T> =
    Option<unsafe extern "C" fn(x: *const T, n: usize, ctx: *mut c_void, out: *mut T) -> T>;
struct TaylorCallback<T> {
    f: unsafe extern "C" fn(*const T, usize, *mut c_void, *mut T) -> T,
    ctx: *mut c_void,
    seed: core::cell::Cell<usize>,
    directions: Option<(usize, usize)>,
}
impl<T: Float> Model<T> for TaylorCallback<T> {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        let (stride, i, j) = self
            .directions
            .map_or((2, self.seed.get(), self.seed.get()), |(i, j)| (10, i, j));
        self.seed.set(i + 1);
        let mut inputs = [T::ZERO; RM_GUM_MAX_INPUTS * 10];
        for (k, (input, v)) in inputs.chunks_mut(stride).zip(x).enumerate() {
            for (degree, coefficient) in input.iter_mut().enumerate() {
                *coefficient = match degree {
                    0 => v.value(),
                    1 if k == i => T::ONE,
                    2 if k == j => T::ONE,
                    _ => T::ZERO,
                };
            }
        }
        let mut c = [T::NAN; 9];
        // SAFETY: exports bound n and require a valid callback/context; arrays live throughout the callback.
        let value = unsafe { (self.f)(inputs.as_ptr(), x.len(), self.ctx, c.as_mut_ptr()) };
        let a = x.get(i).copied().unwrap_or_else(|| S::constant(T::NAN));
        let s = a - S::constant(a.value());
        if stride == 2 {
            return S::constant(value) + S::constant(c[0]) * s;
        }
        let t = if i == j {
            S::constant(T::ZERO)
        } else {
            let b = x.get(j).copied().unwrap_or_else(|| S::constant(T::NAN));
            b - S::constant(b.value())
        };
        // Reconstruct the returned Taylor polynomial in the core's seeded scalar type.
        S::constant(value)
            + S::constant(c[0]) * s
            + S::constant(c[1]) * t
            + S::constant(c[2]) * s * s
            + S::constant(c[3]) * s * t
            + S::constant(c[4]) * t * t
            + S::constant(c[5]) * s * s * s
            + S::constant(c[6]) * s * s * t
            + S::constant(c[7]) * s * t * t
            + S::constant(c[8]) * t * t * t
    }
}
macro_rules! sensitivities {
    ($f:ident, $f32:ident) => { sensitivities!(@one $f, f64); sensitivities!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Evaluate a dual callback for all input sensitivity coefficients.
        /// # Safety
        /// X and c must cover their lengths, out one value; pointers must be aligned and disjoint.
        /// Callback must write one coefficient; detail may be null or writable for one record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(model: RmGumTaylorFn<$ty>, model_ctx: *mut c_void, x: *const $ty, x_len: usize, c: *mut $ty, c_len: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["model", "model_ctx", "x", "x_len", "c", "c_len", "out"];
            let result = (|| {
                pointers!(names, model => model.is_none(), x => x.is_null(), c => c.is_null(), out => out.is_null());
                let model = TaylorCallback { f: model.ok_or_else(|| null_fault(names, "model"))?, ctx: model_ctx, seed: core::cell::Cell::new(0), directions: None };
                call(out, names, || {
                    if x_len > RM_GUM_MAX_INPUTS { return Err(Error::InvalidInput { name: "x", reason: "more than 64 inputs in the C library" }); }
                    // SAFETY: caller guarantees readable storage; null and input cap were checked.
                    let x = unsafe { core::slice::from_raw_parts(x, x_len) };
                    let mut work = [ricemath_gum::Dual::constant(0.0); RM_GUM_MAX_INPUTS];
                    let mut coefficients = [0.0; RM_GUM_MAX_INPUTS];
                    let y = ricemath_gum::sensitivity_coefficients(&model, x, work.get_mut(..x_len).unwrap_or(&mut []), coefficients.get_mut(..c_len).unwrap_or(&mut []))?;
                    // SAFETY: caller guarantees writable disjoint c storage for c_len entries; lengths match.
                    unsafe { core::ptr::copy_nonoverlapping(coefficients.as_ptr(), c, c_len) };
                    Ok(y)
                })
            })();
            finish(result, detail)
        }
    };
}
macro_rules! derivatives {
    ($f:ident, $f32:ident) => { derivatives!(@one $f, f64); derivatives!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Evaluate a jet callback, writing ten derivative fields in Rust field order.
        /// # Safety
        /// X must cover `x_len` entries; out covers ten values; pointers are aligned and disjoint.
        /// Callback writes nine coefficients; detail may be null or writable for one record.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(model: RmGumTaylorFn<$ty>, model_ctx: *mut c_void, x: *const $ty, x_len: usize, i: usize, j: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["model", "model_ctx", "x", "x_len", "i", "j", "out"];
            let result = (|| {
                pointers!(names, model => model.is_none(), x => x.is_null(), out => out.is_null());
                let model = TaylorCallback { f: model.ok_or_else(|| null_fault(names, "model"))?, ctx: model_ctx, seed: core::cell::Cell::new(0), directions: Some((i,j)) };
                call(out.cast::<[$ty; 10]>(), names, || {
                    if x_len > RM_GUM_MAX_INPUTS { return Err(Error::InvalidInput { name: "x", reason: "more than 64 inputs in the C library" }); }
                    // SAFETY: caller guarantees readable storage; null and input cap were checked.
                    let x = unsafe { core::slice::from_raw_parts(x, x_len) };
                    let mut work = [ricemath_gum::Jet::constant(0.0); RM_GUM_MAX_INPUTS];
                    let d = ricemath_gum::mixed_derivatives(&model, x, i, j, work.get_mut(..x_len).unwrap_or(&mut []))?;
                    Ok([d.value, d.d_i, d.d_j, d.d_ii, d.d_ij, d.d_jj, d.d_iii, d.d_iij, d.d_ijj, d.d_jjj])
                })
            })();
            finish(result, detail)
        }
    };
}
sensitivities!(
    rm_gum_sensitivity_coefficients,
    rm_gum_sensitivity_coefficients_f32
);
derivatives!(rm_gum_mixed_derivatives, rm_gum_mixed_derivatives_f32);

scalar! { "Coverage factor trapezoidal.", rm_gum_coverage_factor_trapezoidal, rm_gum_coverage_factor_trapezoidal_f32, ricemath_gum::coverage::coverage_factor_trapezoidal, p, beta }
scalar! { "Coverage probability trapezoidal.", rm_gum_coverage_probability_trapezoidal, rm_gum_coverage_probability_trapezoidal_f32, ricemath_gum::coverage::coverage_probability_trapezoidal, k, beta }
scalar! { "Coverage factor arcsine.", rm_gum_coverage_factor_arcsine, rm_gum_coverage_factor_arcsine_f32, ricemath_gum::coverage::coverage_factor_arcsine, p }
scalar! { "Type b rectangular.", rm_gum_type_b_rectangular, rm_gum_type_b_rectangular_f32, ricemath_gum::welch::type_b_rectangular, half_width }
scalar! { "Type b triangular.", rm_gum_type_b_triangular, rm_gum_type_b_triangular_f32, ricemath_gum::welch::type_b_triangular, half_width }
scalar! { "Type b arcsine.", rm_gum_type_b_arcsine, rm_gum_type_b_arcsine_f32, ricemath_gum::welch::type_b_arcsine, half_width }
scalar! { "Type b trapezoidal.", rm_gum_type_b_trapezoidal, rm_gum_type_b_trapezoidal_f32, ricemath_gum::welch::type_b_trapezoidal, half_width, beta }
scalar! { "Type b curvilinear trapezoidal.", rm_gum_type_b_curvilinear_trapezoidal, rm_gum_type_b_curvilinear_trapezoidal_f32, ricemath_gum::welch::type_b_curvilinear_trapezoidal, half_width, d }
slices! { "Relative uncertainty power model.", rm_gum_relative_uncertainty_power_model, rm_gum_relative_uncertainty_power_model_f32, ricemath_gum::budget::relative_uncertainty_power_model, p, p_len, x, x_len, u, u_len }
slices! { "Type a covariance of means.", rm_gum_type_a_covariance_of_means, rm_gum_type_a_covariance_of_means_f32, ricemath_gum::summary::type_a_covariance_of_means, x, x_len, y, y_len }
slices! { "Type a correlation.", rm_gum_type_a_correlation, rm_gum_type_a_correlation_f32, ricemath_gum::summary::type_a_correlation, x, x_len, y, y_len }
macro_rules! extra_region_probability {
    ($f:ident, $f32:ident) => { extra_region_probability!(@one $f, f64); extra_region_probability!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Coverage region probability; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(k: $ty, m: u32, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["k", "m", "out"];
            let result = (|| { pointers!(names, out => out.is_null()); call(out, names, || {

                    ricemath_gum::coverage::coverage_region_probability(k, m)
                }) })(); finish(result, detail)
        } };
}
extra_region_probability!(
    rm_gum_coverage_region_probability,
    rm_gum_coverage_region_probability_f32
);
macro_rules! extra_region_factor {
    ($f:ident, $f32:ident) => { extra_region_factor!(@one $f, f64); extra_region_factor!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Coverage region factor; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(p: $ty, m: u32, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["p", "m", "out"];
            let result = (|| { pointers!(names, out => out.is_null()); call(out, names, || {

                    ricemath_gum::coverage::coverage_region_factor(p, m)
                }) })(); finish(result, detail)
        } };
}
extra_region_factor!(
    rm_gum_coverage_region_factor,
    rm_gum_coverage_region_factor_f32
);
macro_rules! extra_contributions {
    ($f:ident, $f32:ident) => { extra_contributions!(@one $f, f64); extra_contributions!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Uncertainty contributions; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(c: *const $ty, c_len: usize, u: *const $ty, u_len: usize, contributions: *mut $ty, contributions_len: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["c", "c_len", "u", "u_len", "contributions", "contributions_len", "out"];
            let result = (|| { pointers!(names, c => c.is_null(), u => u.is_null(), contributions => contributions.is_null(), out => out.is_null()); call(out, &["c", "c_len", "u", "u_len", "out", "contributions_len", "result"], || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (c, u, contributions) = unsafe { (core::slice::from_raw_parts(c, c_len), core::slice::from_raw_parts(u, u_len), core::slice::from_raw_parts_mut(contributions, contributions_len)) };
                    ricemath_gum::budget::uncertainty_contributions(c, u, contributions)
                }) })(); finish(result, detail)
        } };
}
extra_contributions!(
    rm_gum_uncertainty_contributions,
    rm_gum_uncertainty_contributions_f32
);
macro_rules! extra_contribution_shares {
    ($f:ident, $f32:ident) => { extra_contribution_shares!(@one $f, f64); extra_contribution_shares!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Contribution shares; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(c: *const $ty, c_len: usize, u: *const $ty, u_len: usize, contributions: *mut $ty, contributions_len: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["c", "c_len", "u", "u_len", "contributions", "contributions_len", "out"];
            let result = (|| { pointers!(names, c => c.is_null(), u => u.is_null(), contributions => contributions.is_null(), out => out.is_null()); call(out, &["c", "c_len", "u", "u_len", "out", "contributions_len", "result"], || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (c, u, contributions) = unsafe { (core::slice::from_raw_parts(c, c_len), core::slice::from_raw_parts(u, u_len), core::slice::from_raw_parts_mut(contributions, contributions_len)) };
                    ricemath_gum::budget::contribution_shares(c, u, contributions)
                }) })(); finish(result, detail)
        } };
}
extra_contribution_shares!(rm_gum_contribution_shares, rm_gum_contribution_shares_f32);
macro_rules! extra_output_covariance {
    ($f:ident, $f32:ident) => { extra_output_covariance!(@one $f, f64); extra_output_covariance!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Output covariance; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(c: *const $ty, c_len: usize, m: usize, v: *const $ty, v_len: usize, covariance: *mut $ty, covariance_len: usize, out: *mut u32, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["c", "c_len", "m", "v", "v_len", "covariance", "covariance_len", "out"];
            let result = (|| { pointers!(names, c => c.is_null(), v => v.is_null(), covariance => covariance.is_null(), out => out.is_null()); call(out, &["c", "c_len", "m", "v", "v_len", "out", "covariance_len", "result"], || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (c, v, covariance) = unsafe { (core::slice::from_raw_parts(c, c_len), core::slice::from_raw_parts(v, v_len), core::slice::from_raw_parts_mut(covariance, covariance_len)) };
                    ricemath_gum::combine::output_covariance(c, m, v, covariance).map(|()| 0)
                }) })(); finish(result, detail)
        } };
}
extra_output_covariance!(rm_gum_output_covariance, rm_gum_output_covariance_f32);
macro_rules! extra_output_correlation {
    ($f:ident, $f32:ident) => { extra_output_correlation!(@one $f, f64); extra_output_correlation!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Output correlation; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(u_y: *const $ty, u_y_len: usize, m: usize, correlation: *mut $ty, correlation_len: usize, out: *mut u32, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["u_y", "u_y_len", "m", "correlation", "correlation_len", "out"];
            let result = (|| { pointers!(names, u_y => u_y.is_null(), correlation => correlation.is_null(), out => out.is_null()); call(out, &["u_y", "u_y_len", "m", "out", "correlation_len", "result"], || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (u_y, correlation) = unsafe { (core::slice::from_raw_parts(u_y, u_y_len), core::slice::from_raw_parts_mut(correlation, correlation_len)) };
                    ricemath_gum::combine::output_correlation(u_y, m, correlation).map(|()| 0)
                }) })(); finish(result, detail)
        } };
}
extra_output_correlation!(rm_gum_output_correlation, rm_gum_output_correlation_f32);
macro_rules! extra_type_a_evaluation {
    ($f:ident, $f32:ident) => { extra_type_a_evaluation!(@one $f, f64); extra_type_a_evaluation!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Type a evaluation; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(values: *const $ty, values_len: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["values", "values_len", "out"];
            let result = (|| { pointers!(names, values => values.is_null(), out => out.is_null()); call(out.cast::<[$ty; 4]>(), names, || {
                    // SAFETY: caller guarantees aligned, disjoint storage of the stated length; null was checked.
                    let values = unsafe { core::slice::from_raw_parts(values, values_len) };
                    let a = ricemath_gum::summary::type_a_evaluation(values)?; Ok([a.mean, a.standard_deviation, a.standard_uncertainty, a.degrees_of_freedom])
                }) })(); finish(result, detail)
        } };
}
extra_type_a_evaluation!(rm_gum_type_a_evaluation, rm_gum_type_a_evaluation_f32);
macro_rules! extra_gum_validation {
    ($f:ident, $f32:ident) => { extra_gum_validation!(@one $f, f64); extra_gum_validation!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Gum validation; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(y: $ty, u_expanded: $ty, low: $ty, high: $ty, u_mc: $ty, significant_digits: u32, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["y", "u_expanded", "low", "high", "u_mc", "significant_digits", "out"];
            let result = (|| { pointers!(names, out => out.is_null()); call(out.cast::<[$ty; 4]>(), names, || {

                    let a = ricemath_gum::summary::gum_validation(y, u_expanded, low, high, u_mc, significant_digits)?; Ok([a.d_low, a.d_high, a.delta, if a.passed { 1.0 } else { 0.0 }])
                }) })(); finish(result, detail)
        } };
}
extra_gum_validation!(rm_gum_gum_validation, rm_gum_gum_validation_f32);
macro_rules! extra_multivariate {
    ($f:ident, $f32:ident) => { extra_multivariate!(@one $f, f64); extra_multivariate!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Mc multivariate summary; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(values: *const $ty, values_len: usize, m: usize, estimate: *mut $ty, estimate_len: usize, covariance: *mut $ty, covariance_len: usize, out: *mut u32, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["values", "values_len", "m", "estimate", "estimate_len", "covariance", "covariance_len", "out"];
            let result = (|| { pointers!(names, values => values.is_null(), estimate => estimate.is_null(), covariance => covariance.is_null(), out => out.is_null()); call(out, names, || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (values, estimate, covariance) = unsafe { (core::slice::from_raw_parts(values, values_len), core::slice::from_raw_parts_mut(estimate, estimate_len), core::slice::from_raw_parts_mut(covariance, covariance_len)) };
                    ricemath_gum::summary::mc_multivariate_summary(values, m, estimate, covariance).map(|()| 0)
                }) })(); finish(result, detail)
        } };
}
extra_multivariate!(
    rm_gum_mc_multivariate_summary,
    rm_gum_mc_multivariate_summary_f32
);
macro_rules! extra_mc_region {
    ($f:ident, $f32:ident) => { extra_mc_region!(@one $f, f64); extra_mc_region!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Mc coverage region factor; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(values: *const $ty, values_len: usize, m: usize, estimate: *const $ty, estimate_len: usize, covariance: *const $ty, covariance_len: usize, p: $ty, work: *mut $ty, work_len: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["values", "values_len", "m", "estimate", "estimate_len", "covariance", "covariance_len", "p", "work", "work_len", "out"];
            let result = (|| { pointers!(names, values => values.is_null(), estimate => estimate.is_null(), covariance => covariance.is_null(), work => work.is_null(), out => out.is_null()); call(out, names, || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (values, estimate, covariance, work) = unsafe { (core::slice::from_raw_parts(values, values_len), core::slice::from_raw_parts(estimate, estimate_len), core::slice::from_raw_parts(covariance, covariance_len), core::slice::from_raw_parts_mut(work, work_len)) };
                    ricemath_gum::summary::mc_coverage_region_factor(values, m, estimate, covariance, p, work)
                }) })(); finish(result, detail)
        } };
}
extra_mc_region!(
    rm_gum_mc_coverage_region_factor,
    rm_gum_mc_coverage_region_factor_f32
);
struct SecondOrderCallback<T> {
    f: unsafe extern "C" fn(*const T, usize, *mut c_void, *mut T) -> T,
    ctx: *mut c_void,
    next: core::cell::Cell<usize>,
}
impl<T: Float> Model<T> for SecondOrderCallback<T> {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        let n = x.len().max(1);
        let k = self.next.get();
        self.next.set(k + 1);
        TaylorCallback {
            f: self.f,
            ctx: self.ctx,
            seed: core::cell::Cell::new(0),
            directions: Some((k / n, k % n)),
        }
        .eval(x)
    }
}
macro_rules! extra_second_order {
    ($f:ident, $f32:ident) => { extra_second_order!(@one $f, f64); extra_second_order!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Second order standard uncertainty; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(model: RmGumTaylorFn<$ty>, model_ctx: *mut c_void, x: *const $ty, x_len: usize, u: *const $ty, u_len: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["model", "model_ctx", "x", "x_len", "u", "u_len", "out"];
            let result = (|| { pointers!(names, model => model.is_none(), x => x.is_null(), u => u.is_null(), out => out.is_null()); call(out, names, || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (x, u) = unsafe { (core::slice::from_raw_parts(x, x_len), core::slice::from_raw_parts(u, u_len)) };
                    if x_len > RM_GUM_MAX_INPUTS { return Err(Error::InvalidInput { name: "x", reason: "more than 64 inputs in the C library" }); }
                    let model = SecondOrderCallback { f: model.ok_or(Error::NoValue { reason: "missing model" })?, ctx: model_ctx, next: core::cell::Cell::new(0) }; let mut work = [ricemath_gum::Jet::constant(0.0); RM_GUM_MAX_INPUTS]; ricemath_gum::second_order_standard_uncertainty(&model, x, u, work.get_mut(..x_len).unwrap_or(&mut []))
                }) })(); finish(result, detail)
        } };
}
extra_second_order!(
    rm_gum_second_order_standard_uncertainty,
    rm_gum_second_order_standard_uncertainty_f32
);
macro_rules! extra_uncertainty_budget {
    ($f:ident, $f32:ident) => { extra_uncertainty_budget!(@one $f, f64); extra_uncertainty_budget!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Uncertainty budget; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(model: RmGumTaylorFn<$ty>, model_ctx: *mut c_void, x: *const $ty, x_len: usize, u: *const $ty, u_len: usize, nu: *const $ty, nu_len: usize, r: *const $ty, r_len: usize, p: $ty, c: *mut $ty, c_len: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["model", "model_ctx", "x", "x_len", "u", "u_len", "nu", "nu_len", "r", "r_len", "p", "c", "c_len", "out"];
            let result = (|| { pointers!(names, model => model.is_none(), x => x.is_null(), u => u.is_null(), nu => nu.is_null(), r => r.is_null(), c => c.is_null(), out => out.is_null()); call(out.cast::<[$ty; 5]>(), names, || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (x, u, nu, r, c) = unsafe { (core::slice::from_raw_parts(x, x_len), core::slice::from_raw_parts(u, u_len), core::slice::from_raw_parts(nu, nu_len), core::slice::from_raw_parts(r, r_len), core::slice::from_raw_parts_mut(c, c_len)) };
                    if x_len > RM_GUM_MAX_INPUTS { return Err(Error::InvalidInput { name: "x", reason: "more than 64 inputs in the C library" }); }
                    let model = TaylorCallback { f: model.ok_or(Error::NoValue { reason: "missing model" })?, ctx: model_ctx, seed: core::cell::Cell::new(0), directions: None }; let mut work = [ricemath_gum::Dual::constant(0.0); RM_GUM_MAX_INPUTS]; let a = ricemath_gum::uncertainty_budget(&model, x, u, nu, if r.is_empty() { None } else { Some(r) }, p, work.get_mut(..x_len).unwrap_or(&mut []), c)?; Ok([a.y, a.combined_standard_uncertainty, a.effective_degrees_of_freedom, a.coverage_factor, a.expanded_uncertainty])
                }) })(); finish(result, detail)
        } };
}
extra_uncertainty_budget!(rm_gum_uncertainty_budget, rm_gum_uncertainty_budget_f32);
macro_rules! extra_correlated_mc {
    ($f:ident, $f32:ident) => { extra_correlated_mc!(@one $f, f64); extra_correlated_mc!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Monte carlo fixed correlated; delegates to the core.
        /// # Safety
        /// All pointers aligned, disjoint and valid; callbacks cannot unwind; detail/contexts may be null.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(model: RmGumModelFn<$ty>, model_ctx: *mut c_void, mean: *const $ty, mean_len: usize, v: *const $ty, v_len: usize, rng: RmGumRandomFn, rng_ctx: *mut c_void, p: $ty, work: *mut $ty, work_len: usize, values: *mut $ty, values_len: usize, out: *mut RmGumMcSummary<$ty>, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["model", "model_ctx", "mean", "mean_len", "v", "v_len", "rng", "rng_ctx", "p", "work", "work_len", "values", "values_len", "out"];
            let result = (|| { pointers!(names, model => model.is_none(), mean => mean.is_null(), v => v.is_null(), rng => rng.is_none(), work => work.is_null(), values => values.is_null(), out => out.is_null()); call(out, names, || {
                    // SAFETY: caller guarantees aligned, disjoint storage of each stated length; nulls were checked.
                    let (mean, v, work, values) = unsafe { (core::slice::from_raw_parts(mean, mean_len), core::slice::from_raw_parts(v, v_len), core::slice::from_raw_parts_mut(work, work_len), core::slice::from_raw_parts_mut(values, values_len)) };
                    if mean_len > RM_GUM_MAX_INPUTS { return Err(Error::InvalidInput { name: "mean", reason: "more than 64 inputs in the C library" }); }
                    let model = ModelCallback { f: model.ok_or(Error::NoValue { reason: "missing model" })?, ctx: model_ctx };
                    let mut rng = RandomCallback { f: rng.ok_or(Error::NoValue { reason: "missing rng" })?, ctx: rng_ctx };
                    ricemath_gum::monte_carlo::monte_carlo_fixed_correlated(&model, mean, v, &mut rng, p, work, values).map(|a| summary_of(&a))
                }) })(); finish(result, detail)
        } };
}
extra_correlated_mc!(
    rm_gum_monte_carlo_fixed_correlated,
    rm_gum_monte_carlo_fixed_correlated_f32
);

// Conformity and comparison exports. An absent tolerance limit is NaN in C and becomes -inf or +inf here.
fn lo<T: Float>(x: T) -> T {
    if x.is_nan() { -T::INFINITY } else { x }
}
fn hi<T: Float>(x: T) -> T {
    if x.is_nan() { T::INFINITY } else { x }
}
fn conf_probability<T: Float>(y: T, u: T, nu: T, lower: T, upper: T) -> Result<T, Error> {
    ricemath_gum::conformity::conformity_probability(y, u, nu, lo(lower), hi(upper))
}
fn nonconf_probability<T: Float>(y: T, u: T, nu: T, lower: T, upper: T) -> Result<T, Error> {
    ricemath_gum::conformity::nonconformance_probability(y, u, nu, lo(lower), hi(upper))
}
fn consumer<T: Float>(
    y0: T,
    u0: T,
    lower: T,
    upper: T,
    a_lower: T,
    a_upper: T,
    u_m: T,
) -> Result<T, Error> {
    ricemath_gum::conformity::consumer_risk(
        y0,
        u0,
        lo(lower),
        hi(upper),
        lo(a_lower),
        hi(a_upper),
        u_m,
    )
}
fn producer<T: Float>(
    y0: T,
    u0: T,
    lower: T,
    upper: T,
    a_lower: T,
    a_upper: T,
    u_m: T,
) -> Result<T, Error> {
    ricemath_gum::conformity::producer_risk(
        y0,
        u0,
        lo(lower),
        hi(upper),
        lo(a_lower),
        hi(a_upper),
        u_m,
    )
}
macro_rules! scalar_pair {
    ($doc:literal, $f:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar_pair!(@one $doc, $f, f64, $core, $($arg),+);
        scalar_pair!(@one $doc, $f32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $f:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// A non-null out must be aligned and writable for two results.
        /// `detail` is null, or aligned and valid for a write of one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $ty,)+ out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &[$(stringify!($arg),)+ "out"];
            let result = if out.is_null() {
                Err(Fault { code: RM_GUM_NULL_POINTER + 256 * i32::try_from(names.len()).unwrap_or(0),
                    field: "out", reason: "the pointer is null" })
            } else { call(out.cast::<[$ty; 2]>(), names, || $core($($arg),+).map(|(a, b)| [a, b])) };
            finish(result, detail)
        }
    };
}
macro_rules! scalar_triple {
    ($doc:literal, $f:ident, $f32:ident, $core:path, $($arg:ident),+) => {
        scalar_triple!(@one $doc, $f, f64, $core, $($arg),+);
        scalar_triple!(@one $doc, $f32, f32, $core, $($arg),+);
    };
    (@one $doc:literal, $f:ident, $ty:ty, $core:path, $($arg:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// A non-null out must be aligned and writable for three results.
        /// `detail` is null, or aligned and valid for a write of one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: $ty,)+ out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &[$(stringify!($arg),)+ "out"];
            let result = if out.is_null() {
                Err(Fault { code: RM_GUM_NULL_POINTER + 256 * i32::try_from(names.len()).unwrap_or(0),
                    field: "out", reason: "the pointer is null" })
            } else { call(out.cast::<[$ty; 3]>(), names, || $core($($arg),+).map(|(a, b, c)| [a, b, c])) };
            finish(result, detail)
        }
    };
}
fn chi_square<T: Float>(v: &[T], u: &[T]) -> Result<[T; 3], Error> {
    let (q, dof, p) = ricemath_gum::comparison::consistency_chi_square(v, u)?;
    let d = u32::try_from(dof).map_or(T::NAN, |d| {
        let mut x = T::ZERO;
        for _ in 0..d {
            x = x + T::ONE;
        }
        x
    });
    Ok([q, d, p])
}
fn weighted_mean_equivalence<T: Float>(v: &[T], u: &[T], i: usize) -> Result<[T; 3], Error> {
    ricemath_gum::comparison::degree_of_equivalence_to_weighted_mean(v, u, i)
        .map(|(a, b, c)| [a, b, c])
}
macro_rules! slices_triple {
    ($doc:literal, $f:ident, $f32:ident, $core:path, $($arg:ident, $len:ident),+) => {
        slices_triple!(@one $doc, $f, f64, $core, $($arg, $len),+);
        slices_triple!(@one $doc, $f32, f32, $core, $($arg, $len),+);
    };
    (@one $doc:literal, $f:ident, $ty:ty, $core:path, $($arg:ident, $len:ident),+) => {
        #[doc = $doc]
        /// # Safety
        /// Non-null inputs must be aligned and readable for their lengths. Out must be aligned,
        /// writable for three results, and disjoint from all inputs.
        /// `detail` is null, or aligned and valid for a write of one struct.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f($($arg: *const $ty, $len: usize,)+ out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &[$(stringify!($arg), stringify!($len),)+ "out"];
            let result = (|| {
                for ((k, name), null) in names.iter().enumerate().zip([$($arg.is_null(), false,)+ out.is_null()]) {
                    if null { return Err(Fault {
                        code: RM_GUM_NULL_POINTER + 256 * (i32::try_from(k).unwrap_or(0) + 1),
                        field: name, reason: "the pointer is null" }); }
                }
                $(// SAFETY: the caller guarantees a readable allocation; null was checked.
                let $arg = unsafe { core::slice::from_raw_parts($arg, $len) };)+
                call(out.cast::<[$ty; 3]>(), names, || $core($($arg),+))
            })();
            finish(result, detail)
        }
    };
}
macro_rules! extra_degree_to_mean {
    ($f:ident, $f32:ident) => { extra_degree_to_mean!(@one $f, f64); extra_degree_to_mean!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Degree of equivalence to the weighted mean; out holds d, `u_d` and 2 `u_d`.
        /// # Safety
        /// Inputs aligned and readable; out aligned and writable for three results.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(values: *const $ty, values_len: usize, uncertainties: *const $ty, uncertainties_len: usize, i: usize, out: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            let names = &["values", "values_len", "uncertainties", "uncertainties_len", "i", "out"];
            let result = (|| { pointers!(names, values => values.is_null(), uncertainties => uncertainties.is_null(), out => out.is_null()); call(out.cast::<[$ty; 3]>(), names, || {
                    // SAFETY: caller guarantees aligned, readable storage of each stated length; nulls were checked.
                    let (v, u) = unsafe { (core::slice::from_raw_parts(values, values_len), core::slice::from_raw_parts(uncertainties, uncertainties_len)) };
                    weighted_mean_equivalence(v, u, i)
                }) })(); finish(result, detail)
        } };
}
macro_rules! extra_score_class {
    ($f:ident, $f32:ident) => { extra_score_class!(@one $f, f64); extra_score_class!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Withdrawn: no clear free source, see docs/WITHDRAWN.md; every call returns the error `no value`. Score class; kind 0 En, 1 zeta, 2 z, 3 z prime; out 0 satisfactory, 1 questionable, 2 unsatisfactory.
        /// # Safety
        /// A non-null out must be aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(score: $ty, kind: i32, out: *mut i32, detail: *mut RmGumErrorDetail) -> i32 {
            use ricemath_gum::comparison::{ScoreClass, ScoreKind};
            let names = &["score", "kind", "out"];
            let result = (|| { pointers!(names, out => out.is_null()); call(out, names, || {
                    let kind = match kind {
                        0 => ScoreKind::En,
                        1 => ScoreKind::Zeta,
                        2 => ScoreKind::Z,
                        3 => ScoreKind::ZPrime,
                        // Withdrawn: every kind, also a wrong one, gives the withdrawn error.
                        _ => ScoreKind::En,
                    };
                    ricemath_gum::comparison::score_class(score, kind).map(|c| match c {
                        ScoreClass::Satisfactory => 0,
                        ScoreClass::Questionable => 1,
                        _ => 2,
                    })
                }) })(); finish(result, detail)
        } };
}
macro_rules! extra_decision {
    ($f:ident, $f32:ident) => { extra_decision!(@one $f, f64); extra_decision!(@one $f32, f32); };
    (@one $f:ident, $ty:ty) => {
        /// Conformity decision; rule 0 simple acceptance, 1 guard band (parameter w), 2 minimum probability (parameter p). Decision 0 accept, 1 reject.
        /// # Safety
        /// Non-null outputs must be aligned and writable.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $f(y: $ty, u: $ty, lower: $ty, upper: $ty, rule: i32, parameter: $ty, out_decision: *mut i32, out_probability: *mut $ty, detail: *mut RmGumErrorDetail) -> i32 {
            use ricemath_gum::conformity::{Decision, DecisionRule};
            let names = &["y", "u", "lower", "upper", "rule", "parameter", "out_decision", "out_probability"];
            let result = (|| { pointers!(names, out_decision => out_decision.is_null(), out_probability => out_probability.is_null());
                let r = match rule {
                    0 => DecisionRule::SimpleAcceptance,
                    1 => DecisionRule::GuardBand(parameter),
                    2 => DecisionRule::MinProbability(parameter),
                    _ => return Err(fault_of(&Error::InvalidInput { name: "rule", reason: "rule must be 0, 1 or 2" }, names)),
                };
                let mut d = 0_i32;
                let mut p = <$ty>::NAN;
                call(core::ptr::addr_of_mut!(d), names, || {
                    let x = ricemath_gum::conformity::decision(y, u, lo(lower), hi(upper), r)?;
                    p = x.probability;
                    Ok(if x.decision == Decision::Accept { 0 } else { 1 })
                })?;
                // SAFETY: both outputs were checked for null and the caller guarantees aligned writable storage.
                unsafe { out_decision.write(d); out_probability.write(p); }
                Ok(())
            })(); finish(result, detail)
        } };
}

scalar! { "Probability that the true value is inside the tolerance; NaN limit means absent.", rm_gum_conformity_probability, rm_gum_conformity_probability_f32, conf_probability, y, u, nu, lower, upper }
scalar! { "Probability that the true value is outside the tolerance; NaN limit means absent.", rm_gum_nonconformance_probability, rm_gum_nonconformance_probability_f32, nonconf_probability, y, u, nu, lower, upper }
scalar_pair! { "Acceptance limits for a minimum conformity probability; out holds lower and upper.", rm_gum_acceptance_limits, rm_gum_acceptance_limits_f32, ricemath_gum::conformity::acceptance_limits, lower, upper, u, min_probability }
scalar! { "Simple guard band width.", rm_gum_guard_band_simple, rm_gum_guard_band_simple_f32, ricemath_gum::conformity::guard_band_simple, expanded_uncertainty, multiplier }
scalar_pair! { "Acceptance limits from a guard band; out holds lower and upper.", rm_gum_acceptance_limits_guarded, rm_gum_acceptance_limits_guarded_f32, ricemath_gum::conformity::acceptance_limits_guarded, lower, upper, w }
extra_decision!(rm_gum_conformity_decision, rm_gum_conformity_decision_f32);
scalar! { "Measurement capability index.", rm_gum_measurement_capability_index, rm_gum_measurement_capability_index_f32, ricemath_gum::conformity::measurement_capability_index, lower, upper, u }
scalar! { "Test uncertainty ratio.", rm_gum_test_uncertainty_ratio, rm_gum_test_uncertainty_ratio_f32, ricemath_gum::conformity::test_uncertainty_ratio, lower, upper, expanded_uncertainty }
scalar! { "Consumer risk; NaN limit means absent.", rm_gum_consumer_risk, rm_gum_consumer_risk_f32, consumer, y0, u0, lower, upper, a_lower, a_upper, u_m }
scalar! { "Producer risk; NaN limit means absent.", rm_gum_producer_risk, rm_gum_producer_risk_f32, producer, y0, u0, lower, upper, a_lower, a_upper, u_m }
scalar! { "En number from expanded uncertainties.", rm_gum_en_number, rm_gum_en_number_f32, ricemath_gum::comparison::en_number, x, expanded_u_x, x_ref, expanded_u_ref }
scalar! { "Zeta score.", rm_gum_zeta_score, rm_gum_zeta_score_f32, ricemath_gum::comparison::zeta_score, x, u_x, x_ref, u_ref }
scalar! { "Z score.", rm_gum_z_score, rm_gum_z_score_f32, ricemath_gum::comparison::z_score, x, assigned, sigma_pt }
scalar! { "Z prime score.", rm_gum_z_prime_score, rm_gum_z_prime_score_f32, ricemath_gum::comparison::z_prime_score, x, assigned, sigma_pt, u_assigned }
extra_score_class!(rm_gum_score_class, rm_gum_score_class_f32);
scalar_triple! { "Degree of equivalence; out holds d, `u_d` and 2 `u_d`.", rm_gum_degree_of_equivalence, rm_gum_degree_of_equivalence_f32, ricemath_gum::comparison::degree_of_equivalence, x, u_x, x_ref, u_ref, covariance }
scalar_triple! { "Pairwise degree of equivalence; out holds d, `u_d` and 2 `u_d`.", rm_gum_pairwise_degree_of_equivalence, rm_gum_pairwise_degree_of_equivalence_f32, ricemath_gum::comparison::pairwise_degree_of_equivalence, x_i, u_i, x_j, u_j }
extra_degree_to_mean!(
    rm_gum_degree_of_equivalence_to_weighted_mean,
    rm_gum_degree_of_equivalence_to_weighted_mean_f32
);
slices_triple! { "Consistency chi square; out holds chi square, degrees of freedom and p.", rm_gum_consistency_chi_square, rm_gum_consistency_chi_square_f32, chi_square, values, values_len, uncertainties, uncertainties_len }
slices_triple! { "DerSimonian-Laird consensus; out holds mean, its uncertainty and tau squared.", rm_gum_consensus_dersimonian_laird, rm_gum_consensus_dersimonian_laird_f32, dl_consensus, values, values_len, uncertainties, uncertainties_len }
slices_triple! { "Mandel-Paule consensus; out holds mean, its uncertainty and tau squared.", rm_gum_consensus_mandel_paule, rm_gum_consensus_mandel_paule_f32, mp_consensus, values, values_len, uncertainties, uncertainties_len }
fn dl_consensus<T: Float>(v: &[T], u: &[T]) -> Result<[T; 3], Error> {
    ricemath_gum::comparison::consensus_dersimonian_laird(v, u).map(|(a, b, c)| [a, b, c])
}
fn mp_consensus<T: Float>(v: &[T], u: &[T]) -> Result<[T; 3], Error> {
    ricemath_gum::comparison::consensus_mandel_paule(v, u).map(|(a, b, c)| [a, b, c])
}

#[rustfmt::skip]
mod number_forms;
pub use number_forms::*;

#[cfg(test)]
mod tests {
    #[test]
    fn text_truncation_preserves_utf8_and_final_nul() {
        for (text, expected) in [
            ("abcd", "abc"),
            ("abé", "ab"),
            ("éab", "éa"),
            ("é", "é"),
            ("a😀", "a"),
            ("😀", ""),
            ("", ""),
        ] {
            let mut dst = [0; 4];
            copy_text(text, &mut dst);
            let mut bytes = expected.bytes().map(|b| c_char::from_ne_bytes([b]));
            for slot in dst {
                assert_eq!(slot, bytes.next().unwrap_or(0));
            }
            assert!(bytes.next().is_none());
        }
        copy_text("é", &mut []);
        let mut one = [0];
        copy_text("é", &mut one);
        assert_eq!(one, [0]);
        let mut exact = [0; 5];
        copy_text("😀", &mut exact);
        assert_eq!(
            exact,
            [
                c_char::from_ne_bytes([0xf0]),
                c_char::from_ne_bytes([0x9f]),
                c_char::from_ne_bytes([0x98]),
                c_char::from_ne_bytes([0x80]),
                0,
            ]
        );
    }

    use super::*;
    use core::ffi::CStr;

    macro_rules! summary_bits {
        ($a:expr, $b:expr) => {
            for (a, b) in [
                ($a.mean, $b.mean),
                ($a.standard_uncertainty, $b.standard_uncertainty),
                ($a.symmetric_low, $b.symmetric_low),
                ($a.symmetric_high, $b.symmetric_high),
                ($a.shortest_low, $b.shortest_low),
                ($a.shortest_high, $b.shortest_high),
            ] {
                assert_eq!(a.to_bits(), b.to_bits());
            }
        };
    }
    macro_rules! mc_tests {
        ($module:ident, $ty:ty, $sample:ident, $summary:ident, $fixed:ident, $adaptive:ident, $sizes:expr) => {
            mod $module {
                use super::*;
                struct SplitMix(u64);
                impl RandomSource for SplitMix {
                    fn next_u64(&mut self) -> u64 {
                        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
                        let mut z = self.0;
                        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                        z ^ (z >> 31)
                    }
                }
                unsafe extern "C" fn split_mix(ctx: *mut c_void) -> u64 {
                    // SAFETY: tests pass a live exclusively borrowed u64 as context.
                    let state = unsafe { &mut *ctx.cast::<u64>() };
                    let mut rng = SplitMix(*state); let bits = rng.next_u64();
                    *state = rng.0;
                    bits
                }
                struct TestModel(bool);
                impl<T: Float> Model<T> for TestModel {
                    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
                        match x { [a] => *a, [a, b] if self.0 => *a + *b, _ => S::constant(T::NAN) }
                    }
                }
                unsafe extern "C" fn first(x: *const $ty, n: usize, _: *mut c_void) -> $ty {
                    assert_eq!(n, 1);
                    // SAFETY: the adapter passes one readable input.
                    unsafe { x.read() }
                }
                unsafe extern "C" fn sum2(x: *const $ty, n: usize, _: *mut c_void) -> $ty {
                    assert_eq!(n, 2);
                    // SAFETY: the adapter passes two readable inputs.
                    let x = unsafe { core::slice::from_raw_parts(x, n) };
                    TestModel(true).eval(x)
                }
                unsafe extern "C" fn nan(_: *const $ty, _: usize, _: *mut c_void) -> $ty { <$ty>::NAN }
                fn empty() -> RmGumMcSummary<$ty> {
                    RmGumMcSummary { mean: -123.0, standard_uncertainty: -123.0, symmetric_low: -123.0,
                        symmetric_high: -123.0, shortest_low: -123.0, shortest_high: -123.0 }
                }
                #[test]
                fn sampling_and_summary() {
                    for (kind, a, b, c) in [(0, 0.0, 1.0, <$ty>::NAN), (1, -1.0, 1.0, <$ty>::NAN),
                        (2, 0.0, 1.0, 3.0), (3, 0.0, 2.0, <$ty>::NAN), (4, 1.0, 2.0, 5.0)] {
                        let d = RmGumDistribution { a, b, c, kind };
                        let (mut seed, mut rng) = (1_u64, SplitMix(1));
                        for _ in 0..3 {
                            let mut out: $ty = 0.0;
                            // SAFETY: live disjoint arguments; callback context is a u64.
                            assert_eq!(unsafe { $sample(&d, Some(split_mix), (&raw mut seed).cast(), &mut out, core::ptr::null_mut()) }, 0);
                            assert_eq!(out.to_bits(), ricemath_gum::sample(&distribution_of(&d).unwrap(), &mut rng).unwrap().to_bits());
                        }
                    }
                    let mut values: [$ty; 5] = [3.0, 1.0, 2.0, 5.0, 4.0];
                    let mut reference = values; let expected = summary_of(&ricemath_gum::mc_summary(&mut reference, 0.5).unwrap());
                    let mut out = empty();
                    // SAFETY: values and output are writable disjoint storage.
                    assert_eq!(unsafe { $summary(values.as_mut_ptr(), 5, 0.5, &mut out, core::ptr::null_mut()) }, 0);
                    summary_bits!(out, expected);
                    assert_eq!(values.map(<$ty>::to_bits), reference.map(<$ty>::to_bits));
                }
                #[test]
                fn monte_carlo_matches_core() {
                    let d = [RmGumDistribution { a: 10.0, b: 2.0, c: 0.0, kind: 0 }];
                    let (mut seed, mut x, mut values, mut out) = (11_u64, [0.0], [0.0; 2000], empty());
                    // SAFETY: buffers are valid and disjoint; callbacks cannot unwind for these inputs.
                    assert_eq!(unsafe { $fixed(Some(first), core::ptr::null_mut(), d.as_ptr(), 1, Some(split_mix), (&raw mut seed).cast(), 0.95, x.as_mut_ptr(), 1, values.as_mut_ptr(), values.len(), &mut out, core::ptr::null_mut()) }, 0);
                    let expected = ricemath_gum::monte_carlo_fixed(&TestModel(false), &[distribution_of(&d[0]).unwrap()], &mut SplitMix(11), 0.95, &mut x, &mut values).unwrap();
                    summary_bits!(out, summary_of(&expected));
                    let d = [RmGumDistribution { a: 0.0, b: 1.0, c: 0.0, kind: 1 }; 2];
                    let (mut x, mut values) = ([0.0; 2], std::vec![0.0; 400_000]);
                    let mut out = RmGumMcResult { summary: empty(), trials: 0, batches: 0, numerical_tolerance: 0.0 };
                    seed = 21;
                    // SAFETY: buffers are valid and disjoint; callback contexts and inputs match their types.
                    assert_eq!(unsafe { $adaptive(Some(sum2), core::ptr::null_mut(), d.as_ptr(), 2, Some(split_mix), (&raw mut seed).cast(), 0.95, 1, x.as_mut_ptr(), 2, values.as_mut_ptr(), values.len(), &mut out, core::ptr::null_mut()) }, 0);
                    let expected = mc_result_of(&ricemath_gum::monte_carlo_adaptive(&TestModel(true), &[distribution_of(&d[0]).unwrap(); 2], &mut SplitMix(21), 0.95, 1, &mut x, &mut values).unwrap());
                    summary_bits!(out.summary, expected.summary);
                    assert_eq!((out.trials, out.batches, out.numerical_tolerance.to_bits()), (expected.trials, expected.batches, expected.numerical_tolerance.to_bits()));
                }
                #[test]
                fn errors_and_details() {
                    let (mut seed, mut detail) = (1_u64, dirty_detail());
                    let callback: RmGumRandomFn = Some(split_mix);
                    let marker: $ty = -123.0;
                    for (kind, b, callback, code, field, reason) in [
                        (7, 1.0, callback, 257, "kind", "must be 0 (normal), 1 (rectangular), 2 (triangular), 3 (arcsine) or 4 (student t)"),
                        (0, -1.0, Some(split_mix), 257, "standard_deviation", "each value must be finite and at least 0"),
                        (0, 1.0, None, 516, "rng", "the pointer is null")] {
                        let d = RmGumDistribution { a: 0.0, b, c: 0.0, kind };
                        let mut out: $ty = -123.0;
                        for ptr in [&raw mut detail, core::ptr::null_mut()] {
                            // SAFETY: live disjoint buffers and valid context; null callback is checked.
                            assert_eq!(unsafe { $sample(&d, callback, (&raw mut seed).cast(), &mut out, ptr) }, code);
                            assert_eq!(out.to_bits(), marker.to_bits());
                        }
                        check_detail(&detail, code, field, reason);
                    }
                    let mut d = [RmGumDistribution { a: 0.0, b: 1.0, c: 0.0, kind: 0 }; 65]; d[1].kind = 7;
                    let (mut x, mut values) = ([0.0], [0.0; 10]);
                    for (n, digits, code, field, reason) in [(65, 1, 769, "inputs", "more than 64 inputs in the C library"), (2, 1, 769, "kind", "must be 0 (normal), 1 (rectangular), 2 (triangular), 3 (arcsine) or 4 (student t)"), (1, 0, 2049, "significant_digits", "must be from 1 to 15"), (1, 1, 3, "", "buffer cannot hold another complete batch")] {
                        let mut out = RmGumMcResult { summary: empty(), trials: 123, batches: 456, numerical_tolerance: -123.0 };
                        for ptr in [&raw mut detail, core::ptr::null_mut()] {
                            // SAFETY: all buffers are disjoint and valid for their lengths.
                            assert_eq!(unsafe { $adaptive(Some(first), core::ptr::null_mut(), d.as_ptr(), n, Some(split_mix), (&raw mut seed).cast(), 0.95, digits, x.as_mut_ptr(), 1, values.as_mut_ptr(), 10, &mut out, ptr) }, code);
                            summary_bits!(out.summary, empty());
                            assert_eq!((out.trials, out.batches, out.numerical_tolerance.to_bits()), (123, 456, marker.to_bits()));
                        }
                        check_detail(&detail, code, field, reason);
                    }
                    let bad_model: RmGumModelFn<$ty> = Some(nan);
                    for (model, null_out, code) in [(None, false, 260), (bad_model, false, 2), (Some(first), true, 3076)] {
                        let mut out = empty();
                        let ptr = if null_out { core::ptr::null_mut() } else { &raw mut out };
                        // SAFETY: buffers are valid; null callbacks and output are checked.
                        assert_eq!(unsafe { $fixed(model, core::ptr::null_mut(), d.as_ptr(), 1, Some(split_mix), (&raw mut seed).cast(), 0.95, x.as_mut_ptr(), 1, values.as_mut_ptr(), 10, ptr, core::ptr::null_mut()) }, code);
                        summary_bits!(out, empty());
                    }
                    // SAFETY: null output is checked; all other arguments are live disjoint storage.
                    assert_eq!(unsafe { $sample(d.as_ptr(), Some(split_mix), (&raw mut seed).cast(), core::ptr::null_mut(), core::ptr::null_mut()) }, 1028);
                    // SAFETY: null output is checked; values is valid writable storage.
                    assert_eq!(unsafe { $summary(values.as_mut_ptr(), 10, 0.5, core::ptr::null_mut(), core::ptr::null_mut()) }, 1028);
                    // SAFETY: null output is checked; callbacks and buffers are valid.
                    assert_eq!(unsafe { $adaptive(Some(first), core::ptr::null_mut(), d.as_ptr(), 1, Some(split_mix), (&raw mut seed).cast(), 0.95, 1, x.as_mut_ptr(), 1, values.as_mut_ptr(), 10, core::ptr::null_mut(), core::ptr::null_mut()) }, 3332);
                }
                #[test]
                fn layouts() {
                    use core::mem::{size_of, offset_of};
                    assert_eq!([size_of::<RmGumDistribution<$ty>>(), offset_of!(RmGumDistribution<$ty>, kind), size_of::<RmGumMcSummary<$ty>>(), size_of::<RmGumMcResult<$ty>>(), offset_of!(RmGumMcResult<$ty>, trials), offset_of!(RmGumMcResult<$ty>, batches), offset_of!(RmGumMcResult<$ty>, numerical_tolerance)], $sizes);
                }
            }
        };
    }
    mc_tests! { mc_double, f64, rm_gum_sample, rm_gum_mc_summary, rm_gum_monte_carlo_fixed, rm_gum_monte_carlo_adaptive, [32, 24, 48, 72, 48, 56, 64] }
    mc_tests! { mc_single, f32, rm_gum_sample_f32, rm_gum_mc_summary_f32, rm_gum_monte_carlo_fixed_f32, rm_gum_monte_carlo_adaptive_f32, [16, 12, 24, 48, 24, 32, 40] }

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
    macro_rules! failed_call {
        ($case:expr, $q:ident, $t:ident, $c:ident, $u:ident, $out:expr, $d:expr, $coef:expr, $unc:expr) => {
            match $case {
                // SAFETY: non-null pointers are live, aligned and disjoint; nulls are checked.
                0 => unsafe { $q(1.5, $out, $d) },
                // SAFETY: non-null pointers are live, aligned and disjoint; nulls are checked.
                1 => unsafe { $t(0.0, 0.0, $out, $d) },
                // SAFETY: arrays are readable for their lengths and outputs are disjoint.
                2 => unsafe { $c($coef.as_ptr(), 2, $unc.as_ptr(), 1, $out, $d) },
                // SAFETY: null is checked; other pointers refer to live disjoint storage.
                3 => unsafe { $c($coef.as_ptr(), 2, core::ptr::null(), 1, $out, $d) },
                // SAFETY: null output is checked; detail is null or writable.
                _ => unsafe { $u(0, core::ptr::null_mut(), $d) },
            }
        };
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
                        let status = failed_call!(
                            case,
                            $quantile,
                            $t,
                            $combined,
                            $uniform,
                            &raw mut out,
                            detail,
                            c,
                            u
                        );
                        assert_eq!(status, code);
                        assert_eq!(out.to_bits(), marker.to_bits());
                    }
                    check_detail(&d, code, field, reason);
                    // SAFETY: out and detail are writable and disjoint.
                    assert_eq!(unsafe { $uniform(0, &raw mut out, &raw mut d) }, 0);
                    check_detail(&d, 0, "", "");
                }
            }
        };
    }
    detail_calls! { details_double, f64, rm_gum_normal_quantile, rm_gum_student_t_cdf, rm_gum_combined_standard_uncertainty, rm_gum_uniform_open }
    detail_calls! { details_single, f32, rm_gum_normal_quantile_f32, rm_gum_student_t_cdf_f32, rm_gum_combined_standard_uncertainty_f32, rm_gum_uniform_open_f32 }
    #[test]
    fn core_faults_and_text() {
        let invalid = |name| Error::InvalidInput { name, reason: "r" };
        check_detail(
            &fault_of(&invalid("nu"), &["t", "nu", "out"]).detail(),
            513,
            "nu",
            "r",
        );
        check_detail(&fault_of(&invalid("zz"), &["z"]).detail(), 1, "zz", "r");
        let reason = "the result is not a finite value of the type";
        check_detail(
            &fault_of(&Error::NoValue { reason }, &[]).detail(),
            2,
            "",
            reason,
        );
        let reason = "quantile iteration";
        check_detail(
            &fault_of(&Error::NoConvergence { reason }, &[]).detail(),
            3,
            "",
            reason,
        );
        let ascii = "1234567890123456789012345678901";
        for text in [
            ascii,
            "12345678901234567890123456789012",
            "1234567890123456789012345678901234567890",
        ] {
            let d = Fault {
                code: 1,
                field: text,
                reason: text,
            }
            .detail();
            check_detail(&d, 1, ascii, text);
        }
        let text = "123456789012345678901234567890é";
        let d = Fault {
            code: 1,
            field: text,
            reason: text,
        }
        .detail();
        check_detail(&d, 1, "123456789012345678901234567890", text);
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
                    assert_eq!(
                        failed_call!(
                            case,
                            rm_gum_normal_quantile,
                            rm_gum_student_t_cdf,
                            rm_gum_combined_standard_uncertainty,
                            rm_gum_uniform_open,
                            &raw mut out,
                            &raw mut d,
                            c,
                            u
                        ),
                        code
                    );
                    check_detail(
                        &d,
                        code,
                        field,
                        match case {
                            0 => "must be finite and strictly between 0 and 1",
                            1 => "must be finite and positive",
                            2 => "has the wrong length",
                            _ => "the pointer is null",
                        },
                    );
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
    fixture! { normal_cdf, normal_cdf_f32, ricemath_gum::normal::normal_cdf, rm_gum_normal_cdf, rm_gum_normal_cdf_f32, (-37.5), (<f32 as Float>::from_f64(-10.0)) }
    fixture! { normal_quantile, normal_quantile_f32, ricemath_gum::normal::normal_quantile, rm_gum_normal_quantile, rm_gum_normal_quantile_f32, (1e-300), (<f32 as Float>::from_f64(1.000_000_003_171_076_9e-30)) }
    fixture! { student_t_cdf, student_t_cdf_f32, ricemath_gum::student_t::student_t_cdf, rm_gum_student_t_cdf, rm_gum_student_t_cdf_f32, (-100_000_000.0, 0.5), (<f32 as Float>::from_f64(-100_000_000.0), <f32 as Float>::from_f64(0.5)) }
    fixture! { student_t_quantile, student_t_quantile_f32, ricemath_gum::student_t::student_t_quantile, rm_gum_student_t_quantile, rm_gum_student_t_quantile_f32, (1e-10, 0.5), (<f32 as Float>::from_f64(1.000_000_013_351_432e-10), <f32 as Float>::from_f64(0.5)) }
    fixture! { coverage_factor, coverage_factor_f32, ricemath_gum::coverage::coverage_factor, rm_gum_coverage_factor, rm_gum_coverage_factor_f32, (0.5, 1.0), (<f32 as Float>::from_f64(0.5), <f32 as Float>::from_f64(1.0)) }
    fixture! { expanded_uncertainty, expanded_uncertainty_f32, ricemath_gum::coverage::expanded_uncertainty, rm_gum_expanded_uncertainty, rm_gum_expanded_uncertainty_f32, (0.0, 0.95, 2.0), (<f32 as Float>::from_f64(0.0), <f32 as Float>::from_f64(0.949_999_988_079_071), <f32 as Float>::from_f64(2.0)) }
    fixture! { coverage_probability, coverage_probability_f32, ricemath_gum::coverage::coverage_probability, rm_gum_coverage_probability, rm_gum_coverage_probability_f32, (0.0, 1.0), (<f32 as Float>::from_f64(0.0), <f32 as Float>::from_f64(1.0)) }
    fixture! { type_b_degrees_of_freedom, type_b_degrees_of_freedom_f32, ricemath_gum::welch::type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom_f32, (0.5), (<f32 as Float>::from_f64(0.5)) }
    fixture!(@slice effective_degrees_of_freedom, effective_degrees_of_freedom_f32, ricemath_gum::welch::effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom_f32, ([1.039_603_601_593_170_2], [3.824_731_940_323_824_5], [50.0]), ([<f32 as Float>::from_f64(1.039_603_590_965_271)], [<f32 as Float>::from_f64(3.824_731_826_782_226_6)], [<f32 as Float>::from_f64(50.0)]));
    fixture!(@slice combined_standard_uncertainty, combined_standard_uncertainty_f32, ricemath_gum::combine::combined_standard_uncertainty, rm_gum_combined_standard_uncertainty, rm_gum_combined_standard_uncertainty_f32, ([-0.002_173_083_131_720_221], [0.008_765_454_478_991_595]), ([<f32 as Float>::from_f64(-0.002_173_083_135_858_178)], [<f32 as Float>::from_f64(0.008_765_454_404_056_072)]));
    fixture!(@slice combined_standard_uncertainty_correlated, combined_standard_uncertainty_correlated_f32, ricemath_gum::combine::combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated_f32, ([-0.110_637_903_123_053_38], [0.001_950_708_251_940_169_2], [1.0]), ([<f32 as Float>::from_f64(-0.110_637_903_213_500_98)], [<f32 as Float>::from_f64(0.001_950_708_217_918_872_8)], [<f32 as Float>::from_f64(1.0)]));
    fixture!(@slice combined_standard_uncertainty_covariance, combined_standard_uncertainty_covariance_f32, ricemath_gum::combine::combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance_f32, ([-0.018_203_144_528_501_282], [0.163_390_774_042_848_94]), ([<f32 as Float>::from_f64(-0.018_203_144_893_050_194)], [<f32 as Float>::from_f64(0.163_390_770_554_542_54)]));
    macro_rules! checks {
        ($module:ident, $ty:ty, $cdf:ident, $quantile:ident, $t:ident, $expanded:ident, $combined:ident, $uniform:ident) => {
            mod $module {
                use super::*;
                #[test]
                fn boundary_rules() {
                    let mut out: $ty = -123.0;
                    let detail = core::ptr::null_mut();
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $cdf(0.0, &mut out, detail) }, 0);
                    assert_eq!(out.to_bits(), {
                        let half: $ty = 0.5;
                        half.to_bits()
                    });
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $quantile(0.5, &mut out, detail) }, 0);
                    assert_eq!(
                        out.to_bits(),
                        ricemath_gum::normal_quantile::<$ty>(0.5).unwrap().to_bits()
                    );
                    let marker: $ty = -123.0;
                    out = marker;
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $expanded(-1.0, 0.95, 2.0, &mut out, detail) }, 257);
                    assert_eq!(out.to_bits(), marker.to_bits());
                    let c: [$ty; 2] = [1.0, 2.0];
                    let u: [$ty; 1] = [0.1];
                    assert_eq!(
                        // SAFETY: arrays are readable for the supplied lengths; out is writable.
                        unsafe { $combined(c.as_ptr(), 2, u.as_ptr(), 1, &mut out, detail,) },
                        769
                    );
                    assert_eq!(
                        // SAFETY: the empty slice has a non-null pointer; out is writable.
                        unsafe { $combined(c.as_ptr(), 0, u.as_ptr(), 1, &mut out, detail,) },
                        257
                    );
                    assert_eq!(
                        // SAFETY: null is rejected before dereferencing; other pointers are live.
                        unsafe { $combined(c.as_ptr(), 2, core::ptr::null(), 0, &mut out, detail) },
                        772
                    );
                    assert_eq!(
                        // SAFETY: null out is rejected before dereferencing; arrays are live.
                        unsafe {
                            $combined(c.as_ptr(), 2, u.as_ptr(), 1, core::ptr::null_mut(), detail)
                        },
                        1284
                    );
                    assert_eq!(out.to_bits(), {
                        let marker: $ty = -123.0;
                        marker.to_bits()
                    });
                    // SAFETY: out points to a live writable float.
                    assert_eq!(unsafe { $uniform(0, &mut out, detail) }, 0);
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
