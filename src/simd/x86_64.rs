//! AVX2 arithmetic with the scalar subtraction and division order.

use crate::{Error, Float};
use core::arch::x86_64::{
    _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

// Packing uses exact conversions for the sealed Float types. Each operation stays in
// the caller's precision. No multiplication, fused operation or sum is used.
macro_rules! kernel {
    ($name:ident, $ty:ty, $n:expr, $load:ident, $sub:ident, $div:ident, $store:ident) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(
            a: &[T],
            b: &[T],
            c: &[T],
            d: &[T],
            out: &mut [Result<[T; 2], Error>],
        ) -> usize {
            let mut done = 0;
            let chunks = a
                .chunks_exact($n)
                .zip(b.chunks_exact($n))
                .zip(c.chunks_exact($n))
                .zip(d.chunks_exact($n))
                .zip(out.chunks_exact_mut($n));
            for ((((a, b), c), d), out) in chunks {
                let pack = |s: &[T]| {
                    core::array::from_fn::<_, $n, _>(|i| {
                        <$ty as Float>::from_f64(s.get(i).copied().unwrap_or(T::ZERO).to_f64())
                    })
                };
                let (aa, bb, cc, dd) = (pack(a), pack(b), pack(c), pack(d));
                // SAFETY: each local array contains exactly one full vector of elements.
                let av = unsafe { $load(aa.as_ptr()) };
                // SAFETY: bb has one full vector of elements; unaligned loads are allowed.
                let bv = unsafe { $load(bb.as_ptr()) };
                // SAFETY: cc has one full vector of elements; unaligned loads are allowed.
                let cv = unsafe { $load(cc.as_ptr()) };
                // SAFETY: dd has one full vector of elements; unaligned loads are allowed.
                let dv = unsafe { $load(dd.as_ptr()) };
                let change = $sub(bv, av);
                let inlet = $sub(cv, av);
                let other = $sub(cv, dv);
                let p = $div(change, inlet);
                let r = $div(other, change);
                let mut values = [[<$ty as Float>::ZERO; $n]; 5];
                for (slot, vector) in values.iter_mut().zip([change, inlet, other, p, r]) {
                    // SAFETY: slot has space for exactly one full vector.
                    unsafe { $store(slot.as_mut_ptr(), vector) };
                }
                for (i, slot) in out.iter_mut().enumerate() {
                    let get = |s: &[T]| s.get(i).copied().unwrap_or(T::ZERO);
                    let v = values.map(|s| T::from_f64(s.get(i).copied().unwrap_or(0.0).to_f64()));
                    let [_, _, _, p, r] = v;
                    *slot = if [get(a), get(b), get(c), get(d)]
                        .iter()
                        .all(|x| x.is_finite())
                        && v.iter().all(|x| x.is_finite())
                        && p >= T::ZERO
                        && p <= T::ONE
                        && r >= T::ZERO
                    {
                        Ok([p, r])
                    } else {
                        crate::lmtd::p_and_r(get(a), get(b), get(c), get(d))
                    };
                }
                done += $n;
            }
            done
        }
    };
}
kernel!(
    f64_lanes,
    f64,
    4,
    _mm256_loadu_pd,
    _mm256_sub_pd,
    _mm256_div_pd,
    _mm256_storeu_pd
);
kernel!(
    f32_lanes,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_sub_ps,
    _mm256_div_ps,
    _mm256_storeu_ps
);

#[target_feature(enable = "avx2")]
pub(super) unsafe fn p_and_r<T: Float>(
    a: &[T],
    b: &[T],
    c: &[T],
    d: &[T],
    out: &mut [Result<[T; 2], Error>],
) -> usize {
    if T::MANTISSA_DIGITS == 24 {
        // SAFETY: the caller checked AVX2; Float is sealed to f32 and f64.
        unsafe { f32_lanes(a, b, c, d, out) }
    } else {
        // SAFETY: the caller checked AVX2; Float is sealed to f32 and f64.
        unsafe { f64_lanes(a, b, c, d, out) }
    }
}
