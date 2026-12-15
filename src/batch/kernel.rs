//! The scalar lane kernel: the scalar function runs on each lane, in order.
//!
//! A chunk has at most `LANES` lanes. The results of a chunk go to a buffer on the stack
//! first. Nothing is allocated.

use super::{BatchError, LANES};
use crate::error::Error;
use crate::float::Float;

/// The name of the kernel that runs the batch functions.
pub(super) const fn name() -> &'static str {
    "scalar"
}

/// Run `f` on each lane of `input`; write the results to `out`.
///
/// The lengths are equal (the caller checks). At the first lane that fails, the lanes before
/// it are written, and the error names the lane.
pub(super) fn run<T: Float>(
    input: &[T],
    out: &mut [T],
    f: fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    let mut base = 0_usize;
    for (src, dst) in input.chunks(LANES).zip(out.chunks_mut(LANES)) {
        let mut buf = [T::ZERO; LANES];
        for (i, (x, slot)) in src.iter().zip(buf.iter_mut()).enumerate() {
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
