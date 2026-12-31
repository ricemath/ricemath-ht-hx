//! Batch functions: slices in, slices out.
//!
//! A batch result has the same bits as the scalar function for that element. Each lane keeps its
//! own result, so one bad lane does not stop the others. The batch functions do not allocate.

mod kernel;

use core::fmt;

use crate::error::Error;
use crate::float::Float;

pub use kernel::batch_kernel;

/// Why a batch function did not run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchError {
    /// An input slice and the output slice do not have the same length.
    LengthMismatch {
        /// The length of the first input slice.
        expected: usize,
        /// The length of the slice that differs.
        got: usize,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LengthMismatch { expected, got } => {
                write!(f, "slice length {got} differs from {expected}")
            }
        }
    }
}

/// [`crate::lmtd::p_and_r`] for many temperature sets.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`), as in the scalar call.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers;
/// locator: missing; read: none. See `spec/batch.yaml`.
/// # Usage
/// Give four input slices and one output slice, all of the same length. Lane `i` of `out`
/// gets the result of `p_and_r(t_in[i], t_out[i], t_other_in[i], t_other_out[i])`.
/// # Errors
/// Returns [`BatchError::LengthMismatch`] when a length differs. Then `out` is not written.
/// A lane with bad input holds the [`Error`] of the scalar function.
/// # Examples
/// ```
/// use ricemath_ht_hx::batch::p_and_r_batch;
/// let mut out = [Ok([0.0_f64; 2]); 1];
/// p_and_r_batch(&[20.0], &[40.0], &[100.0], &[80.0], &mut out)?;
/// assert_eq!(out[0], Ok([0.25, 1.0]));
/// # Ok::<(), ricemath_ht_hx::batch::BatchError>(())
/// ```
/// # See also
/// - Read more: [logarithmic mean temperature difference](https://en.wikipedia.org/wiki/Logarithmic_mean_temperature_difference).
/// - [`crate::lmtd::p_and_r`]: the scalar function.
pub fn p_and_r_batch<T: Float>(
    t_in: &[T],
    t_out: &[T],
    t_other_in: &[T],
    t_other_out: &[T],
    out: &mut [Result<[T; 2], Error>],
) -> Result<(), BatchError> {
    let expected = t_in.len();
    for got in [t_out.len(), t_other_in.len(), t_other_out.len(), out.len()] {
        if got != expected {
            return Err(BatchError::LengthMismatch { expected, got });
        }
    }
    let n = kernel::MAX_LANES;
    let chunks = t_in
        .chunks(n)
        .zip(t_out.chunks(n))
        .zip(t_other_in.chunks(n))
        .zip(t_other_out.chunks(n))
        .zip(out.chunks_mut(n));
    for ((((a, b), c), d), o) in chunks {
        kernel::p_and_r_lanes(a, b, c, d, o);
    }
    Ok(())
}

#[rustfmt::skip]
#[path = "generated/batch.rs"]
mod forms;
pub use forms::*;
