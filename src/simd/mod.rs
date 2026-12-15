//! SIMD kernels of the batch functions. The scalar kernels are the reference: each lane has the
//! bits of the scalar function (no fused multiply-add, same order of operations).
//!
//! This module is the only place of the crate with `unsafe` code. It is compiled with the
//! cargo feature `simd` only.

use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "x86_64")]
pub(crate) mod x86_64;

#[cfg(target_arch = "aarch64")]
pub(crate) mod aarch64;

static FORCE_SCALAR: AtomicBool = AtomicBool::new(false);

/// Force the scalar kernel (`true`) or allow the SIMD kernel (`false`).
pub(crate) fn set_force_scalar(on: bool) {
    FORCE_SCALAR.store(on, Ordering::SeqCst);
}

/// True when the processor has AVX2 and the scalar kernel is not forced.
#[cfg(all(target_arch = "x86_64", feature = "std"))]
pub(crate) fn avx2_active() -> bool {
    !FORCE_SCALAR.load(Ordering::SeqCst) && std::is_x86_feature_detected!("avx2")
}

/// Without `std` the processor is not tested: the scalar kernel runs.
#[cfg(all(target_arch = "x86_64", not(feature = "std")))]
pub(crate) fn avx2_active() -> bool {
    false
}

/// NEON is always present on ARM64; only the scalar override is checked.
#[cfg(target_arch = "aarch64")]
pub(crate) fn neon_active() -> bool {
    !FORCE_SCALAR.load(Ordering::SeqCst)
}
