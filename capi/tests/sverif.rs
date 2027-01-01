//! Independent-check regression for the C boundary's Welch result in both precisions.
#![cfg(test)]

use ricemath_gum_capi::{
    rm_gum_effective_degrees_of_freedom, rm_gum_effective_degrees_of_freedom_f32,
};

#[test]
fn subnormal_degrees_cross_c_boundary() {
    let nu = f64::from_bits(1);
    let mut out = f64::NAN;
    // SAFETY: all pointers refer to live, aligned, disjoint values for the stated lengths.
    let status = unsafe {
        rm_gum_effective_degrees_of_freedom(
            &1.0,
            1,
            &1.0,
            1,
            &raw const nu,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out.to_bits(), nu.to_bits());
    let nu = f32::from_bits(1);
    let mut out = f32::NAN;
    // SAFETY: all pointers refer to live, aligned, disjoint values for the stated lengths.
    let status = unsafe {
        rm_gum_effective_degrees_of_freedom_f32(
            &1.0,
            1,
            &1.0,
            1,
            &raw const nu,
            1,
            &raw mut out,
            core::ptr::null_mut(),
        )
    };
    assert_eq!(status, 0);
    assert_eq!(out.to_bits(), nu.to_bits());
}
