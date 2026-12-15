//! Optional lane kernels. Scalar calls define all results.

#[cfg(target_arch = "x86_64")]
mod x86_64;

pub(crate) fn available() -> bool {
    #[cfg(all(feature = "std", target_arch = "x86_64"))]
    {
        std::is_x86_feature_detected!("avx2")
            && std::env::var_os("RICEMATH_HX_FORCE_SCALAR").is_none()
    }
    #[cfg(not(all(feature = "std", target_arch = "x86_64")))]
    {
        false
    }
}

pub(crate) fn p_and_r<T: crate::Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    d: &[T],
    out: &mut [Result<[T; 2], crate::Error>],
) -> usize {
    if available() {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: available checks AVX2 and OS support; the caller passes equal lengths.
        return unsafe { x86_64::p_and_r(a, b, c, d, out) };
    }
    0
}
