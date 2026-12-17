//! The scalar lane kernel: the scalar function runs on each lane, in order.
//!
//! A chunk has at most `LANES` lanes. The results of a chunk go to a buffer on the stack
//! first. Nothing is allocated.

use super::{BatchError, LANES, Op};
use crate::error::Error;
use crate::float::Float;

/// The name of the kernel that runs the batch functions.
pub(super) fn name() -> &'static str {
    if !active() {
        "scalar"
    } else if cfg!(target_arch = "aarch64") {
        "neon"
    } else {
        "avx2"
    }
}

#[cfg(all(feature = "simd", target_arch = "x86_64"))]
fn active() -> bool {
    crate::simd::avx2_active()
}

#[cfg(not(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64"))))]
const fn active() -> bool {
    false
}

#[cfg(all(feature = "simd", target_arch = "aarch64"))]
fn active() -> bool {
    crate::simd::neon_active()
}

#[cfg(all(feature = "simd", target_arch = "aarch64"))]
fn vector<T: Float>(op: Op, src: &[T], buf: &mut [T]) -> usize {
    if active() {
        crate::simd::aarch64::run(op, src, buf)
    } else {
        0
    }
}

/// Run the whole vectors of a chunk with the SIMD kernel; return the lanes written (0 when the
/// scalar kernel runs).
#[cfg(all(feature = "simd", target_arch = "x86_64"))]
fn vector<T: Float>(op: Op, src: &[T], buf: &mut [T]) -> usize {
    if active() {
        crate::simd::x86_64::run(op, src, buf)
    } else {
        0
    }
}

#[cfg(not(all(feature = "simd", any(target_arch = "x86_64", target_arch = "aarch64"))))]
const fn vector<T: Float>(_op: Op, _src: &[T], _buf: &mut [T]) -> usize {
    0
}

/// Run `f` on each lane of `input`; write the results to `out`.
///
/// The lengths are equal (the caller checks). At the first lane that fails, the lanes before
/// it are written, and the error names the lane.
///
/// A lane that the SIMD kernel wrote is kept only when its input is finite and above 0 and its
/// result is finite; the scalar function runs on every other lane (error, zero, tail).
pub(super) fn run<T: Float>(
    op: Op,
    input: &[T],
    out: &mut [T],
    f: fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    let mut base = 0_usize;
    for (src, dst) in input.chunks(LANES).zip(out.chunks_mut(LANES)) {
        let mut buf = [T::ZERO; LANES];
        let done = vector(op, src, &mut buf);
        for (i, (x, slot)) in src.iter().zip(buf.iter_mut()).enumerate() {
            if i < done && *x > T::ZERO && x.is_finite() && slot.is_finite() {
                continue;
            }
            match f(*x) {
                Ok(v) => *slot = v,
                Err(error) => {
                    for (d, b) in dst.iter_mut().zip(buf.iter()).take(i) {
                        *d = *b;
                    }
                    return Err(BatchError::Lane {
                        index: base + i,
                        error,
                    });
                }
            }
        }
        for (d, b) in dst.iter_mut().zip(buf.iter()) {
            *d = *b;
        }
        base += src.len();
    }
    Ok(())
}
