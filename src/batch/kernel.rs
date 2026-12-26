//! Lane kernels of the batch functions.
//!
//! The scalar function is the definition. A kernel does the operations of the scalar code for
//! each lane, in the same order, with no fused multiply-add and no reordered sum.

use crate::error::Error;
use crate::float::Float;
use crate::lmtd::p_and_r;

/// The most lanes a kernel gets in one call.
pub(super) const MAX_LANES: usize = 64;

/// The name of the kernel in use.
/// # Usage
/// Call it to learn which lane kernel the batch functions use: `"scalar"`, `"avx2"` or `"neon"`.
/// Set `RICEMATH_HX_FORCE_SCALAR` at build time to force scalar in tests.
/// # Examples
/// ```
/// assert!(["scalar", "avx2", "neon"].contains(&ricemath_ht_hx::batch::batch_kernel()));
/// ```
/// # See also
/// - [`crate::batch::p_and_r_batch`]: a batch function.
///
/// # References
///
/// - Method: `docs/methods/batch_kernel.md#batch_kernel`.
/// - Kind: definition.
/// - Status: complete.
#[must_use]
pub fn batch_kernel() -> &'static str {
    #[cfg(feature = "simd")]
    if crate::simd::available() {
        return if cfg!(target_arch = "aarch64") {
            "neon"
        } else {
            "avx2"
        };
    }
    "scalar"
}

/// `p_and_r` for the lanes of one chunk. All five slices have the same length, at most `MAX_LANES`.
pub(super) fn p_and_r_lanes<T: Float>(
    t_in: &[T],
    t_out: &[T],
    t_other_in: &[T],
    t_other_out: &[T],
    out: &mut [Result<[T; 2], Error>],
) {
    #[cfg(not(feature = "simd"))]
    let done = 0;
    #[cfg(feature = "simd")]
    let done = crate::simd::p_and_r(t_in, t_out, t_other_in, t_other_out, out);
    let lanes = t_in
        .iter()
        .zip(t_out)
        .zip(t_other_in)
        .zip(t_other_out)
        .zip(out);
    for ((((a, b), c), d), slot) in lanes.skip(done) {
        *slot = p_and_r(*a, *b, *c, *d);
    }
}
