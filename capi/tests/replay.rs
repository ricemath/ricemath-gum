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
    fn next_u64(&mut self) -> u64 { self.next() }
}
unsafe extern "C" fn random(ctx: *mut c_void) -> u64 {
    // SAFETY: each call supplies an exclusively borrowed live SplitMix64.
    unsafe { &mut *ctx.cast::<rng::SplitMix64>() }.next()
}
trait Bits: Copy { fn bits(self) -> Vec<u64>; }
impl Bits for f64 { fn bits(self) -> Vec<u64> { vec![self.to_bits()] } }
impl Bits for f32 { fn bits(self) -> Vec<u64> { vec![u64::from(self.to_bits())] } }
impl<T: Bits> Bits for RmGumMcSummary<T> {
    fn bits(self) -> Vec<u64> {
        [self.mean, self.standard_uncertainty, self.symmetric_low, self.symmetric_high,
         self.shortest_low, self.shortest_high].into_iter().flat_map(Bits::bits).collect()
    }
}
impl<T: Bits> Bits for RmGumMcResult<T> {
    fn bits(self) -> Vec<u64> {
        let mut b = self.summary.bits();
        b.extend([self.trials, self.batches]);
        b.extend(self.numerical_tolerance.bits()); b
    }
}
fn same<T: Bits>(a: &[T], b: &[T]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(a, b)| a.bits() == b.bits())
}
fn detail(code: i32) -> RmGumErrorDetail {
    RmGumErrorDetail { code, set: 0, expected: 0, found: 0, index: 0,
        expected_value: 0.0, found_value: 0.0, field: [0; 32], reason: [0; 128] }
}
fn check<T: Bits>(expected: &Result<T, Error>, names: &[&str], error: &str, marker: T,
    mut call: impl FnMut(*mut T, *mut RmGumErrorDetail) -> (i32, bool)) -> bool {
    let (code, wanted, output) = match expected {
        Ok(v) => (0, detail(0), *v),
        Err(e) => (error_code(e, names), fault_of(e, names).detail(), marker),
    };
    let kind = match error {
        "-" => 0, "NoValue" => RM_GUM_NO_VALUE, "NoConvergence" => RM_GUM_NO_CONVERGENCE,
        s if s.starts_with("InvalidInput:") => RM_GUM_INVALID_INPUT,
        _ => panic!("unknown fixture error {error}"),
    };
    let mut dirty = RmGumErrorDetail { code: -77, set: 31, expected: 11, found: 12,
        index: 13, expected_value: 14.0, found_value: 15.0, field: [65; 32], reason: [66; 128] };
    let mut out = marker;
    let (status, buffers) = call(&raw mut out, &raw mut dirty);
    let mut ok = status == code && rm_gum_error_kind(status) == kind && buffers
        && out.bits() == output.bits() && dirty == wanted;
    if expected.is_err() {
        out = marker;
        let (status, buffers) = call(&raw mut out, ptr::null_mut());
        ok &= status == code && buffers && out.bits() == marker.bits();
    }
    ok
}
fn distributions<T: Float>(names: &str, args: &[T]) -> (Vec<Distribution<T>>, Vec<RmGumDistribution<T>>) {
    let mut offset = 0;
    let mut core = Vec::new();
    let mut c = Vec::new();
    for name in names.split('.') {
        let a = args[offset]; let b = args[offset + 1];
        let third = matches!(name, "triangular" | "student_t");
        let v = if third { args[offset + 2] } else { T::ZERO };
        let (kind, d) = match name {
            "normal" => (RM_GUM_DIST_NORMAL, Distribution::Normal { mean: a, standard_deviation: b }),
            "rectangular" => (RM_GUM_DIST_RECTANGULAR, Distribution::Rectangular { lower: a, upper: b }),
            "triangular" => (RM_GUM_DIST_TRIANGULAR, Distribution::Triangular { lower: a, mode: b, upper: v }),
            "arcsine" => (RM_GUM_DIST_ARCSINE, Distribution::Arcsine { lower: a, upper: b }),
            "student_t" => (RM_GUM_DIST_STUDENT_T, Distribution::StudentT { mean: a, scale: b, degrees_of_freedom: v }),
            _ => panic!("unknown distribution {name}"),
        };
        core.push(d); c.push(RmGumDistribution { a, b, c: v, kind });
        offset += if third { 3 } else { 2 };
    }
    (core, c)
}
macro_rules! pick64 { ($a:ident, $b:ident) => { $a }; }
macro_rules! pick32 { ($a:ident, $b:ident) => { $b }; }
macro_rules! entry {
    ($pick:ident, $core:path, $c64:ident, $c32:ident, ($($a:expr),*), ($($c:expr),*), $names:expr, $error:expr) => {{
        let expected = $core($($a),*);
        check(&expected, $names, $error, -123.0, |out, detail| {
            // SAFETY: inputs, output, and optional details are live, aligned, disjoint storage.
            (unsafe { $pick!($c64, $c32)($($c,)* out, detail) }, true)
        })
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
