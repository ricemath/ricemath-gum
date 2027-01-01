//! Batch functions: slices in, slices out, with typed length errors.
//!
//! Each `<name>_batch` function gives, for each lane, the bits or the error of the scalar
//! function `<name>`. The scalar function is the definition. Lanes run in chunks of at most
//! 64 on the stack; nothing is allocated.
//!
//! Chosen functions (fixed sequence of arithmetic, no search, no `exp`, `log`, `sin`, `cos`
//! or `pow`): the three Type B standard uncertainties of bounds (a divide by a constant
//! square root) and `type_b_degrees_of_freedom` (multiply and divide). Left out: the
//! coverage and quantile functions (iteration with early stop), `normal_cdf` (mostly `erfc`
//! time) and the Monte Carlo functions (random source in the loop).

use core::fmt;

use crate::error::Error;
use crate::float::Float;
use crate::welch;

mod kernel;

/// The most lanes in one chunk.
const LANES: usize = 64;

/// Why a batch function gave no full result.
///
/// # Units
/// Lengths and lane indices are dimensionless counts.
/// # Domain
/// Lengths and indices are usize values; error construction is unchecked. `LengthMismatch`
/// is returned before any lane is written. Lane identifies the first rejected lane; earlier
/// lanes have been written and its error retains the scalar field name and reason.
/// # Examples
/// ```
/// let e = ricemath_gum::batch::BatchError::LengthMismatch { input: 2, output: 1 };
/// assert!(e.to_string().contains("length mismatch"));
/// ```
///
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// N/A: the error values hold no numbers of type `T`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// The input and the output slice have different lengths. Nothing is written.
    /// Contract: [`BatchError`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [BatchError#citation] for source, locator and read status, and
    /// [BatchError#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::batch::BatchError| matches!(record, ricemath_gum::batch::BatchError::LengthMismatch { .. });
    /// ```
    LengthMismatch {
        /// The length of the input slice.
        /// Contract: [`BatchError`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [BatchError#citation] for source, locator and read status, and
        /// [BatchError#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::batch::BatchError| { if let ricemath_gum::batch::BatchError::LengthMismatch { input, .. } = record { let _ = input; } };
        /// ```
        input: usize,
        /// The length of the output slice.
        /// Contract: [`BatchError`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [BatchError#citation] for source, locator and read status, and
        /// [BatchError#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::batch::BatchError| { if let ricemath_gum::batch::BatchError::LengthMismatch { output, .. } = record { let _ = output; } };
        /// ```
        output: usize,
    },
    /// A lane has an input that its scalar function rejects. The lanes before it are written.
    /// Contract: [`BatchError`]: units, domain and allowed nonfinite values follow the enclosing type.
    /// See [BatchError#citation] for source, locator and read status, and
    /// [BatchError#precision] for calculation policy. Reading a member does not validate or mutate it.
    /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
    /// # Examples
    /// ```
    /// let _ = |record: &ricemath_gum::batch::BatchError| matches!(record, ricemath_gum::batch::BatchError::Lane { .. });
    /// ```
    Lane {
        /// The index of the first failing lane.
        /// Contract: [`BatchError`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [BatchError#citation] for source, locator and read status, and
        /// [BatchError#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::batch::BatchError| { if let ricemath_gum::batch::BatchError::Lane { index, .. } = record { let _ = index; } };
        /// ```
        index: usize,
        /// The error of the scalar function for that lane.
        /// Contract: [`BatchError`]: units, domain and allowed nonfinite values follow the enclosing type.
        /// See [BatchError#citation] for source, locator and read status, and
        /// [BatchError#precision] for calculation policy. Reading a member does not validate or mutate it.
        /// Operations follow the enclosing trait contract; construction of public fields is unchecked.
        /// # Examples
        /// ```
        /// let _ = |record: &ricemath_gum::batch::BatchError| { if let ricemath_gum::batch::BatchError::Lane { error, .. } = record { let _ = error; } };
        /// ```
        error: Error,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { input, output } => {
                write!(f, "length mismatch: input {input}, output {output}")
            }
            Self::Lane { index, error } => write!(f, "lane {index}: {error}"),
        }
    }
}

impl core::error::Error for BatchError {}

/// The name of the kernel that runs the batch functions: `"scalar"`, or `"avx2"` with the
/// cargo feature `simd` on an x86-64 processor with AVX2 (tested at run time, with `std`),
/// or `"neon"` on ARM64 (also without `std`).
///
/// # Usage
/// Call it to see which kernel runs.
/// # Examples
/// ```
/// let k = ricemath_gum::batch::batch_kernel();
/// assert!(k == "scalar" || k == "avx2" || k == "neon");
/// ```
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// N/A: returns a name.
/// # See also
/// [`type_b_rectangular_batch`] runs on this kernel.
#[must_use]
pub fn batch_kernel() -> &'static str {
    kernel::name()
}

/// The function of a batch: it picks the lane operation of the SIMD kernels.
#[derive(Clone, Copy)]
pub(crate) enum Op {
    Rectangular,
    Triangular,
    Arcsine,
    DegreesOfFreedom,
}

/// Force the scalar kernel (`true`) or allow the SIMD kernel (`false`). A test hook; the state
/// is global to the process.
///
/// # Usage
/// Call it in a test to compare the kernels. Call it with `false` to undo it.
/// # Examples
/// ```
/// ricemath_gum::batch::force_scalar_kernel(true);
/// assert_eq!(ricemath_gum::batch::batch_kernel(), "scalar");
/// ricemath_gum::batch::force_scalar_kernel(false);
/// ```
/// # Citation
/// Source: none; this item is a design of the crate, with no published source; locator: missing;
/// read: none.
/// # Precision
/// N/A: it changes the kernel, not the bits of a result.
/// # See also
/// [`batch_kernel`] names the kernel that runs.
#[cfg(feature = "simd")]
#[doc(hidden)]
pub fn force_scalar_kernel(on: bool) {
    crate::simd::set_force_scalar(on);
}

fn apply<T: Float>(
    op: Op,
    input: &[T],
    out: &mut [T],
    f: fn(T) -> Result<T, Error>,
) -> Result<(), BatchError> {
    if input.len() != out.len() {
        return Err(BatchError::LengthMismatch {
            input: input.len(),
            output: out.len(),
        });
    }
    kernel::run(op, input, out, f)
}

/// Batch of `type_b_rectangular`: `a / sqrt(3)` for each half-width.
///
/// # Usage
/// `out` has the length of `input`. Each lane is as the scalar function.
/// # Errors
/// [`BatchError::LengthMismatch`] when the lengths differ; nothing is written.
/// [`BatchError::Lane`] with the scalar error for the first failing lane; the lanes before it
/// are written.
/// # Examples
/// ```
/// let mut o = [0.0_f64; 2];
/// ricemath_gum::batch::type_b_rectangular_batch(&[1.0, 0.0], &mut o).unwrap();
/// assert!(o[0] > 0.57 && o[0] < 0.58 && o[1] == 0.0);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/batch.yaml`.
/// # Precision
/// Each lane has the bits of the scalar function, in the caller number type `T`.
/// # See also
/// [`welch::type_b_rectangular`] is the scalar function.
pub fn type_b_rectangular_batch<T: Float>(input: &[T], out: &mut [T]) -> Result<(), BatchError> {
    apply(Op::Rectangular, input, out, welch::type_b_rectangular::<T>)
}

/// Batch of `type_b_triangular`: `a / sqrt(6)` for each half-width.
///
/// # Usage
/// `out` has the length of `input`. Each lane is as the scalar function.
/// # Errors
/// [`BatchError::LengthMismatch`] when the lengths differ; nothing is written.
/// [`BatchError::Lane`] with the scalar error for the first failing lane; the lanes before it
/// are written.
/// # Examples
/// ```
/// let mut o = [0.0_f64; 2];
/// ricemath_gum::batch::type_b_triangular_batch(&[1.0, 0.0], &mut o).unwrap();
/// assert!(o[0] > 0.40 && o[0] < 0.41 && o[1] == 0.0);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/batch.yaml`.
/// # Precision
/// Each lane has the bits of the scalar function, in the caller number type `T`.
/// # See also
/// [`welch::type_b_triangular`] is the scalar function.
pub fn type_b_triangular_batch<T: Float>(input: &[T], out: &mut [T]) -> Result<(), BatchError> {
    apply(Op::Triangular, input, out, welch::type_b_triangular::<T>)
}

/// Batch of `type_b_arcsine`: `a / sqrt(2)` for each half-width.
///
/// # Usage
/// `out` has the length of `input`. Each lane is as the scalar function.
/// # Errors
/// [`BatchError::LengthMismatch`] when the lengths differ; nothing is written.
/// [`BatchError::Lane`] with the scalar error for the first failing lane; the lanes before it
/// are written.
/// # Examples
/// ```
/// let mut o = [0.0_f64; 2];
/// ricemath_gum::batch::type_b_arcsine_batch(&[1.0, 0.0], &mut o).unwrap();
/// assert!(o[0] > 0.70 && o[0] < 0.71 && o[1] == 0.0);
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/batch.yaml`.
/// # Precision
/// Each lane has the bits of the scalar function, in the caller number type `T`.
/// # See also
/// [`welch::type_b_arcsine`] is the scalar function.
pub fn type_b_arcsine_batch<T: Float>(input: &[T], out: &mut [T]) -> Result<(), BatchError> {
    apply(Op::Arcsine, input, out, welch::type_b_arcsine::<T>)
}

/// Batch of `type_b_degrees_of_freedom`: `1 / (2 r^2)` for each relative uncertainty.
///
/// # Usage
/// `out` has the length of `input`. Each lane is as the scalar function.
/// # Errors
/// [`BatchError::LengthMismatch`] when the lengths differ; nothing is written.
/// [`BatchError::Lane`] with the scalar error for the first failing lane; the lanes before it
/// are written.
/// # Examples
/// ```
/// let mut o = [0.0_f64; 2];
/// ricemath_gum::batch::type_b_degrees_of_freedom_batch(&[0.5, 0.0], &mut o).unwrap();
/// assert!(o[0] == 2.0 && o[1].is_infinite());
/// ```
/// # Citation
/// Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in
/// `spec/batch.yaml`.
/// # Precision
/// Each lane has the bits of the scalar function, in the caller number type `T`.
/// # See also
/// [`welch::type_b_degrees_of_freedom`] is the scalar function.
pub fn type_b_degrees_of_freedom_batch<T: Float>(
    input: &[T],
    out: &mut [T],
) -> Result<(), BatchError> {
    apply(
        Op::DegreesOfFreedom,
        input,
        out,
        welch::type_b_degrees_of_freedom::<T>,
    )
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
