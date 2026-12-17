//! AVX2 kernels: 4 lanes of `f64` or 8 lanes of `f32`. Only whole vectors run here; the caller
//! runs the rest of a chunk and every lane that needs an error check with the scalar function.
//! Each lane does the operations of the scalar code in the same order (no fused multiply-add).

use core::arch::x86_64::{
    __m256, __m256d, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_mul_pd,
    _mm256_mul_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_sqrt_pd, _mm256_sqrt_ps,
    _mm256_storeu_pd, _mm256_storeu_ps,
};
use core::mem::size_of;
use core::slice::{from_raw_parts, from_raw_parts_mut};

use crate::batch::Op;
use crate::float::Float;

macro_rules! avx2_kernel {
    ($name:ident, $t:ty, $v:ty, $w:expr, $set1:ident, $sqrt:ident, $div:ident, $mul:ident,
     $load:ident, $store:ident) => {
        #[target_feature(enable = "avx2")]
        fn $name(op: Op, src: &[$t], dst: &mut [$t]) -> usize {
            let one: $v = $set1(1.0);
            let two: $v = $set1(2.0);
            let c: $v = match op {
                Op::Rectangular => $sqrt($set1(3.0)),
                Op::Triangular => $sqrt($set1(6.0)),
                Op::Arcsine => $sqrt(two),
                Op::DegreesOfFreedom => one,
            };
            let mut done = 0_usize;
            for (s, d) in src.chunks_exact($w).zip(dst.chunks_exact_mut($w)) {
                // SAFETY: `s` has `$w` elements of the vector type; an unaligned load is allowed.
                let x = unsafe { $load(s.as_ptr()) };
                let r = match op {
                    Op::DegreesOfFreedom => $div(one, $mul(two, $mul(x, x))),
                    _ => $div(x, c),
                };
                // SAFETY: `d` has `$w` elements of the vector type; an unaligned store is allowed.
                unsafe { $store(d.as_mut_ptr(), r) };
                done += $w;
            }
            done
        }
    };
}

avx2_kernel!(
    kernel_f64,
    f64,
    __m256d,
    4,
    _mm256_set1_pd,
    _mm256_sqrt_pd,
    _mm256_div_pd,
    _mm256_mul_pd,
    _mm256_loadu_pd,
    _mm256_storeu_pd
);
avx2_kernel!(
    kernel_f32,
    f32,
    __m256,
    8,
    _mm256_set1_ps,
    _mm256_sqrt_ps,
    _mm256_div_ps,
    _mm256_mul_ps,
    _mm256_loadu_ps,
    _mm256_storeu_ps
);

/// Run the whole vectors of `src` into `dst`; return the number of lanes written.
///
/// The caller checked that the processor has AVX2. `T` is `f32` or `f64`.
pub(crate) fn run<T: Float>(op: Op, src: &[T], dst: &mut [T]) -> usize {
    let n = src.len().min(dst.len());
    if size_of::<T>() == size_of::<f64>() {
        // SAFETY: `Float` is sealed and has only `f32` and `f64`; size 8 means `f64`, and `n`
        // elements are valid in `src`.
        let s = unsafe { from_raw_parts(src.as_ptr().cast::<f64>(), n) };
        // SAFETY: as above for `dst`; `dst` is borrowed mutably and not used again here.
        let d = unsafe { from_raw_parts_mut(dst.as_mut_ptr().cast::<f64>(), n) };
        // SAFETY: the caller checked AVX2 at run time.
        unsafe { kernel_f64(op, s, d) }
    } else {
        // SAFETY: the type is `f32` (see above), and `n` elements are valid in `src`.
        let s = unsafe { from_raw_parts(src.as_ptr().cast::<f32>(), n) };
        // SAFETY: as above for `dst`.
        let d = unsafe { from_raw_parts_mut(dst.as_mut_ptr().cast::<f32>(), n) };
        // SAFETY: the caller checked AVX2 at run time.
        unsafe { kernel_f32(op, s, d) }
    }
}
