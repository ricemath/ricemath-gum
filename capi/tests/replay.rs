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
                let mut ok = true;
                for i in 0..=index {
                    let expected = gum::sample(&d[0], &mut rng);
                    ok &= check(&expected, &["distribution", "rng", "rng_ctx", "out"], error, -123.0, |out, detail| {
                        let mut fresh = rng::SplitMix64::new(seed);
                        let mut scratch = -123.0;
                        for _ in 0..i {
                            // SAFETY: all storage and the RNG context are live and disjoint.
                            unsafe { $pick!(rm_gum_sample, rm_gum_sample_f32)(&c[0], Some(random), (&raw mut fresh).cast(), &raw mut scratch, ptr::null_mut()) };
                        }
                        // SAFETY: all storage and the RNG context are live and disjoint.
                        (unsafe { $pick!(rm_gum_sample, rm_gum_sample_f32)(&c[0], Some(random), (&raw mut fresh).cast(), out, detail) }, true)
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
