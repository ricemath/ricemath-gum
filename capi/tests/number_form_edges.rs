//! Exact results and errors preserve caller-owned C outputs.
#![cfg(test)]
use ricemath_gum_capi::*;

#[test]
fn exact_large_integer_and_output_range() {
    let mut out = RmRatio { num: 7, den: 3 };
    // SAFETY: the output is exclusively borrowed, and the optional detail is null.
    {
        assert_eq!(
            // SAFETY: all outputs are live, writable and disjoint.
            unsafe {
                rm_gum_z_score_i64(
                    9_007_199_254_740_993,
                    0,
                    1,
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert_eq!(
            out,
            RmRatio {
                num: 9_007_199_254_740_993,
                den: 1
            }
        );
        let before = out;
        assert_ne!(
            // SAFETY: all outputs are live, writable and disjoint.
            unsafe {
                rm_gum_z_score_ratio(
                    RmRatio {
                        num: i64::MAX,
                        den: 1,
                    },
                    RmRatio { num: -1, den: 1 },
                    RmRatio { num: 1, den: 1 },
                    &raw mut out,
                    core::ptr::null_mut(),
                )
            },
            0
        );
        assert_eq!(out, before);
        assert_ne!(
            // SAFETY: all outputs are live, writable and disjoint.
            unsafe { rm_gum_z_score_i64(1, 0, 1, core::ptr::null_mut(), core::ptr::null_mut()) },
            0
        );
    }
}

#[test]
fn finite_single_precision_overflow_is_an_error() {
    let mut out = 17.0_f32;
    // SAFETY: the output is exclusively borrowed, and the optional detail is null.
    let code =
        // SAFETY: all outputs are live, writable and disjoint.
        unsafe { rm_gum_guard_band_simple_f32(f32::MAX, 2.0, &raw mut out, core::ptr::null_mut()) };
    assert_ne!(code, 0);
    assert_eq!(out.to_bits(), 17.0_f32.to_bits());
}
