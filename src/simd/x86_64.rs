//! AVX2 arithmetic with the scalar subtraction and division order.

use crate::{Error, Float};
use core::arch::x86_64::{
    _CMP_GE_OQ, _CMP_LE_OQ, _mm256_and_pd, _mm256_and_ps, _mm256_andnot_pd, _mm256_andnot_ps,
    _mm256_cmp_pd, _mm256_cmp_ps, _mm256_div_pd, _mm256_div_ps, _mm256_loadu_pd, _mm256_loadu_ps,
    _mm256_movemask_pd, _mm256_movemask_ps, _mm256_set1_pd, _mm256_set1_ps, _mm256_storeu_pd,
    _mm256_storeu_ps, _mm256_sub_pd, _mm256_sub_ps,
};

// One kernel for each type. The slices load straight into vectors. One vector compare and
// a mask check a whole group. A group with an invalid lane uses the scalar function.
// Each operation stays in the caller's precision. No fused operation or sum is used.
// A non-finite input gives a non-finite difference, so the checks of the differences,
// P and R cover the inputs.
macro_rules! kernel {
    ($name:ident, $ty:ty, $n:expr, $load:ident, $sub:ident, $div:ident, $store:ident,
     $set1:ident, $andnot:ident, $cmp:ident, $and:ident, $movemask:ident, $le:expr, $ge:expr) => {
        #[target_feature(enable = "avx2")]
        unsafe fn $name<T: Float>(
            a: &[T],
            b: &[T],
            c: &[T],
            d: &[T],
            out: &mut [Result<[T; 2], Error>],
        ) -> usize {
            let mut done = 0;
            let zero = $set1(<$ty>::from(0_u8));
            let one = $set1(<$ty>::from(1_u8));
            let sign = $set1(-<$ty>::from(0_u8));
            let max = $set1(<$ty>::MAX);
            let all = (1_i32 << $n) - 1;
            let chunks = a
                .chunks_exact($n)
                .zip(b.chunks_exact($n))
                .zip(c.chunks_exact($n))
                .zip(d.chunks_exact($n))
                .zip(out.chunks_exact_mut($n));
            for ((((a, b), c), d), out) in chunks {
                // SAFETY: T is the type of this kernel (the caller checked the mantissa
                // width of the sealed Float), and each chunk holds exactly one full vector.
                let (av, bv, cv, dv) = unsafe {
                    (
                        $load(a.as_ptr().cast::<$ty>()),
                        $load(b.as_ptr().cast::<$ty>()),
                        $load(c.as_ptr().cast::<$ty>()),
                        $load(d.as_ptr().cast::<$ty>()),
                    )
                };
                let change = $sub(bv, av);
                let inlet = $sub(cv, av);
                let other = $sub(cv, dv);
                let p = $div(change, inlet);
                let r = $div(other, change);
                let finite = |x| $cmp::<$le>($andnot(sign, x), max);
                let mut ok = $and(finite(change), finite(inlet));
                ok = $and(ok, $and(finite(other), $and(finite(p), finite(r))));
                ok = $and(ok, $and($cmp::<$ge>(p, zero), $cmp::<$le>(p, one)));
                ok = $and(ok, $cmp::<$ge>(r, zero));
                if $movemask(ok) == all {
                    let mut pv = [<$ty>::from(0_u8); $n];
                    let mut rv = [<$ty>::from(0_u8); $n];
                    // SAFETY: each array holds exactly one full vector.
                    unsafe {
                        $store(pv.as_mut_ptr(), p);
                        $store(rv.as_mut_ptr(), r);
                    }
                    for ((slot, p), r) in out.iter_mut().zip(pv).zip(rv) {
                        // SAFETY: T is the type of this kernel, so T and the vector element type
                        // have the same size and the same bit pattern for each value.
                        *slot = Ok(unsafe {
                            [
                                core::mem::transmute_copy::<$ty, T>(&p),
                                core::mem::transmute_copy::<$ty, T>(&r),
                            ]
                        });
                    }
                } else {
                    let lanes = a.iter().zip(b).zip(c).zip(d).zip(out.iter_mut());
                    for ((((a, b), c), d), slot) in lanes {
                        *slot = crate::lmtd::p_and_r(*a, *b, *c, *d);
                    }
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
    _mm256_storeu_pd,
    _mm256_set1_pd,
    _mm256_andnot_pd,
    _mm256_cmp_pd,
    _mm256_and_pd,
    _mm256_movemask_pd,
    _CMP_LE_OQ,
    _CMP_GE_OQ
);
kernel!(
    f32_lanes,
    f32,
    8,
    _mm256_loadu_ps,
    _mm256_sub_ps,
    _mm256_div_ps,
    _mm256_storeu_ps,
    _mm256_set1_ps,
    _mm256_andnot_ps,
    _mm256_cmp_ps,
    _mm256_and_ps,
    _mm256_movemask_ps,
    _CMP_LE_OQ,
    _CMP_GE_OQ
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
