//! Tests of the batch API: each lane has the bits or the error of the scalar function.
#![cfg(test)]

mod common;

use ricemath_gum::batch::{
    BatchError, batch_kernel, type_b_arcsine_batch, type_b_degrees_of_freedom_batch,
    type_b_rectangular_batch, type_b_triangular_batch,
};
use ricemath_gum::welch::{
    type_b_arcsine, type_b_degrees_of_freedom, type_b_rectangular, type_b_triangular,
};
use ricemath_gum::{Error, Float};

#[cfg(target_arch = "x86_64")]
fn avx2() -> bool {
    std::arch::is_x86_feature_detected!("avx2")
}

#[cfg(not(target_arch = "x86_64"))]
fn avx2() -> bool {
    false
}

type Batch<T> = fn(&[T], &mut [T]) -> Result<(), BatchError>;
type Scalar<T> = fn(T) -> Result<T, Error>;

fn inputs<T: Float>(n: usize) -> Vec<T> {
    (0..n)
        .map(|i| T::from_f64(0.001 * f64::from(u32::try_from(i).unwrap() + 1) * 1.37))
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
}

fn replay<T: Float>(name: &str, batch: Batch<T>) {
    common::replay::<T, _>(name, |_, _, a| {
        let mut out = [T::ZERO; 8];
        match batch(&[a[0]; 8], &mut out) {
            Ok(()) => Ok(out[0]),
            Err(BatchError::Lane { error, .. }) => Err(error),
            Err(e) => panic!("unexpected batch error: {e}"),
        }
    });
}

fn check_all<T: Float>() {
    replay::<T>("type_b_rectangular", type_b_rectangular_batch);
    replay::<T>("type_b_triangular", type_b_triangular_batch);
    replay::<T>("type_b_arcsine", type_b_arcsine_batch);
    replay::<T>("type_b_degrees_of_freedom", type_b_degrees_of_freedom_batch);
    for n in [0, 1, 63, 64, 65, 200] {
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

#[test]
fn lanes_equal_scalar_f64() {
    check_all::<f64>();
}

#[test]
fn lanes_equal_scalar_f32() {
    check_all::<f32>();
}

#[test]
fn bad_lane_gives_scalar_error_and_index() {
    for bad in [f64::NAN, f64::INFINITY, -1.0] {
        let mut x = inputs::<f64>(130);
        x[70] = bad;
        let mut out = vec![9.0; 130];
        let err = type_b_rectangular_batch(&x, &mut out).unwrap_err();
        let want = type_b_rectangular(bad).unwrap_err();
        assert_eq!(
            err,
            BatchError::Lane {
                index: 70,
                error: want
            }
        );
        assert_eq!(
            out[0].to_bits(),
            type_b_rectangular(x[0]).unwrap().to_bits()
        );
        assert_eq!(
            out[69].to_bits(),
            type_b_rectangular(x[69]).unwrap().to_bits()
        );
        assert_eq!(out[71].to_bits(), 9.0_f64.to_bits());
    }
}

#[test]
fn wrong_length_writes_nothing() {
    let x = inputs::<f64>(5);
    for m in [0, 4, 6] {
        let mut out = vec![7.0; m];
        let err = type_b_arcsine_batch(&x, &mut out).unwrap_err();
        assert_eq!(
            err,
            BatchError::LengthMismatch {
                input: 5,
                output: m
            }
        );
        assert!(out.iter().all(|v| v.to_bits() == 7.0_f64.to_bits()));
    }
}

#[test]
fn kernel_name() {
    let simd = cfg!(all(feature = "simd", target_arch = "x86_64")) && avx2();
    let neon = cfg!(all(feature = "simd", target_arch = "aarch64"));
    assert_eq!(
        batch_kernel(),
        if neon {
            "neon"
        } else if simd {
            "avx2"
        } else {
            "scalar"
        }
    );
}
