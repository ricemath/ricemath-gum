//! Replay C exports against core bits, status codes, details, and buffer mutations.
#![cfg(test)]
#[path = "../../tests/common/models.rs"]
mod models;
#[path = "../../tests/common/rng.rs"]
mod rng;
use core::{ffi::c_void, ptr};
use ricemath_gum::{self as gum, Distribution, Error, Float, Model, RandomSource};
use ricemath_gum_capi::*;
use std::collections::{BTreeMap, BTreeSet};

impl RandomSource for rng::SplitMix64 {
    fn next_u64(&mut self) -> u64 {
        self.next()
    }
}
unsafe extern "C" fn random(ctx: *mut c_void) -> u64 {
    // SAFETY: each call supplies an exclusively borrowed live SplitMix64.
    unsafe { &mut *ctx.cast::<rng::SplitMix64>() }.next()
}
trait Bits: Copy {
    fn bits(self) -> Vec<u64>;
}
impl Bits for f64 {
    fn bits(self) -> Vec<u64> {
        vec![self.to_bits()]
    }
}
impl Bits for f32 {
    fn bits(self) -> Vec<u64> {
        vec![u64::from(self.to_bits())]
    }
}
impl<T: Bits> Bits for RmGumMcSummary<T> {
    fn bits(self) -> Vec<u64> {
        [
            self.mean,
            self.standard_uncertainty,
            self.symmetric_low,
            self.symmetric_high,
            self.shortest_low,
            self.shortest_high,
        ]
        .into_iter()
        .flat_map(Bits::bits)
        .collect()
    }
}
impl<T: Bits> Bits for RmGumMcResult<T> {
    fn bits(self) -> Vec<u64> {
        let mut b = self.summary.bits();
        b.extend([self.trials, self.batches]);
        b.extend(self.numerical_tolerance.bits());
        b
    }
}
fn same<T: Bits>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.bits() == b.bits())
}
fn detail(code: i32) -> RmGumErrorDetail {
    RmGumErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}
fn check<T: Bits>(
    expected: &Result<T, Error>,
    names: &[&str],
    error: &str,
    marker: T,
    mut call: impl FnMut(*mut T, *mut RmGumErrorDetail) -> (i32, bool),
) -> bool {
    let (code, wanted, output) = match expected {
        Ok(v) => (0, detail(0), *v),
        Err(e) => (error_code(e, names), fault_of(e, names).detail(), marker),
    };
    let kind = match error {
        "-" => 0,
        "NoValue" => RM_GUM_NO_VALUE,
        "NoConvergence" => RM_GUM_NO_CONVERGENCE,
        s if s.starts_with("InvalidInput:") => RM_GUM_INVALID_INPUT,
        _ => panic!("unknown fixture error {error}"),
    };
    let mut dirty = RmGumErrorDetail {
        code: -77,
        set: 31,
        expected: 11,
        found: 12,
        index: 13,
        expected_value: 14.0,
        found_value: 15.0,
        field: [65; 32],
        reason: [66; 128],
    };
    let mut out = marker;
    let (status, buffers) = call(&raw mut out, &raw mut dirty);
    let mut ok = status == code
        && rm_gum_error_kind(status) == kind
        && buffers
        && out.bits() == output.bits()
        && dirty.code == wanted.code
        && dirty.set == wanted.set
        && (dirty.expected, dirty.found, dirty.index)
            == (wanted.expected, wanted.found, wanted.index)
        && dirty.expected_value.to_bits() == wanted.expected_value.to_bits()
        && dirty.found_value.to_bits() == wanted.found_value.to_bits()
        && dirty.field == wanted.field
        && dirty.reason == wanted.reason;
    if expected.is_err() {
        out = marker;
        let (status, buffers) = call(&raw mut out, ptr::null_mut());
        ok &= status == code && buffers && out.bits() == marker.bits();
    }
    ok
}
fn distributions<T: Float>(
    names: &str,
    args: &[T],
) -> (Vec<Distribution<T>>, Vec<RmGumDistribution<T>>) {
    let mut offset = 0;
    let mut core = Vec::new();
    let mut c = Vec::new();
    for name in names.split('.') {
        let a = args[offset];
        let b = args[offset + 1];
        let third = matches!(name, "triangular" | "student_t");
        let v = if third { args[offset + 2] } else { T::ZERO };
        let (kind, d) = match name {
            "normal" => (
                RM_GUM_DIST_NORMAL,
                Distribution::Normal {
                    mean: a,
                    standard_deviation: b,
                },
            ),
            "rectangular" => (
                RM_GUM_DIST_RECTANGULAR,
                Distribution::Rectangular { lower: a, upper: b },
            ),
            "triangular" => (
                RM_GUM_DIST_TRIANGULAR,
                Distribution::Triangular {
                    lower: a,
                    mode: b,
                    upper: v,
                },
            ),
            "arcsine" => (
                RM_GUM_DIST_ARCSINE,
                Distribution::Arcsine { lower: a, upper: b },
            ),
            "student_t" => (
                RM_GUM_DIST_STUDENT_T,
                Distribution::StudentT {
                    mean: a,
                    scale: b,
                    degrees_of_freedom: v,
                },
            ),
            _ => panic!("unknown distribution {name}"),
        };
        core.push(d);
        c.push(RmGumDistribution { a, b, c: v, kind });
        offset += if third { 3 } else { 2 };
    }
    (core, c)
}
macro_rules! pick64 {
    ($a:ident, $b:ident) => {
        $a
    };
}
macro_rules! pick32 {
    ($a:ident, $b:ident) => {
        $b
    };
}
macro_rules! entry {
    ($pick:ident, $core:path, $c64:ident, $c32:ident, $mode:ident ($($a:expr),*), $names:expr, $error:expr) => {{
        let expected = $core($($a),*);
        check(&expected, $names, $error, -123.0, |out, detail| {
            (entry!(@call $mode, $pick!($c64, $c32), out, detail; $($a),*), true)
        })
    }};
    (@call scalar, $f:expr, $out:expr, $detail:expr; $($a:expr),*) => {
        // SAFETY: outputs are live, aligned, disjoint storage; details may be null.
        unsafe { $f($($a,)* $out, $detail) }
    };
    (@call slices, $f:expr, $out:expr, $detail:expr; $a:expr, $b:expr $(, $c:expr)?) => {
        // SAFETY: slices and outputs are live, aligned, disjoint storage.
        unsafe { $f(($a).as_ptr(), ($a).len(), ($b).as_ptr(), ($b).len() $(, ($c).as_ptr(), ($c).len())?, $out, $detail) }
    };
}
static CALLS: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);
fn tick() {
    CALLS.fetch_add(1, core::sync::atomic::Ordering::Relaxed);
}
fn dirty() -> RmGumErrorDetail {
    RmGumErrorDetail {
        code: -77,
        set: 31,
        expected: 11,
        found: 12,
        index: 13,
        expected_value: 14.0,
        found_value: 15.0,
        field: [65; 32],
        reason: [66; 128],
    }
}
fn text(d: &RmGumErrorDetail) -> (String, String) {
    let f = |s: &[core::ffi::c_char]| {
        let b: Vec<u8> = s
            .iter()
            .take_while(|c| **c != 0)
            .map(|c| c.to_ne_bytes()[0])
            .collect();
        String::from_utf8(b).unwrap()
    };
    (f(&d.field), f(&d.reason))
}
/// Call with a filled detail, compare with the core fault, and repeat an error call with a null detail.
fn probe<T: Bits>(
    what: &str,
    expected: &Result<T, Error>,
    names: &[&str],
    marker: T,
    mut call: impl FnMut(*mut T, *mut RmGumErrorDetail) -> i32,
) -> (i32, RmGumErrorDetail) {
    let (code, wanted) = match expected {
        Ok(_) => (0, detail(0)),
        Err(e) => (error_code(e, names), fault_of(e, names).detail()),
    };
    let mut d = dirty();
    let mut out = marker;
    let status = call(&raw mut out, &raw mut d);
    tick();
    assert_eq!(status, code, "{what}: status");
    assert!(d == wanted, "{what}: detail differs from the core fault");
    if expected.is_err() {
        assert_eq!(out.bits(), marker.bits(), "{what}: out was written");
        assert_eq!(
            call(&raw mut out, ptr::null_mut()),
            code,
            "{what}: null detail"
        );
        tick();
    }
    (status, d)
}
/// Functions where the core names another argument for a NaN: none.
const OTHER_NAME: &[(&str, usize)] = &[];
macro_rules! nan_case {
    ($pick:ident, $first:expr, $ty:ty, $core:path, $c64:ident, $c32:ident, $fname:literal, $names:expr, [$($i:tt),+]) => {{
        let (_, a) = $first($fname);
        let names: &[&str] = $names;
        for k in [$($i),+] {
            let mut b = [$(a[$i]),+];
            b[k] = <$ty>::NAN;
            let expected = $core($(b[$i]),+);
            let what = format!("{} NaN at {}", $fname, names[k]);
            let (s, d) = probe(&what, &expected, names, -123.0, |out, detail| {
                // SAFETY: outputs are live, aligned, disjoint storage.
                unsafe { $pick!($c64, $c32)($(b[$i],)+ out, detail) }
            });
            if expected.is_err() && !OTHER_NAME.contains(&($fname, k)) {
                assert_eq!(rm_gum_error_kind(s), RM_GUM_INVALID_INPUT, "{what}: kind");
                assert_eq!((s >> 8) - 1, i32::try_from(k).unwrap(), "{what}: position");
                assert_eq!(text(&d).0, names[k], "{what}: field");
            }
        }
    }};
}
macro_rules! slice_case {
    ($pick:ident, $first:expr, $name:literal, $c64:ident, $c32:ident, 2) => {{
        let (n, a) = $first($name);
        slice_case!(@run $pick, $c64, $c32, $name, &a[..n], &a[n..a.len() - 1], &a[n..], (c, u) -> (c.as_ptr(), c.len(), u.as_ptr(), u.len()));
    }};
    ($pick:ident, $first:expr, $name:literal, $c64:ident, $c32:ident, 3) => {{
        let (n, a) = $first($name);
        slice_case!(@run $pick, $c64, $c32, $name, &a[..n], &a[n..2 * n - 1], &a[n..2 * n], (c, u, &a[2 * n..]) -> (c.as_ptr(), c.len(), u.as_ptr(), u.len(), a[2 * n..].as_ptr(), a.len() - 2 * n));
    }};
    (@run $pick:ident, $c64:ident, $c32:ident, $name:literal, $c:expr, $short:expr, $full:expr, ($c1:ident, $u1:ident $(, $t:expr)?) -> ($($arg:expr),+)) => {{
        let run = |$c1: &[_], $u1: &[_]| {
            let marker = -123.0;
            let mut out = marker;
            let mut d = dirty();
            // SAFETY: slices and outputs are live, aligned, disjoint storage.
            let s = unsafe { $pick!($c64, $c32)($($arg,)+ &raw mut out, &raw mut d) };
            tick();
            (s, out.to_bits() == marker.to_bits())
        };
        let (s, kept) = run($c, $short);
        assert!(kept && rm_gum_error_kind(s) == RM_GUM_INVALID_INPUT && (s >> 8) - 1 == 2, "{}: short second slice gives {s}", $name);
        let (s, kept) = run(&$c[..0], $full);
        assert!(kept && s == 257, "{}: empty c gives {s}", $name);
    }};
}
macro_rules! suite {
    ($module:ident, $ty:ty, $pick:ident, $file:literal, $text:expr, $rows:literal) => {
        mod $module {
            use super::*;
            type F = $ty;
            unsafe extern "C" fn model(x: *const F, n: usize, ctx: *mut c_void) -> F {
                // SAFETY: adapter supplies n readable numbers for the duration of the callback.
                let x = unsafe { core::slice::from_raw_parts(x, n) };
                // SAFETY: context points to the live TestModel for this call.
                unsafe { &*ctx.cast::<models::TestModel>() }.eval(x)
            }
            fn empty() -> RmGumMcSummary<F> {
                RmGumMcSummary { mean: -123.0, standard_uncertainty: -123.0, symmetric_low: -123.0,
                    symmetric_high: -123.0, shortest_low: -123.0, shortest_high: -123.0 }
            }
            fn scalar(function: &str, a: &[F], n: usize, error: &str, variant: &str) -> Option<bool> {
                let end = (2 * n).min(a.len());
                Some(match function {
                    "normal_cdf" => entry!($pick, gum::normal::normal_cdf, rm_gum_normal_cdf, rm_gum_normal_cdf_f32, scalar (a[0]), &["z", "out"], error),
                    "normal_quantile" => entry!($pick, gum::normal::normal_quantile, rm_gum_normal_quantile, rm_gum_normal_quantile_f32, scalar (a[0]), &["p", "out"], error),
                    "student_t_cdf" => entry!($pick, gum::student_t::student_t_cdf, rm_gum_student_t_cdf, rm_gum_student_t_cdf_f32, scalar (a[0], a[1]), &["t", "nu", "out"], error),
                    "student_t_quantile" => entry!($pick, gum::student_t::student_t_quantile, rm_gum_student_t_quantile, rm_gum_student_t_quantile_f32, scalar (a[0], a[1]), &["p", "nu", "out"], error),
                    "coverage_factor" => entry!($pick, gum::coverage::coverage_factor, rm_gum_coverage_factor, rm_gum_coverage_factor_f32, scalar (a[0], a[1]), &["p", "nu", "out"], error),
                    "expanded_uncertainty" => entry!($pick, gum::coverage::expanded_uncertainty, rm_gum_expanded_uncertainty, rm_gum_expanded_uncertainty_f32, scalar (a[0], a[1], a[2]), &["u_c", "p", "nu", "out"], error),
                    "coverage_probability" => entry!($pick, gum::coverage::coverage_probability, rm_gum_coverage_probability, rm_gum_coverage_probability_f32, scalar (a[0], a[1]), &["k", "nu", "out"], error),
                    "type_b_degrees_of_freedom" => entry!($pick, gum::welch::type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom_f32, scalar (a[0]), &["relative_uncertainty", "out"], error),
                    "combined_standard_uncertainty" => entry!($pick, gum::combine::combined_standard_uncertainty, rm_gum_combined_standard_uncertainty, rm_gum_combined_standard_uncertainty_f32, slices (&a[..n], &a[n..]), &["c", "c_len", "u", "u_len", "out"], error),
                    "combined_standard_uncertainty_correlated" => entry!($pick, gum::combine::combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated_f32, slices (&a[..n], &a[n..end], &a[end..]), &["c", "c_len", "u", "u_len", "r", "r_len", "out"], error),
                    "combined_standard_uncertainty_covariance" => entry!($pick, gum::combine::combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance_f32, slices (&a[..n], &a[n..]), &["c", "c_len", "v", "v_len", "out"], error),
                    "effective_degrees_of_freedom" => entry!($pick, gum::welch::effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom_f32, slices (&a[..n], &a[n..end], &a[end..]), &["c", "c_len", "u", "u_len", "nu", "nu_len", "out"], error),
                    "uniform_open" => {
                        let bits = variant[1..].parse().unwrap();
                        let expected = Ok(gum::uniform_open::<F>(bits));
                        check(&expected, &["bits", "out"], error, -123.0, |out, detail| {
                            // SAFETY: outputs are valid disjoint storage.
                            (unsafe { $pick!(rm_gum_uniform_open, rm_gum_uniform_open_f32)(bits, out, detail) }, true)
                        })
                    }
                    _ => return None,
                })
            }
            fn sampling(variant: &str, a: &[F], error: &str) -> bool {
                let parts: Vec<_> = variant.split('/').collect();
                let (d, c) = distributions(parts[0], a);
                let seed = parts[2][1..].parse().unwrap();
                let index: usize = parts[3][1..].parse().unwrap();
                let mut rng = rng::SplitMix64::new(seed);
                let mut c_rng = rng::SplitMix64::new(seed);
                let mut ok = true;
                for i in 0..=index {
                    let expected = gum::sample(&d[0], &mut rng);
                    let mut first = true;
                    ok &= check(&expected, &["distribution", "rng", "rng_ctx", "out"], error, -123.0, |out, detail| {
                        let mut fresh = rng::SplitMix64::new(seed);
                        let source = if first { first = false; &mut c_rng } else {
                            for _ in 0..i { gum::sample(&d[0], &mut fresh).unwrap(); }
                            &mut fresh
                        };
                        // SAFETY: all storage and the RNG context are live and disjoint.
                        (unsafe { $pick!(rm_gum_sample, rm_gum_sample_f32)(&c[0], Some(random), ptr::from_mut(source).cast(), out, detail) }, true)
                    });
                    if expected.is_err() { break; }
                }
                ok
            }
            fn summary(variant: &str, n: usize, a: &[F], error: &str) -> bool {
                let set = variant.split('/').next().unwrap();
                let (original, p) = if let Some(count) = set.strip_prefix('g') {
                    let count: u32 = count.parse().unwrap();
                    let values = (1..=count).map(|k| {
                        let w = (f64::from(k) * 0.618_033_988_749_894_9).fract();
                        F::from_f64(a[1].to_f64() + a[2].to_f64() * ((w * w) * w))
                    }).collect::<Vec<_>>();
                    (values, a[3])
                } else { (a[..n].to_vec(), a[n]) };
                let mut reference = original.clone();
                let expected = gum::mc_summary(&mut reference, p).map(|s| summary_of(&s));
                check(&expected, &["values", "values_len", "p", "out"], error, empty(), |out, detail| {
                    let mut fresh = original.clone();
                    // SAFETY: writable buffers are disjoint and valid for their lengths.
                    let status = unsafe { $pick!(rm_gum_mc_summary, rm_gum_mc_summary_f32)(fresh.as_mut_ptr(), fresh.len(), p, out, detail) };
                    (status, same(&fresh, &reference))
                })
            }
            fn monte_carlo(function: &str, variant: &str, n: usize, a: &[F], error: &str) -> bool {
                let parts: Vec<_> = variant.split('/').collect();
                let adaptive = function == "monte_carlo_adaptive";
                let (d, c) = distributions(parts[1], a);
                let seed = parts[2][1..].parse().unwrap();
                let count = parts[3][1..].parse().unwrap();
                let capacity = if adaptive { 400_000 } else { count };
                let digits = u32::try_from(count).unwrap();
                let p = *a.last().unwrap();
                let mut m = models::TestModel::from_name(variant);
                let mut rng = rng::SplitMix64::new(seed);
                let mut x = vec![0.0; n];
                let mut values = vec![0.0; capacity];
                let mut names = vec!["model", "model_ctx", "inputs", "inputs_len", "rng", "rng_ctx", "p"];
                if adaptive { names.push("significant_digits"); }
                names.extend(["x", "x_len", "values", "values_len", "out"]);
                if adaptive {
                    let expected = gum::monte_carlo_adaptive(&m, &d, &mut rng, p, digits, &mut x, &mut values).map(|r| mc_result_of(&r));
                    let marker = RmGumMcResult { summary: empty(), trials: 123, batches: 456, numerical_tolerance: -123.0 };
                    check(&expected, &names, error, marker, |out, detail| {
                        let mut fresh = rng::SplitMix64::new(seed);
                        let mut cx = vec![0.0; n]; let mut cv = vec![0.0; capacity];
                        // SAFETY: callbacks have live contexts; all buffers and output are disjoint.
                        let status = unsafe { $pick!(rm_gum_monte_carlo_adaptive, rm_gum_monte_carlo_adaptive_f32)(Some(model), (&raw mut m).cast(), c.as_ptr(), c.len(), Some(random), (&raw mut fresh).cast(), p, digits, cx.as_mut_ptr(), cx.len(), cv.as_mut_ptr(), cv.len(), out, detail) };
                        (status, same(&cx, &x) && same(&cv, &values))
                    })
                } else {
                    let expected = gum::monte_carlo_fixed(&m, &d, &mut rng, p, &mut x, &mut values).map(|s| summary_of(&s));
                    check(&expected, &names, error, empty(), |out, detail| {
                        let mut fresh = rng::SplitMix64::new(seed);
                        let mut cx = vec![0.0; n]; let mut cv = vec![0.0; capacity];
                        // SAFETY: callbacks have live contexts; all buffers and output are disjoint.
                        let status = unsafe { $pick!(rm_gum_monte_carlo_fixed, rm_gum_monte_carlo_fixed_f32)(Some(model), (&raw mut m).cast(), c.as_ptr(), c.len(), Some(random), (&raw mut fresh).cast(), p, cx.as_mut_ptr(), cx.len(), cv.as_mut_ptr(), cv.len(), out, detail) };
                        (status, same(&cx, &x) && same(&cv, &values))
                    })
                }
            }
            fn first(function: &str) -> (usize, Vec<F>) {
                let mut lines = $text.lines().filter(|l| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
                let col = |name| columns.iter().position(|c| *c == name).unwrap();
                for line in lines {
                    let f: Vec<_> = line.split('\t').collect();
                    if f[col("function")] == function && f[col("error")] == "-" {
                        let a = f[col("args")].split(',').map(|s| F::from_f64(s.parse::<f64>().unwrap())).collect();
                        return (f[col("n")].parse().unwrap_or(0), a);
                    }
                }
                panic!("no value row for {function}")
            }
            unsafe extern "C" fn first_input(x: *const F, _: usize, _: *mut c_void) -> F {
                // SAFETY: the adapter passes at least one readable input.
                unsafe { x.read() }
            }
            unsafe extern "C" fn draw(_: *mut c_void) -> u64 {
                static COUNT: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(1);
                rng::SplitMix64::new(COUNT.fetch_add(1, core::sync::atomic::Ordering::Relaxed)).next()
            }
            fn unit() -> RmGumDistribution<F> {
                RmGumDistribution { a: 0.0, b: 1.0, c: 0.0, kind: RM_GUM_DIST_NORMAL }
            }
            /// One Monte Carlo call with valid arguments, except the argument at `null` (index in the
            /// C argument list), `bad` (the first input) and the number of inputs and digits.
            fn mc_call(adaptive: bool, null: usize, count: usize, digits: u32, bad: Option<RmGumDistribution<F>>) -> i32 {
                let mut inputs = vec![unit(); count];
                if let Some(b) = bad { inputs[0] = b; }
                let s = usize::from(adaptive);
                let mut x = vec![0.0; count];
                let mut values = vec![0.0; if adaptive { 400_000 } else { 1000 }];
                let mut out = RmGumMcResult { summary: empty(), trials: 0, batches: 0, numerical_tolerance: 0.0 };
                let mut sum = empty();
                let model: RmGumModelFn<F> = if null == 0 { None } else { Some(first_input) };
                let rng: RmGumRandomFn = if null == 4 { None } else { Some(draw) };
                let ip = if null == 2 { ptr::null() } else { inputs.as_ptr() };
                let xp = if null == 7 + s { ptr::null_mut() } else { x.as_mut_ptr() };
                let vp = if null == 9 + s { ptr::null_mut() } else { values.as_mut_ptr() };
                let (rp, sp) = (if null == 11 + s { ptr::null_mut() } else { &raw mut out }, if null == 11 + s { ptr::null_mut() } else { &raw mut sum });
                tick();
                // SAFETY: buffers are live and disjoint; the callbacks read no context.
                unsafe {
                    if adaptive {
                        $pick!(rm_gum_monte_carlo_adaptive, rm_gum_monte_carlo_adaptive_f32)(model, ptr::null_mut(), ip, count, rng, ptr::null_mut(), 0.95, digits, xp, x.len(), vp, values.len(), rp, ptr::null_mut())
                    } else {
                        $pick!(rm_gum_monte_carlo_fixed, rm_gum_monte_carlo_fixed_f32)(model, ptr::null_mut(), ip, count, rng, ptr::null_mut(), 0.95, xp, x.len(), vp, values.len(), sp, ptr::null_mut())
                    }
                }
            }
            #[test]
            fn input_checks() {
                let start = std::time::Instant::now();
                let before = CALLS.load(core::sync::atomic::Ordering::Relaxed);
                // (a) one NaN argument at a time.
                nan_case!($pick, first, F, gum::normal::normal_cdf, rm_gum_normal_cdf, rm_gum_normal_cdf_f32, "normal_cdf", &["z", "out"], [0]);
                nan_case!($pick, first, F, gum::normal::normal_quantile, rm_gum_normal_quantile, rm_gum_normal_quantile_f32, "normal_quantile", &["p", "out"], [0]);
                nan_case!($pick, first, F, gum::student_t::student_t_cdf, rm_gum_student_t_cdf, rm_gum_student_t_cdf_f32, "student_t_cdf", &["t", "nu", "out"], [0, 1]);
                nan_case!($pick, first, F, gum::student_t::student_t_quantile, rm_gum_student_t_quantile, rm_gum_student_t_quantile_f32, "student_t_quantile", &["p", "nu", "out"], [0, 1]);
                nan_case!($pick, first, F, gum::coverage::coverage_factor, rm_gum_coverage_factor, rm_gum_coverage_factor_f32, "coverage_factor", &["p", "nu", "out"], [0, 1]);
                nan_case!($pick, first, F, gum::coverage::expanded_uncertainty, rm_gum_expanded_uncertainty, rm_gum_expanded_uncertainty_f32, "expanded_uncertainty", &["u_c", "p", "nu", "out"], [0, 1, 2]);
                nan_case!($pick, first, F, gum::coverage::coverage_probability, rm_gum_coverage_probability, rm_gum_coverage_probability_f32, "coverage_probability", &["k", "nu", "out"], [0, 1]);
                nan_case!($pick, first, F, gum::welch::type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom, rm_gum_type_b_degrees_of_freedom_f32, "type_b_degrees_of_freedom", &["relative_uncertainty", "out"], [0]);
                // (b) a short second slice and an empty c.
                slice_case!($pick, first, "combined_standard_uncertainty", rm_gum_combined_standard_uncertainty, rm_gum_combined_standard_uncertainty_f32, 2);
                slice_case!($pick, first, "combined_standard_uncertainty_covariance", rm_gum_combined_standard_uncertainty_covariance, rm_gum_combined_standard_uncertainty_covariance_f32, 2);
                slice_case!($pick, first, "combined_standard_uncertainty_correlated", rm_gum_combined_standard_uncertainty_correlated, rm_gum_combined_standard_uncertainty_correlated_f32, 3);
                slice_case!($pick, first, "effective_degrees_of_freedom", rm_gum_effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom_f32, 3);
                // (c) null pointers and callbacks: 4 + 256 * (k + 1).
                let null = |k: i32| RM_GUM_NULL_POINTER + 256 * (k + 1);
                let (n, a) = first("combined_standard_uncertainty");
                for (k, which) in [(0, 0), (2, 1), (4, 2)] {
                    let (c, u) = (&a[..n], &a[n..]);
                    let mut out = -123.0;
                    let mut d = dirty();
                    let p = |w: usize, v: &[F]| if w == which { ptr::null() } else { v.as_ptr() };
                    // SAFETY: non-null pointers are live; the null one is checked by the library.
                    let s = unsafe { $pick!(rm_gum_combined_standard_uncertainty, rm_gum_combined_standard_uncertainty_f32)(p(0, c), n, p(1, u), u.len(), if which == 2 { ptr::null_mut() } else { &raw mut out }, &raw mut d) };
                    tick();
                    assert_eq!(s, null(k), "slice null {k}");
                    assert_eq!(text(&d), (["c", "u", "out"][which].to_string(), "the pointer is null".to_string()));
                }
                let mut d = dirty();
                // SAFETY: a null out is checked by the library.
                let s = unsafe { $pick!(rm_gum_normal_cdf, rm_gum_normal_cdf_f32)(0.0, ptr::null_mut(), &raw mut d) };
                assert_eq!((s, text(&d).0), (null(1), "out".to_string()));
                // SAFETY: a null out is checked by the library.
                let s = unsafe { $pick!(rm_gum_uniform_open, rm_gum_uniform_open_f32)(0, ptr::null_mut(), ptr::null_mut()) };
                assert_eq!(s, null(1));
                let mut out = [-123.0; 7];
                let mut sm = empty();
                for k in [0, 3] {
                    let v = if k == 0 { ptr::null_mut() } else { out.as_mut_ptr() };
                    let o = if k == 3 { ptr::null_mut() } else { &raw mut sm };
                    // SAFETY: non-null pointers are live and disjoint.
                    let s = unsafe { $pick!(rm_gum_mc_summary, rm_gum_mc_summary_f32)(v, 7, 0.5, o, ptr::null_mut()) };
                    tick();
                    assert_eq!(s, null(k), "mc_summary null {k}");
                }
                let dist = unit();
                let mut o = -123.0;
                for (k, which) in [(0, 0), (1, 1), (3, 2)] {
                    let dp = if which == 0 { ptr::null() } else { &raw const dist };
                    let f: RmGumRandomFn = if which == 1 { None } else { Some(draw) };
                    let op = if which == 2 { ptr::null_mut() } else { &raw mut o };
                    // SAFETY: non-null pointers are live; the RNG reads no context.
                    let s = unsafe { $pick!(rm_gum_sample, rm_gum_sample_f32)(dp, f, ptr::null_mut(), op, ptr::null_mut()) };
                    tick();
                    assert_eq!(s, null(k), "sample null {k}");
                }
                // SAFETY: a null rng_ctx is accepted by a callback that reads no context.
                let s = unsafe { $pick!(rm_gum_sample, rm_gum_sample_f32)(&raw const dist, Some(draw), ptr::null_mut(), &raw mut o, ptr::null_mut()) };
                assert_eq!(s, 0);
                for adaptive in [false, true] {
                    let s = usize::from(adaptive);
                    // Callbacks read no context, so a null model_ctx (1) and rng_ctx (5) are accepted.
                    for (k, ok) in [(usize::MAX, true), (1, true), (5, true)] { assert_eq!(mc_call(adaptive, k, 1, 1, None) == 0, ok, "{adaptive} {k}"); }
                    for k in [0, 2, 4, 7 + s, 9 + s, 11 + s] {
                        assert_eq!(mc_call(adaptive, k, 1, 1, None), null(i32::try_from(k).unwrap()), "monte carlo null {k} adaptive={adaptive}");
                    }
                    assert_eq!(mc_call(adaptive, usize::MAX, 64, 1, None), 0, "64 inputs");
                    assert_eq!(mc_call(adaptive, usize::MAX, 65, 1, None), 769, "65 inputs");
                }
                // (d) the bad distributions of the sample error rows.
                let mut bad = 0;
                for line in $text.lines().filter(|l| l.starts_with("sample\t") && l.contains("InvalidInput")) {
                    let f: Vec<_> = line.split('\t').collect();
                    let args: Vec<F> = f[3].split(',').map(|s| F::from_f64(s.parse::<f64>().unwrap())).collect();
                    let (_, c) = distributions(f[1].split('/').next().unwrap(), &args);
                    let mut o = -123.0;
                    // SAFETY: all storage is live and disjoint; the RNG reads no context.
                    let s = unsafe { $pick!(rm_gum_sample, rm_gum_sample_f32)(&c[0], Some(draw), ptr::null_mut(), &raw mut o, ptr::null_mut()) };
                    tick();
                    assert!(rm_gum_error_kind(s) == RM_GUM_INVALID_INPUT && s >> 8 == 1 && o.to_bits() == F::from_f64(-123.0).to_bits(), "sample {line}: {s}");
                    let s = mc_call(false, usize::MAX, 1, 1, Some(c[0]));
                    assert!(rm_gum_error_kind(s) == RM_GUM_INVALID_INPUT && s >> 8 == 3, "monte carlo {line}: {s}");
                    bad += 1;
                }
                assert_eq!(bad, 8);
                // (e) the digits of the adaptive function.
                for digits in [0, 16] { assert_eq!(mc_call(true, usize::MAX, 1, digits, None), 2049, "digits {digits}"); }
                println!("{}: input_checks {} calls, seconds={:.3}", $file, CALLS.load(core::sync::atomic::Ordering::Relaxed) - before, start.elapsed().as_secs_f64());
            }
            #[test]
            fn replay() {
                let start = std::time::Instant::now();
                let mut lines = $text.lines().filter(|l| !l.starts_with('#'));
                let columns: Vec<_> = lines.next().unwrap().split('\t').collect();
                let col = |name| columns.iter().position(|c| *c == name).unwrap();
                let mut counts = BTreeMap::<&str, usize>::new();
                let mut cases = BTreeMap::<&str, BTreeSet<&str>>::new();
                let mut failures = Vec::new(); let mut errors = 0;
                for line in lines {
                    let fields: Vec<_> = line.split('\t').collect();
                    let function = fields[col("function")]; let variant = fields[col("variant")];
                    let error = fields[col("error")]; let args = fields[col("args")];
                    if matches!(function, "sensitivity_coefficients" | "mixed_derivatives" | "second_order_standard_uncertainty" | "uncertainty_budget" | "model_value" | "splitmix64") { continue; }
                    let n = fields[col("n")].parse().unwrap_or(0);
                    let a: Vec<F> = if args == "-" { Vec::new() } else { args.split(',').map(|s| F::from_f64(s.parse::<f64>().unwrap())).collect() };
                    *counts.entry(function).or_default() += 1;
                    errors += usize::from(error != "-");
                    let ok = match function {
                        "sample" => sampling(variant, &a, error),
                        "mc_summary" => summary(variant, n, &a, error),
                        "monte_carlo_fixed" | "monte_carlo_adaptive" => {
                            let case = variant.rsplit_once('/').unwrap().0;
                            if !cases.entry(function).or_default().insert(case) { continue; }
                            monte_carlo(function, variant, n, &a, error)
                        }
                        _ => scalar(function, &a, n, error, variant).unwrap_or_else(|| panic!("unknown function {function}")),
                    };
                    if !ok { failures.push(format!("{}: {function} {variant} args={args}", $file)); }
                }
                let rows: usize = counts.values().sum();
                println!("{}: {rows} replayed rows, {errors} error rows, counts={counts:?}, cases={cases:?}, seconds={:.3}", $file, start.elapsed().as_secs_f64());
                assert!(failures.is_empty(), "{} differences:\n{}", failures.len(), failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
                assert_eq!((rows, errors, counts.len()), ($rows, 82, 17));
                assert_eq!(cases["monte_carlo_fixed"].len(), 8);
                assert_eq!(cases["monte_carlo_adaptive"].len(), 6);
            }
        }
    };
}
suite!(
    double,
    f64,
    pick64,
    "values.tsv",
    include_str!("../../tests/fixtures/values.tsv"),
    1216
);
suite!(
    single,
    f32,
    pick32,
    "values_f32.tsv",
    include_str!("../../tests/fixtures/values_f32.tsv"),
    1199
);

/// Generated-table replay: the oracle supplies values and bounds, never the core under test.
fn numbers<T: Float>(s: &str) -> Vec<T> {
    s.split(',')
        .filter(|s| *s != "-")
        .map(|s| T::from_f64(s.parse().unwrap()))
        .collect()
}
fn oracle<T: Float>(got: &[T], want: &str, scale: &str, k: &str, stochastic: bool) {
    let want = numbers::<f64>(want);
    let scale = numbers::<f64>(scale);
    assert_eq!(got.len(), want.len());
    assert_eq!(got.len(), scale.len());
    for ((g, w), s) in got.iter().zip(want).zip(scale) {
        let bound =
            k.parse::<f64>().unwrap() * s * if stochastic { 1.0 } else { T::EPSILON.to_f64() };
        assert!(
            g.to_f64().to_bits() == w.to_bits() || (g.to_f64() - w).abs() <= bound,
            "oracle: {g} vs {w}, bound {bound}"
        );
    }
}
fn fixture_status(status: i32, d: &RmGumErrorDetail, error: &str) {
    assert_eq!(status, d.code);
    let (field, reason) = text(d);
    if error == "-" {
        assert_eq!(status, 0);
        assert!(field.is_empty() && reason.is_empty());
    } else {
        let (kind, input) = match error {
            "NoValue" => (2, None),
            "NoConvergence" => (3, None),
            e => (1, Some(e.strip_prefix("InvalidInput:").unwrap_or(e))),
        };
        assert_eq!(
            rm_gum_error_kind(status),
            kind,
            "{error}: {field}: {reason}"
        );
        assert!(!reason.is_empty(), "{error}: missing reason");
        if let Some(input) = input {
            assert_eq!(field, input);
        }
    }
}
/// Inventory comes from the actual header, so additions cannot silently escape replay.
fn numerical_exports(single: bool) -> BTreeSet<&'static str> {
    include_str!("../include/ricemath_gum.h")
        .lines()
        .filter_map(|line| line.strip_prefix("int32_t rm_gum_"))
        .filter_map(|line| line.split_once('(').map(|p| p.0))
        .filter(|name| *name != "error_kind" && name.ends_with("_f32") == single)
        .map(|name| name.strip_suffix("_f32").unwrap_or(name))
        // Generated number forms have their own indexed replay tests.
        .filter(|name| {
            !["_ratio", "_i64"].iter().any(|s| {
                name.strip_suffix(s).is_some_and(|base| {
                    include_str!("../include/ricemath_gum.h").contains(&format!("rm_gum_{base}("))
                })
            })
        })
        .filter(|name| !CONFORMITY_COMPARISON.contains(name))
        .collect()
}
/// Exports replayed by `conformity_comparison.rs` against `tests/data/conformity.tsv` and the comparison tables.
const CONFORMITY_COMPARISON: [&str; 21] = [
    "conformity_probability",
    "nonconformance_probability",
    "acceptance_limits",
    "guard_band_simple",
    "acceptance_limits_guarded",
    "conformity_decision",
    "measurement_capability_index",
    "test_uncertainty_ratio",
    "consumer_risk",
    "producer_risk",
    "en_number",
    "zeta_score",
    "z_score",
    "z_prime_score",
    "score_class",
    "degree_of_equivalence",
    "pairwise_degree_of_equivalence",
    "degree_of_equivalence_to_weighted_mean",
    "consistency_chi_square",
    "consensus_dersimonian_laird",
    "consensus_mandel_paule",
];
fn base_fixture_functions() -> BTreeSet<&'static str> {
    include_str!("../../tests/fixtures/values.tsv")
        .lines()
        .filter(|s| !s.starts_with('#'))
        .skip(1)
        .map(|s| s.split('\t').next().unwrap())
        .filter(|s| !matches!(*s, "model_value" | "splitmix64"))
        .collect()
}
macro_rules! extra_replay {
    ($module:ident, $ty:ty, $pick:ident, $suffix:literal) => {
        mod $module {
            use super::*;
            use gum::{Jet, Dual, Scalar};
            type F = $ty;
            unsafe extern "C" fn dual(x: *const F, n: usize, ctx: *mut c_void, out: *mut F) -> F {
                // SAFETY: the callback ABI supplies n pairs and a live model context.
                let (x, m) = unsafe { (core::slice::from_raw_parts(x, 2*n), &*ctx.cast::<models::TestModel>()) };
                let v: Vec<_> = x.chunks_exact(2).map(|v| Dual { value: v[0], derivative: v[1] }).collect();
                let y: Dual<F> = m.eval(&v);
                // SAFETY: the callback ABI provides nine writable slots.
                (unsafe { core::slice::from_raw_parts_mut(out, 9) })[0] = y.derivative;
                y.value
            }
            unsafe extern "C" fn jet(x: *const F, n: usize, ctx: *mut c_void, out: *mut F) -> F {
                // SAFETY: the callback ABI supplies n ten-slot jets and a live model context.
                let (x, m) = unsafe { (core::slice::from_raw_parts(x, 10*n), &*ctx.cast::<models::TestModel>()) };
                let v: Vec<_> = x.chunks_exact(10).map(|v| Jet { coefficients: v.try_into().unwrap() }).collect();
                let y: Jet<F> = m.eval(&v);
                // SAFETY: the callback ABI provides nine writable slots.
                unsafe { core::slice::from_raw_parts_mut(out, 9) }.copy_from_slice(&y.coefficients[1..]);
                y.value()
            }
            unsafe extern "C" fn linear(x: *const F, n: usize, ctx: *mut c_void) -> F {
                // SAFETY: caller keeps n inputs and n coefficients live throughout the call.
                let (x, c) = unsafe { (core::slice::from_raw_parts(x, n), core::slice::from_raw_parts(ctx.cast::<F>(), n)) };
                x.iter().zip(c).fold(0.0, |s, (x,c)| s + x*c)
            }

            type RowResult<'a> = (i32, Vec<F>, &'a str, &'a str, &'a str, &'a str, &'a str);
            fn simple_row<'a>(table: &str, f: &[&'a str], d: &mut RmGumErrorDetail) -> RowResult<'a> {
                let name = f[0];
                let num = |i: usize| F::from_f64(f[i].parse().unwrap());
                let int = |i: usize| f[i].parse::<usize>().unwrap();
                let mut out = [-123.0; 4];
                let mut flag = 99;
                match table {
                                "shapes" | "region" | "type_b" => {
                                    // SAFETY: scalar calls receive live, disjoint outputs.
                                    let status = unsafe { match name {
                                        "coverage_factor_trapezoidal" => $pick!(rm_gum_coverage_factor_trapezoidal, rm_gum_coverage_factor_trapezoidal_f32)(num(1), num(2), out.as_mut_ptr(), d),
                                        "coverage_probability_trapezoidal" => $pick!(rm_gum_coverage_probability_trapezoidal, rm_gum_coverage_probability_trapezoidal_f32)(num(1), num(2), out.as_mut_ptr(), d),
                                        "coverage_factor_arcsine" => $pick!(rm_gum_coverage_factor_arcsine, rm_gum_coverage_factor_arcsine_f32)(num(1), out.as_mut_ptr(), d),
                                        "coverage_region_factor" => $pick!(rm_gum_coverage_region_factor, rm_gum_coverage_region_factor_f32)(num(1), f[2].parse().unwrap(), out.as_mut_ptr(), d),
                                        "coverage_region_probability" => $pick!(rm_gum_coverage_region_probability, rm_gum_coverage_region_probability_f32)(num(1), f[2].parse().unwrap(), out.as_mut_ptr(), d),
                                        "type_b_rectangular" => $pick!(rm_gum_type_b_rectangular, rm_gum_type_b_rectangular_f32)(num(1), out.as_mut_ptr(), d),
                                        "type_b_triangular" => $pick!(rm_gum_type_b_triangular, rm_gum_type_b_triangular_f32)(num(1), out.as_mut_ptr(), d),
                                        "type_b_arcsine" => $pick!(rm_gum_type_b_arcsine, rm_gum_type_b_arcsine_f32)(num(1), out.as_mut_ptr(), d),
                                        "type_b_trapezoidal" => $pick!(rm_gum_type_b_trapezoidal, rm_gum_type_b_trapezoidal_f32)(num(1), num(2), out.as_mut_ptr(), d),
                                        "type_b_curvilinear_trapezoidal" => $pick!(rm_gum_type_b_curvilinear_trapezoidal, rm_gum_type_b_curvilinear_trapezoidal_f32)(num(1), num(2), out.as_mut_ptr(), d),
                                        _ => panic!("unknown scalar {name}"),
                                    }};
                                    let (scale, k, x) = if table == "type_b" { (f[5], f[6], f[7]) } else { (f[6], f[7], f[5]) };
                                    (status, vec![out[0]], f[3], f[4], scale, k, x)
                                }
                                "type_a" => {
                                    let (a,b) = (numbers::<F>(f[2]), numbers::<F>(f[3]));
                                    // SAFETY: slices and four output slots are disjoint and live.
                                    let status = unsafe { match name {
                                        "type_a_evaluation" => $pick!(rm_gum_type_a_evaluation, rm_gum_type_a_evaluation_f32)(a.as_ptr(), a.len(), out.as_mut_ptr(), d),
                                        "type_a_covariance_of_means" => $pick!(rm_gum_type_a_covariance_of_means, rm_gum_type_a_covariance_of_means_f32)(a.as_ptr(), a.len(), b.as_ptr(), b.len(), out.as_mut_ptr(), d),
                                        "type_a_correlation" => $pick!(rm_gum_type_a_correlation, rm_gum_type_a_correlation_f32)(a.as_ptr(), a.len(), b.as_ptr(), b.len(), out.as_mut_ptr(), d),
                                        _ => panic!("unknown type A {name}"),
                                    }};
                                    (status, out[..if name == "type_a_evaluation" {4} else {1}].to_vec(), f[4], f[5], f[6], f[7], f[8])
                                }
                                "contributions" => {
                                    let (c,x,u) = (numbers::<F>(f[2]), numbers::<F>(f[3]), numbers::<F>(f[4]));
                                    let mut v = vec![-123.0; int(5)];
                                    // SAFETY: all slices cover their stated lengths; outputs are disjoint.
                                    let status = unsafe { match name {
                                        "uncertainty_contributions" => $pick!(rm_gum_uncertainty_contributions, rm_gum_uncertainty_contributions_f32)(c.as_ptr(), c.len(), u.as_ptr(), u.len(), v.as_mut_ptr(), v.len(), out.as_mut_ptr(), d),
                                        "contribution_shares" => $pick!(rm_gum_contribution_shares, rm_gum_contribution_shares_f32)(c.as_ptr(), c.len(), u.as_ptr(), u.len(), v.as_mut_ptr(), v.len(), out.as_mut_ptr(), d),
                                        "relative_uncertainty_power_model" => $pick!(rm_gum_relative_uncertainty_power_model, rm_gum_relative_uncertainty_power_model_f32)(c.as_ptr(), c.len(), x.as_ptr(), x.len(), u.as_ptr(), u.len(), out.as_mut_ptr(), d),
                                        _ => panic!("unknown contribution {name}"),
                                    }};
                                    let mut got = vec![out[0]];
                                    if name != "relative_uncertainty_power_model" { got.extend(v); }
                                    (status, got, f[6], f[7], f[8], f[9], f[10])
                                }
                                "multivariate" => {
                                    let a: Vec<_> = f[2].split(',').collect();
                                    let entry: usize = a[0].parse().unwrap();
                                    let m: usize = a[1].parse().unwrap();
                                    let a = numbers::<F>(&a[2..].join(","));
                                    let n = int(1);
                                    let mut v = vec![-123.0; m*m];
                                    // SAFETY: input and output buffers are disjoint and sized as declared.
                                    let status = unsafe { if name == "output_covariance" {
                                        $pick!(rm_gum_output_covariance, rm_gum_output_covariance_f32)(a.as_ptr(), n, m, a[n..].as_ptr(), a.len()-n, v.as_mut_ptr(), v.len(), &raw mut flag, d)
                                    } else {
                                        assert_eq!(name, "output_correlation");
                                        $pick!(rm_gum_output_correlation, rm_gum_output_correlation_f32)(a.as_ptr(), a.len(), m, v.as_mut_ptr(), v.len(), &raw mut flag, d)
                                    }};
                                    if status == 0 { assert_eq!(flag, 0); }
                                    (status, vec![v.get(entry).copied().unwrap_or(-123.0)], f[3], f[4], f[5], f[6], f[7])
                                }
                    _ => panic!("unknown simple table {table}"),
                }
            }
            fn validation_row<'a>(f: &[&'a str], d: &mut RmGumErrorDetail) -> RowResult<'a> {
                let mut out = [-123.0; 4];
                match "validation" {
                                "validation" => {
                                    let a: Vec<_> = f[2].split(',').collect();
                                    let v = numbers::<F>(&a[..5].join(","));
                                    // SAFETY: four writable output slots and detail are disjoint.
                                    let status = unsafe { $pick!(rm_gum_gum_validation, rm_gum_gum_validation_f32)(v[0],v[1],v[2],v[3],v[4],a[5].parse().unwrap(),out.as_mut_ptr(), d) };
                                    let index = ["d_low", "d_high", "delta", "passed"].iter().position(|s| *s == f[1]).unwrap_or(0);
                                    (status, vec![out[index]], f[3], f[4], f[5], f[6], f[7])
                                }
                    _ => unreachable!(),
                }
            }
            fn inventory(counts: &BTreeMap<&str, usize>) {
                let header = numerical_exports($suffix == "_f32");
                assert_eq!(header.len(), 43);
                assert_eq!(header, numerical_exports($suffix != "_f32"));
                let base = base_fixture_functions();
                assert_eq!(counts.keys().copied().collect::<BTreeSet<_>>(), header.difference(&base).copied().collect());
            }
            #[test]
            fn additional_fixture_rows() {
                let start = std::time::Instant::now();
                let tables = [
                    ("shapes", include_str!(concat!("../../tests/data/coverage_shapes", $suffix, ".tsv"))),
                    ("region", include_str!(concat!("../../tests/data/coverage_region", $suffix, ".tsv"))),
                    ("type_b", include_str!(concat!("../../tests/data/type_b", $suffix, ".tsv"))),
                    ("type_a", include_str!(concat!("../../tests/data/type_a", $suffix, ".tsv"))),
                    ("contributions", include_str!(concat!("../../tests/data/contributions", $suffix, ".tsv"))),
                    ("multivariate", include_str!(concat!("../../tests/data/multivariate", $suffix, ".tsv"))),
                    ("validation", include_str!(concat!("../../tests/data/gum_validation", $suffix, ".tsv"))),
                    ("mc_multi", include_str!(concat!("../../tests/data/mc_multivariate", $suffix, ".tsv"))),
                    ("mc_corr", include_str!(concat!("../../tests/data/mc_correlated", $suffix, ".tsv"))),
                ];
                let mut counts = BTreeMap::new();
                for (table, data) in tables {
                    for line in data.lines().filter(|s| !s.starts_with('#') && !s.starts_with("function\t")) {
                        let columns: Vec<_> = line.split('\t').collect();
                        for case in 0..columns[1].split('|').count() {
                            let f: Vec<_> = columns.iter().map(|s| s.split('|').nth(case).unwrap_or(s)).collect();
                            let name = f[0];
                            let int = |i: usize| f[i].parse::<usize>().unwrap();
                            let mut out = [-123.0; 4];
                            let mut d = dirty();
                            let mut flag = 99;
                            let (status, got, error, o, scale, k, x) = match table {
                                "shapes" | "region" | "type_b" | "type_a" | "contributions" | "multivariate" => simple_row(table, &f, &mut d),
                                "validation" => validation_row(&f, &mut d),
                                "mc_multi" => {
                                    let (v, mut e, mut c) = (numbers::<F>(f[2]), numbers::<F>(f[3]), numbers::<F>(f[4]));
                                    let m = int(1);
                                    let mut status = 0;
                                    let mut got = Vec::new();
                                    if name == "mc_multivariate_summary" {
                                        // SAFETY: buffers are live, sized as declared and disjoint.
                                        status = unsafe { $pick!(rm_gum_mc_multivariate_summary, rm_gum_mc_multivariate_summary_f32)(v.as_ptr(),v.len(),m,e.as_mut_ptr(),e.len(),c.as_mut_ptr(),c.len(),&raw mut flag,&raw mut d) };
                                        if status == 0 { assert_eq!(flag, 0); }
                                        got.extend(&e); got.extend(&c);
                                        // Region factors below use fixture estimates and covariance.
                                        e = numbers::<F>(f[3]); c = numbers::<F>(f[4]);
                                    } else { assert_eq!(name, "mc_coverage_region_factor"); }
                                    if status == 0 {
                                        let mut work = vec![F::NAN; int(6)];
                                        for p in numbers::<F>(f[5]) {
                                            // SAFETY: every slice covers the declared length; outputs are disjoint.
                                            status = unsafe { $pick!(rm_gum_mc_coverage_region_factor, rm_gum_mc_coverage_region_factor_f32)(v.as_ptr(),v.len(),m,e.as_ptr(),e.len(),c.as_ptr(),c.len(),p,work.as_mut_ptr(),work.len(),out.as_mut_ptr(),&raw mut d) };
                                            if status != 0 { break; }
                                            got.push(out[0]);
                                        }
                                    }
                                    (status, got, f[7], f[8], f[9], f[10], f[11])
                                }
                                "mc_corr" => {
                                    let n = int(1);
                                    let a = numbers::<F>(f[2]);
                                    let (seed, field) = f[7][1..].split_once('/').unwrap();
                                    let mut rng = rng::SplitMix64::new(seed.parse().unwrap());
                                    let mut work = vec![0.0; n*n+2*n-usize::from(field=="work")];
                                    let mut values = vec![0.0; 200_000];
                                    let mut summary = RmGumMcSummary { mean: -123.0, standard_uncertainty: -123.0, symmetric_low: -123.0, symmetric_high: -123.0, shortest_low: -123.0, shortest_high: -123.0 };
                                    // SAFETY: coefficients, RNG and disjoint slices remain live through the call.
                                    let status = unsafe { $pick!(rm_gum_monte_carlo_fixed_correlated, rm_gum_monte_carlo_fixed_correlated_f32)(Some(linear),a[n+n*n..].as_ptr().cast_mut().cast(),a.as_ptr(),n,a[n..].as_ptr(),n*n,Some(random),(&raw mut rng).cast(),*a.last().unwrap(),work.as_mut_ptr(),work.len(),values.as_mut_ptr(),values.len(),&raw mut summary,&raw mut d) };
                                    let got = match field { "mean" => summary.mean, "u" => summary.standard_uncertainty, "low" => summary.symmetric_low, _ => summary.symmetric_high };
                                    (status, vec![got], f[3], f[4], f[5], f[6], "-")
                                }
                                _ => panic!("unknown table {table}"),
                            };
                            fixture_status(status, &d, error);
                            if status == 0 {
                                oracle(&got, o, scale, k, table == "mc_corr");
                                if x != "-" {
                                    // Region/shape X bounds include the oracle-to-X discrepancy (fixture contract).
                                    if table == "shapes" || table == "region" {
                                        let w: f64 = x.parse().unwrap(); let r: f64 = o.parse().unwrap();
                                        let bound = k.parse::<f64>().unwrap()*F::EPSILON.to_f64()*scale.parse::<f64>().unwrap()+(w-r).abs();
                                        assert!((got[0].to_f64()-w).abs() <= bound);
                                    } else { oracle(&got, x, scale, k, false); }
                                }
                            }
                            *counts.entry(name).or_insert(0) += 1;
                        }
                    }
                }
                inventory(&counts);
                println!("additional fixture counts {counts:?}, {:?}", start.elapsed());
            }
            #[test]
            fn model_fixture_rows() {
                let start = std::time::Instant::now();
                let data = include_str!(concat!("../../tests/fixtures/values", $suffix, ".tsv"));
                let mut counts = BTreeMap::new();
                for line in data.lines().filter(|l| !l.starts_with('#')).skip(1) {
                    let f: Vec<_> = line.split('\t').collect();
                    let name = f[0];
                    if !matches!(name, "sensitivity_coefficients" | "mixed_derivatives" | "second_order_standard_uncertainty" | "uncertainty_budget") { continue; }
                    let n: usize = f[2].parse().unwrap();
                    let a = numbers::<F>(f[3]);
                    let parts: Vec<_> = f[1].split('/').collect();
                    let mut m = models::TestModel::from_name(parts[0]);
                    let ctx = (&raw mut m).cast();
                    let mut out = [-123.0; 10];
                    let mut c = vec![-123.0; n];
                    let mut d = dirty();
                    // SAFETY: every buffer covers the stated length and is disjoint; contexts live until return.
                    let status = unsafe { match name {
                        "sensitivity_coefficients" => $pick!(rm_gum_sensitivity_coefficients, rm_gum_sensitivity_coefficients_f32)(Some(dual), ctx, a.as_ptr(), a.len(), c.as_mut_ptr(), c.len(), out.as_mut_ptr(), &raw mut d),
                        "mixed_derivatives" => $pick!(rm_gum_mixed_derivatives, rm_gum_mixed_derivatives_f32)(Some(jet), ctx, a.as_ptr(), a.len(), parts[1][1..].parse().unwrap(), parts[2][1..].parse().unwrap(), out.as_mut_ptr(), &raw mut d),
                        "second_order_standard_uncertainty" => $pick!(rm_gum_second_order_standard_uncertainty, rm_gum_second_order_standard_uncertainty_f32)(Some(jet), ctx, a.as_ptr(), n, a[n..].as_ptr(), a.len()-n, out.as_mut_ptr(), &raw mut d),
                        _ => {
                            let r = if parts[1] == "corr" { &a[3*n..a.len()-1] } else { &a[0..0] };
                            $pick!(rm_gum_uncertainty_budget, rm_gum_uncertainty_budget_f32)(Some(dual), ctx, a.as_ptr(), n, a[n..].as_ptr(), n, a[2*n..].as_ptr(), n, r.as_ptr(), r.len(), *a.last().unwrap(), c.as_mut_ptr(), c.len(), out.as_mut_ptr(), &raw mut d)
                        }
                    }};
                    fixture_status(status, &d, f[4]);
                    if status == 0 {
                        let field = *parts.last().unwrap();
                        let got = match name {
                            "sensitivity_coefficients" => if field == "y" { out[0] } else { c[field[1..].parse::<usize>().unwrap()] },
                            "mixed_derivatives" => out[["value", "d_i", "d_j", "d_ii", "d_ij", "d_jj", "d_iii", "d_iij", "d_ijj", "d_jjj"].iter().position(|s| *s == field).unwrap()],
                            "uncertainty_budget" => out[["y", "uc", "nu_eff", "k", "U"].iter().position(|s| *s == field).unwrap()],
                            _ => out[0],
                        };
                        // values.tsv: function variant n args error unit o o_dec scale k x.
                        if f[5] == "eps" { oracle(&[got], f[7], f[8], f[9], false); if f[10] != "-" { oracle(&[got], f[10], f[8], f[9], false); } }
                        else { assert!((got.to_f64()-f[7].parse::<f64>().unwrap()).abs() <= f[9].parse::<f64>().unwrap()*f[8].parse::<f64>().unwrap()); }
                    } else { assert!(out.iter().all(|x| x.to_bits() == F::from_f64(-123.0).to_bits())); }
                    *counts.entry(name).or_insert(0) += 1;
                }
                assert_eq!(counts, BTreeMap::from([
                    ("mixed_derivatives", 344), ("second_order_standard_uncertainty", 15),
                    ("sensitivity_coefficients", 109), ("uncertainty_budget", 34),
                ]));
                println!("model fixture counts {counts:?}, {:?}", start.elapsed());
            }
        }
    }
}
extra_replay!(extra_double, f64, pick64, "");
extra_replay!(extra_single, f32, pick32, "_f32");
