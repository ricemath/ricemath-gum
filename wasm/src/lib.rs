//! WebAssembly module of ricemath-gum with a plain C ABI and no import.
//! The host writes the argument list (f64 values), calls `rm_gum_wasm_call` or
//! `rm_gum_wasm_call_f32` with a function number, and reads the result list.
//! The safe function [`call`] has no formula of its own: it calls the core.
use core::cell::RefCell;
use core::ffi::{CStr, c_char};
use ricemath_gum::combine::{
    combined_standard_uncertainty, combined_standard_uncertainty_correlated,
    combined_standard_uncertainty_covariance, output_correlation, output_covariance,
};
use ricemath_gum::coverage::{
    coverage_factor, coverage_factor_arcsine, coverage_factor_trapezoidal, coverage_probability,
    coverage_probability_trapezoidal, coverage_region_factor, coverage_region_probability,
    expanded_uncertainty,
};
use ricemath_gum::normal::{normal_cdf, normal_quantile};
use ricemath_gum::student_t::{student_t_cdf, student_t_quantile};
use ricemath_gum::{
    Dual, Error, Float, Jet, Model, RandomSource, Scalar, mixed_derivatives, sample,
    second_order_standard_uncertainty, sensitivity_coefficients, uniform_open,
};
use ricemath_gum_capi::{RmGumDistribution, RmGumErrorDetail, distribution_of, fault_of};

/// Status of a call that the module rejects before the core runs.
pub const RM_GUM_WASM_BAD_CALL: i32 = 100;
/// Most values in one argument list or result list.
pub const MAX_VALUES: usize = 16_777_216;
/// Number of functions with a C export; their numbers come first, in the order of `capi/src/lib.rs`.
pub const C_EXPORT_COUNT: usize = 17;

/// Function names; the index is the function number.
pub const FUNCTION_NAMES: [&CStr; 43] = [
    c"normal_cdf",
    c"normal_quantile",
    c"student_t_cdf",
    c"student_t_quantile",
    c"coverage_factor",
    c"expanded_uncertainty",
    c"coverage_probability",
    c"type_b_degrees_of_freedom",
    c"combined_standard_uncertainty",
    c"combined_standard_uncertainty_correlated",
    c"combined_standard_uncertainty_covariance",
    c"effective_degrees_of_freedom",
    c"uniform_open",
    c"mc_summary",
    c"sample",
    c"monte_carlo_fixed",
    c"monte_carlo_adaptive",
    c"uncertainty_budget",
    c"sensitivity_coefficients",
    c"mixed_derivatives",
    c"second_order_standard_uncertainty",
    c"uncertainty_contributions",
    c"contribution_shares",
    c"relative_uncertainty_power_model",
    c"output_covariance",
    c"output_correlation",
    c"coverage_factor_trapezoidal",
    c"coverage_probability_trapezoidal",
    c"coverage_factor_arcsine",
    c"coverage_region_probability",
    c"coverage_region_factor",
    c"monte_carlo_fixed_correlated",
    c"type_a_evaluation",
    c"type_a_covariance_of_means",
    c"type_a_correlation",
    c"gum_validation",
    c"mc_multivariate_summary",
    c"mc_coverage_region_factor",
    c"type_b_rectangular",
    c"type_b_triangular",
    c"type_b_arcsine",
    c"type_b_trapezoidal",
    c"type_b_curvilinear_trapezoidal",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The module rejected the call: wrong count, unknown number or too many values.
    BadCall(&'static str),
    /// The core returned an error; the C library code and detail.
    Core(ricemath_gum_capi::Fault),
}

type Handler = fn(&mut Args<'_>, &mut Vec<f64>) -> Result<(), Fault>;

struct Args<'a>(&'a [f64]);
impl Args<'_> {
    fn take(&mut self) -> Result<f64, Fault> {
        let (head, tail) = self.0.split_first().ok_or(Fault::BadCall("too few arguments"))?;
        self.0 = tail;
        Ok(*head)
    }
    fn float<T: Float>(&mut self) -> Result<T, Fault> {
        self.take().map(T::from_f64)
    }
    // An integer argument is a nonnegative whole number up to `MAX_VALUES`; no cast is needed.
    fn int(&mut self) -> Result<usize, Fault> {
        let (mut rest, mut n) = (self.take()?, 0_usize);
        for bit in (0..=24_u32).rev() {
            if rest >= f64::from(1_u32 << bit) {
                rest -= f64::from(1_u32 << bit);
                n |= 1_usize << bit;
            }
        }
        if rest.to_bits() << 1 == 0 && n <= MAX_VALUES {
            Ok(n)
        } else {
            Err(Fault::BadCall("an integer argument is not a whole number in range"))
        }
    }
    fn small(&mut self) -> Result<u32, Fault> {
        u32::try_from(self.int()?).map_err(|_| Fault::BadCall("integer too large"))
    }
    fn bits(&mut self) -> Result<u64, Fault> {
        self.take().map(f64::to_bits)
    }
    fn rest<T: Float>(&mut self) -> Vec<T> {
        let all = core::mem::take(&mut self.0);
        all.iter().map(|&v| T::from_f64(v)).collect()
    }
    fn counted<T: Float>(&mut self) -> Result<Vec<T>, Fault> {
        let n = self.int()?;
        let (head, tail) = self.0.split_at_checked(n).ok_or(Fault::BadCall("too few arguments"))?;
        self.0 = tail;
        Ok(head.iter().map(|&v| T::from_f64(v)).collect())
    }
    fn end(&self) -> Result<(), Fault> {
        if self.0.is_empty() { Ok(()) } else { Err(Fault::BadCall("too many arguments")) }
    }
}

fn push<T: Float>(out: &mut Vec<f64>, r: Result<T, Error>, names: &[&str]) -> Result<(), Fault> {
    out.push(r.map_err(|e| Fault::Core(fault_of(&e, names)))?.to_f64());
    Ok(())
}
fn push_all<T: Float>(out: &mut Vec<f64>, r: Result<(), Error>, v: &[T], n: &[&str]) -> Result<(), Fault> {
    r.map_err(|e| Fault::Core(fault_of(&e, n)))?;
    out.extend(v.iter().map(|x| x.to_f64()));
    Ok(())
}

macro_rules! floats {
    ($name:ident, $core:path, $($a:ident),+) => {
        fn $name<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
            $(let $a = a.float::<T>()?;)+
            a.end()?;
            push(out, $core($($a),+), &[$(stringify!($a)),+])
        }
    };
}
floats!(f_normal_cdf, normal_cdf, z);
floats!(f_normal_quantile, normal_quantile, p);
floats!(f_student_t_cdf, student_t_cdf, t, nu);
floats!(f_student_t_quantile, student_t_quantile, p, nu);
floats!(f_coverage_factor, coverage_factor, p, nu);
floats!(f_expanded_uncertainty, expanded_uncertainty, u_c, p, nu);
floats!(f_coverage_probability, coverage_probability, k, nu);
floats!(f_factor_trapezoidal, coverage_factor_trapezoidal, p, beta);
floats!(f_probability_trapezoidal, coverage_probability_trapezoidal, k, beta);
floats!(f_factor_arcsine, coverage_factor_arcsine, p);

fn f_region_probability<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (k, m) = (a.float::<T>()?, a.small()?);
    a.end()?;
    push(out, coverage_region_probability(k, m), &["k", "m"])
}
fn f_region_factor<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (p, m) = (a.float::<T>()?, a.small()?);
    a.end()?;
    push(out, coverage_region_factor(p, m), &["p", "m"])
}
fn f_combined<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (c, u) = (a.counted::<T>()?, a.rest::<T>());
    push(out, combined_standard_uncertainty(&c, &u), &["c", "u"])
}
fn f_correlated<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (c, u, r) = (a.counted::<T>()?, a.counted::<T>()?, a.rest::<T>());
    push(out, combined_standard_uncertainty_correlated(&c, &u, &r), &["c", "u", "r"])
}
fn f_covariance<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (c, v) = (a.counted::<T>()?, a.rest::<T>());
    push(out, combined_standard_uncertainty_covariance(&c, &v), &["c", "v"])
}
fn square(m: usize) -> Result<usize, Fault> {
    m.checked_mul(m).filter(|n| *n <= MAX_VALUES).ok_or(Fault::BadCall("matrix too large"))
}
fn f_output_covariance<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = a.int()?;
    let (c, v, mut o) = (a.counted::<T>()?, a.rest::<T>(), vec![T::ZERO; square(m)?]);
    push_all(out, output_covariance(&c, m, &v, &mut o), &o, &["c", "m", "v", "out"])
}
fn f_output_correlation<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let m = a.int()?;
    let (u_y, mut o) = (a.rest::<T>(), vec![T::ZERO; square(m)?]);
    push_all(out, output_correlation(&u_y, m, &mut o), &o, &["u_y", "m", "out"])
}
fn f_uniform_open<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let bits = a.bits()?;
    a.end()?;
    out.push(uniform_open::<T>(bits).to_f64());
    Ok(())
}

// A random source for `sample`: SplitMix64 on the seed given in the argument list.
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
fn f_sample<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let kind = i32::try_from(a.int()?).map_err(|_| Fault::BadCall("kind too large"))?;
    let (x, y, z) = (a.float::<T>()?, a.float::<T>()?, a.float::<T>()?);
    let mut rng = SplitMix(a.bits()?);
    a.end()?;
    let names = ["kind", "a", "b", "c", "seed"];
    let d = distribution_of(&RmGumDistribution { a: x, b: y, c: z, kind }).map_err(|e| Fault::Core(fault_of(&e, &names)))?;
    push(out, sample(&d, &mut rng), &names)
}

// The built-in models of the model functions: 0 sum, 1 product, 2 sum of squares of the inputs.
struct Builtin(u32);
impl<T: Float> Model<T> for Builtin {
    fn eval<S: Scalar<T>>(&self, x: &[S]) -> S {
        match self.0 {
            0 => x.iter().fold(S::constant(T::ZERO), |s, v| s + *v),
            1 => x.iter().fold(S::constant(T::ONE), |s, v| s * *v),
            _ => x.iter().fold(S::constant(T::ZERO), |s, v| s + *v * *v),
        }
    }
}
fn model(a: &mut Args<'_>) -> Result<Builtin, Fault> {
    Some(a.small()?).filter(|m| *m < 3).map(Builtin).ok_or(Fault::BadCall("unknown model"))
}
fn f_sensitivity<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (m, x) = (model(a)?, a.rest::<T>());
    let (mut work, mut c) = (vec![Dual::constant(T::ZERO); x.len()], vec![T::ZERO; x.len()]);
    let value = sensitivity_coefficients(&m, &x, &mut work, &mut c).map_err(|e| Fault::Core(fault_of(&e, &["model", "x", "work", "c"])))?;
    out.push(value.to_f64());
    out.extend(c.iter().map(|v| v.to_f64()));
    Ok(())
}
fn f_mixed<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (m, i, j, x) = (model(a)?, a.int()?, a.int()?, a.rest::<T>());
    let mut work = vec![Jet::constant(T::ZERO); x.len()];
    let d = mixed_derivatives(&m, &x, i, j, &mut work).map_err(|e| Fault::Core(fault_of(&e, &["model", "x", "i", "j", "work"])))?;
    out.extend([d.value, d.d_i, d.d_j, d.d_ii, d.d_ij, d.d_jj].map(Float::to_f64));
    Ok(())
}
fn f_second_order<T: Float>(a: &mut Args<'_>, out: &mut Vec<f64>) -> Result<(), Fault> {
    let (m, x, u) = (model(a)?, a.counted::<T>()?, a.rest::<T>());
    let mut work = vec![Jet::constant(T::ZERO); x.len()];
    push(out, second_order_standard_uncertainty(&m, &x, &u, &mut work), &["model", "x", "u", "work"])
}

fn handler<T: Float>(function: u32) -> Option<Handler> {
    let table: [Option<Handler>; 43] = [
        Some(f_normal_cdf::<T>), Some(f_normal_quantile::<T>), Some(f_student_t_cdf::<T>),
        Some(f_student_t_quantile::<T>), Some(f_coverage_factor::<T>), Some(f_expanded_uncertainty::<T>),
        Some(f_coverage_probability::<T>), None, Some(f_combined::<T>), Some(f_correlated::<T>),
        Some(f_covariance::<T>), None, Some(f_uniform_open::<T>), None, Some(f_sample::<T>), None, None,
        None, Some(f_sensitivity::<T>), Some(f_mixed::<T>), Some(f_second_order::<T>), None, None, None,
        Some(f_output_covariance::<T>), Some(f_output_correlation::<T>), Some(f_factor_trapezoidal::<T>),
        Some(f_probability_trapezoidal::<T>), Some(f_factor_arcsine::<T>), Some(f_region_probability::<T>),
        Some(f_region_factor::<T>), None, None, None, None, None, None, None, None, None, None, None, None,
    ];
    table.get(usize::try_from(function).ok()?).copied().flatten()
}

/// Call a function by number with a list of f64 arguments; `T` is the float type of the core.
/// With `f32` each float argument is rounded to f32.
/// # Errors
/// `BadCall` for a wrong count, an unknown or not yet supported number or too many values;
/// `Core` for an error of the core. On error `out` is empty.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let run = || {
        let h = handler::<T>(function).filter(|_| args.len() <= MAX_VALUES);
        h.ok_or(Fault::BadCall("unknown function or too many values"))?(&mut Args(args), out)
    };
    let result = run();
    if result.is_err() {
        out.clear();
    }
    result
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmGumErrorDetail,
}
fn blank(code: i32) -> RmGumErrorDetail {
    RmGumErrorDetail { code, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: RmGumErrorDetail { code: 0, set: 0, expected: 0, found: 0, index: 0, expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] } }) };
}
fn address<T>(p: *const T) -> u32 {
    u32::try_from(p.addr()).unwrap_or(0)
}
fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|s| {
        let State { args, result, detail } = &mut *s.borrow_mut();
        match call::<T>(function, args, result) {
            Ok(()) => *detail = blank(0),
            Err(Fault::Core(f)) => *detail = f.detail(),
            Err(Fault::BadCall(why)) => {
                *detail = blank(RM_GUM_WASM_BAD_CALL);
                for (slot, b) in detail.reason.iter_mut().zip(why.bytes().take(127)) {
                    *slot = c_char::from_ne_bytes([b]);
                }
            }
        }
        detail.code
    })
}

/// Set the length of the argument list (new values are zero); returns its address, or 0 if `count` is above the limit.
/// The address is valid until the next call of this function.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_args(count: u32) -> u32 {
    STATE.with(|s| {
        let args = &mut s.borrow_mut().args;
        match usize::try_from(count).ok().filter(|n| *n <= MAX_VALUES) {
            Some(n) => {
                args.resize(n, 0.0);
                address(args.as_ptr())
            }
            None => 0,
        }
    })
}
/// Call a function with f64 arithmetic. Status 0, a C code of a core error, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}
/// Call a function with f32 arithmetic: each float argument is rounded to f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}
/// Address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_result_ptr() -> u32 {
    STATE.with(|s| address(s.borrow().result.as_ptr()))
}
/// Length of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_result_len() -> u32 {
    STATE.with(|s| u32::try_from(s.borrow().result.len()).unwrap_or(0))
}
/// Address of the detail record (`RmGumErrorDetail` of the C library) of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_error_ptr() -> u32 {
    STATE.with(|s| address(&raw const s.borrow().detail))
}
/// Number of function numbers.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}
/// Address of the NUL-terminated name of a function number, or 0.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function).ok().and_then(|n| FUNCTION_NAMES.get(n)).map_or(0, |s| address(s.as_ptr()))
}
/// Address of the NUL-terminated name of a status.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_status_name(status: i32) -> u32 {
    if status == RM_GUM_WASM_BAD_CALL {
        address(c"bad_call".as_ptr())
    } else {
        address(ricemath_gum_capi::rm_gum_error_kind_name(status))
    }
}
/// Address of the NUL-terminated version string.
#[unsafe(no_mangle)]
pub extern "C" fn rm_gum_wasm_version() -> u32 {
    address(ricemath_gum_capi::rm_gum_version())
}

#[cfg(test)]
mod tests;
