//! The float trait of the crate: the operations that the relations need, for `f32` and `f64`.
//!
//! Design point C1 (`PLAN.md`): the trait is sealed, so only `f32` and `f64` implement it.
//! Every function that is not exact in IEEE 754 arithmetic goes through the crate `libm`, so
//! a function gives the same bits on every platform.

use core::fmt::{Debug, Display};
use core::ops::{Add, Div, Mul, Neg, Sub};

pub(crate) mod private {
    pub trait Sealed {}
    impl Sealed for f32 {}
    impl Sealed for f64 {}
}

/// A binary floating-point type that the functions accept: `f32` or `f64`.
///
/// The trait is sealed: other crates cannot implement it.
pub trait Float:
    Copy
    + Debug
    + Display
    + PartialOrd
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Neg<Output = Self>
    + private::Sealed
{
    /// 0.
    const ZERO: Self;
    /// 1.
    const ONE: Self;
    /// 2.
    const TWO: Self;
    /// 1/2.
    const HALF: Self;
    /// The circle constant pi.
    const PI: Self;
    /// A quiet NaN.
    const NAN: Self;
    /// The machine epsilon (the distance from 1 to the next larger value).
    const EPSILON: Self;
    /// The largest finite value.
    const MAX: Self;
    /// The smallest positive normal value.
    const MIN_POSITIVE: Self;
    /// The number of significand bits, the hidden bit included (24 or 53).
    const MANTISSA_DIGITS: u32;

    /// The value nearest to `v`.
    #[must_use]
    fn from_f64(v: f64) -> Self;
    /// The value as `f64` (exact).
    fn to_f64(self) -> f64;
    /// The absolute value.
    #[must_use]
    fn abs(self) -> Self;
    /// The smaller of two values (`other` when `self` is NaN).
    #[must_use]
    fn min(self, other: Self) -> Self;
    /// The larger of two values (`other` when `self` is NaN).
    #[must_use]
    fn max(self, other: Self) -> Self;
    /// The square root (libm).
    #[must_use]
    fn sqrt(self) -> Self;
    /// `e` raised to the power `self` (libm).
    #[must_use]
    fn exp(self) -> Self;
    /// `exp(self) - 1`, exact also for small `self` (libm).
    #[must_use]
    fn exp_m1(self) -> Self;
    /// The natural logarithm (libm).
    #[must_use]
    fn ln(self) -> Self;
    /// `ln(1 + self)`, exact also for small `self` (libm).
    #[must_use]
    fn ln_1p(self) -> Self;
    /// True for NaN.
    fn is_nan(self) -> bool;
    /// True when the value is neither infinite nor NaN.
    fn is_finite(self) -> bool;
}

// IEEE binary64 to binary32, round to nearest with ties to even. Integer rounding
// makes the intentional narrowing explicit, including subnormals and overflow.
fn narrow_f64(value: f64) -> f32 {
    let bits = value.to_bits();
    let sign = if bits >> 63 == 0 { 0 } else { 1_u32 << 31 };
    let exponent = (bits >> 52) & 0x7ff;
    let fraction = bits & ((1_u64 << 52) - 1);
    let magnitude = match exponent {
        0x7ff => {
            if fraction == 0 {
                0x7f80_0000
            } else {
                0x7fc0_0000 | (fraction >> 29)
            }
        }
        1151.. => 0x7f80_0000,
        897..=1150 => ((exponent - 897) << 23) + round_shift((1_u64 << 52) | fraction, 29),
        873..=896 => round_shift((1_u64 << 52) | fraction, 926 - exponent),
        _ => 0,
    };
    // All branches produce at most 31 bits (infinity on rounded overflow).
    let magnitude = u32::try_from(magnitude).unwrap_or(0x7f80_0000);
    f32::from_bits(sign | magnitude)
}

fn round_shift(value: u64, shift: u64) -> u64 {
    let whole = value >> shift;
    let remainder = value & ((1_u64 << shift) - 1);
    let halfway = 1_u64 << (shift - 1);
    whole + u64::from(remainder > halfway || (remainder == halfway && whole & 1 != 0))
}

macro_rules! impl_float {
    ($t:ty, $bits:ty, $consts:ident, $from:expr, $sqrt:path, $exp:path, $expm1:path, $ln:path, $ln1p:path) => {
        impl Float for $t {
            const ZERO: Self = 0.0;
            const ONE: Self = 1.0;
            const TWO: Self = 2.0;
            const HALF: Self = 0.5;
            const PI: Self = core::$consts::consts::PI;
            const NAN: Self = <$t>::NAN;
            const EPSILON: Self = <$t>::EPSILON;
            const MAX: Self = <$t>::MAX;
            const MIN_POSITIVE: Self = <$t>::MIN_POSITIVE;
            const MANTISSA_DIGITS: u32 = <$t>::MANTISSA_DIGITS;

            #[inline]
            fn from_f64(v: f64) -> Self {
                ($from)(v)
            }
            #[inline]
            fn to_f64(self) -> f64 {
                f64::from(self)
            }
            #[inline]
            fn abs(self) -> Self {
                <$t>::from_bits(self.to_bits() & !(1 << (<$bits>::BITS - 1)))
            }
            #[inline]
            fn min(self, other: Self) -> Self {
                if self < other { self } else { other }
            }
            #[inline]
            fn max(self, other: Self) -> Self {
                if self > other { self } else { other }
            }
            #[inline]
            fn sqrt(self) -> Self {
                $sqrt(self)
            }
            #[inline]
            fn exp(self) -> Self {
                $exp(self)
            }
            #[inline]
            fn exp_m1(self) -> Self {
                $expm1(self)
            }
            #[inline]
            fn ln(self) -> Self {
                $ln(self)
            }
            #[inline]
            fn ln_1p(self) -> Self {
                $ln1p(self)
            }
            #[inline]
            fn is_nan(self) -> bool {
                <$t>::is_nan(self)
            }
            #[inline]
            fn is_finite(self) -> bool {
                <$t>::is_finite(self)
            }
        }
    };
}

impl_float!(
    f32,
    u32,
    f32,
    narrow_f64,
    libm::sqrtf,
    libm::expf,
    libm::expm1f,
    libm::logf,
    libm::log1pf
);
impl_float!(
    f64,
    u64,
    f64,
    core::convert::identity,
    libm::sqrt,
    libm::exp,
    libm::expm1,
    libm::log,
    libm::log1p
);

#[cfg(test)]
mod tests {
    use super::Float;

    /// A NaN keeps the top 23 bits of its payload; a low payload bit is dropped, not moved up.
    #[test]
    fn narrowing_a_nan_keeps_the_high_payload_only() {
        let low = super::narrow_f64(f64::from_bits(0x7ff0_0000_0000_0008));
        assert_eq!(low.to_bits(), 0x7fc0_0000);
        let high = super::narrow_f64(f64::from_bits(0xfff0_0000_2000_0000));
        assert_eq!(high.to_bits(), 0xffc0_0001);
    }

    /// A quiet NaN keeps its quiet bit: the payload is merged with `|`, not toggled with `^`.
    #[test]
    fn narrowing_a_quiet_nan_stays_quiet() {
        let quiet = super::narrow_f64(f64::from_bits(0x7ff8_0000_0000_0000));
        assert_eq!(quiet.to_bits(), 0x7fc0_0000);
        let payload = super::narrow_f64(f64::from_bits(0x7ff8_0000_2000_0000));
        assert_eq!(payload.to_bits(), 0x7fc0_0001);
    }

    #[test]
    fn libm_functions_are_used() {
        assert_eq!(Float::sqrt(4.0_f64), 2.0);
        assert_eq!(Float::sqrt(9.0_f32), 3.0);
        assert_eq!(Float::ln(1.0_f64), 0.0);
        assert_eq!(Float::exp(0.0_f32), 1.0);
        assert_eq!(Float::exp_m1(0.0_f64), 0.0);
        assert_eq!(Float::ln_1p(0.0_f64), 0.0);
        assert_eq!(Float::abs(-0.0_f64).to_bits(), 0);
        assert_eq!(Float::abs(-2.5_f32), 2.5);
    }

    #[test]
    fn narrowing_rounds_ties_subnormals_and_overflow() {
        for (input, expected) in [
            (0.0, 0_u32),
            (-0.0, 1 << 31),
            (1.0 + f64::from(f32::EPSILON) * 0.5, 1.0_f32.to_bits()),
            (1.0 + f64::from(f32::EPSILON) * 1.5, 1.0_f32.to_bits() + 2),
            (f64::from(f32::from_bits(1)) * 0.5, 0),
            (f64::from(f32::from_bits(1)) * 1.5, 2),
            (f64::from(f32::MIN_POSITIVE), f32::MIN_POSITIVE.to_bits()),
            (f64::from(f32::MAX), f32::MAX.to_bits()),
            (f64::MAX, f32::INFINITY.to_bits()),
            (f64::NEG_INFINITY, f32::NEG_INFINITY.to_bits()),
        ] {
            assert_eq!(super::narrow_f64(input).to_bits(), expected);
        }
        assert!(super::narrow_f64(f64::NAN).is_nan());
    }

    #[test]
    fn narrowing_preserves_binary32_values_and_rounds_adjacent_midpoints() {
        for exponent in 0_u32..255 {
            for fraction in [0, 1, 2, 0x3f_ffff, 0x7f_fffe] {
                let bits = (exponent << 23) | fraction;
                let left = f64::from(f32::from_bits(bits));
                let right = f64::from(f32::from_bits(bits + 1));
                let midpoint = left + (right - left) * 0.5;
                let tie = bits + (bits & 1);
                for (input, expected) in [
                    (left, bits),
                    (right, bits + 1),
                    (f64::from_bits(midpoint.to_bits() - 1), bits),
                    (midpoint, tie),
                    (f64::from_bits(midpoint.to_bits() + 1), bits + 1),
                ] {
                    for sign in [0_u32, 1 << 31] {
                        let input = if sign == 0 { input } else { -input };
                        assert_eq!(super::narrow_f64(input).to_bits(), expected | sign);
                    }
                }
            }
        }
    }

    #[test]
    fn conversions_constants_and_flags() {
        assert_eq!(<f32 as Float>::from_f64(0.1), 0.1_f32);
        assert_eq!(Float::to_f64(0.5_f32), 0.5);
        assert!(Float::is_nan(f64::NAN));
        assert!(Float::is_nan(<f32 as Float>::NAN));
        assert!(!Float::is_finite(f32::INFINITY));
        assert_eq!(<f64 as Float>::MANTISSA_DIGITS, 53);
        assert_eq!(<f32 as Float>::MANTISSA_DIGITS, 24);
        assert_eq!(
            (<f64 as Float>::TWO * <f64 as Float>::HALF).to_bits(),
            1.0_f64.to_bits()
        );
        assert_eq!(
            (<f64 as Float>::PI).to_bits(),
            (core::f64::consts::PI).to_bits()
        );
        assert_eq!((<f32 as Float>::MAX).to_bits(), (f32::MAX).to_bits());
        assert_eq!(
            (<f64 as Float>::MIN_POSITIVE).to_bits(),
            (f64::MIN_POSITIVE).to_bits()
        );
        assert_eq!(Float::min(1.0_f64, 2.0), 1.0);
        assert_eq!(Float::max(1.0_f32, 2.0), 2.0);
    }
}
