//! Tests of the SIMD kernel of the batch functions: equal bits with the scalar kernel.
#![cfg(all(test, feature = "simd"))]

mod common;

use ricemath_gum::batch::{
    BatchError, batch_kernel, force_scalar_kernel, type_b_arcsine_batch,
    type_b_degrees_of_freedom_batch, type_b_rectangular_batch, type_b_triangular_batch,
};
use ricemath_gum::welch::{
    type_b_arcsine, type_b_degrees_of_freedom, type_b_rectangular, type_b_triangular,
};
use ricemath_gum::{Error, Float};

type Batch<T> = fn(&[T], &mut [T]) -> Result<(), BatchError>;
type Scalar<T> = fn(T) -> Result<T, Error>;

fn inputs<T: Float>(n: usize) -> Vec<T> {
    let mut s = 0x9E37_79B9_7F4A_7C15_u64;
    (0..n)
        .map(|i| {
            s = s
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            let e = i32::try_from(s >> 60).unwrap() - 8;
            let m = f64::from(u32::try_from((s >> 40) & 0xF_FFFF).unwrap()) / 1.0e6 + 0.01;
            // Every seventh lane is zero: the scalar function gives its own result.
            T::from_f64(if i % 7 == 3 { 0.0 } else { m * 2.0_f64.powi(e) })
        })
        .collect()
}

fn check<T: Float>(batch: Batch<T>, scalar: Scalar<T>, n: usize) {
    let x = inputs::<T>(n);
    let mut out = vec![T::ZERO; n];
    batch(&x, &mut out).unwrap();
    for (xi, oi) in x.iter().zip(&out) {
        assert_eq!(
            scalar(*xi).unwrap().to_f64().to_bits(),
            oi.to_f64().to_bits()
        );
    }
    if n > 12 {
        let mut bad = x.clone();
        bad[11] = T::from_f64(f64::NAN);
        let err = batch(&bad, &mut out).unwrap_err();
        let want = scalar(bad[11]).unwrap_err();
        assert_eq!(
            err,
            BatchError::Lane {
                index: 11,
                error: want
            }
        );
    }
}

fn check_all<T: Float>() {
    for n in [0, 1, 3, 4, 5, 8, 9, 63, 64, 65, 200] {
        check::<T>(type_b_rectangular_batch, type_b_rectangular, n);
        check::<T>(type_b_triangular_batch, type_b_triangular, n);
        check::<T>(type_b_arcsine_batch, type_b_arcsine, n);
        check::<T>(
            type_b_degrees_of_freedom_batch,
            type_b_degrees_of_freedom,
            n,
        );
    }
}

fn expected_kernel() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    if std::arch::is_x86_feature_detected!("avx2") {
        return "avx2";
    }
    if cfg!(target_arch = "aarch64") { "neon" } else { "scalar" }
}

// One test: the force flag is global to the process.
#[test]
fn both_kernels_have_the_bits_of_the_scalar_function() {
    force_scalar_kernel(false);
    assert_eq!(batch_kernel(), expected_kernel());
    check_all::<f64>();
    check_all::<f32>();
    force_scalar_kernel(true);
    assert_eq!(batch_kernel(), "scalar");
    check_all::<f64>();
    check_all::<f32>();
    force_scalar_kernel(false);
}
