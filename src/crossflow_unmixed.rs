//! The effectiveness of a crossflow exchanger with both fluids unmixed, by its exact series.
//!
//! Row `CROSSFLOW-UNMIXED-SERIES`; validated by `tests/crossflow_unmixed.rs`
//! against the relations in `spec/crossflow_unmixed.yaml`.
//!
//! Function to write (keep the signature exactly; the spec file holds the formula, the input
//! rules, the citations and the routes):
//!
//! ```text
//! pub fn crossflow_unmixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
//! ```
//!
//! Fixture rows: `tests/fixtures/values.tsv` and `values_f32.tsv`, the function of the same
//! name.
//!
//! Inputs: `ntu` (`crate::error::check_ntu`) and at most `1e6` (else
//! `Error::InvalidInput { name: "ntu", .. }`), then `cr`
//! (`crate::error::check_capacity_ratio`).
//!
//! The relation (design point C8 of `PLAN.md`), with `x = NTU`, `y = Cr * NTU` and
//! `P(n + 1, z) = Pr[X > n]` for `X ~ Poisson(z)` (the regularized lower incomplete gamma
//! function):
//!
//! ```text
//! eps = (1 / y) * sum over n >= 0 of P(n + 1, x) * P(n + 1, y)
//! ```
//!
//! Every term is positive: no cancellation. The Poisson weights are taken relative to the
//! weight at the mode, so nothing underflows at a large NTU, and the tails are sums of small
//! weights, so `P` is exact also where it is small (a small NTU).
//!
//! Method (keep the operation order: the tolerance factors of the fixture rows were measured
//! for it, `tools/oracle/mirror.py`). `EPS2 = T::EPSILON * T::EPSILON`; an integer `m` is
//! used as `T::from_f64(f64::from(m))`:
//!
//! ```text
//! ntu == 0: 0.   cr == 0: -exp_m1(-ntu).
//! y = cr * ntu
//! window(z) for z = x and z = y (no allocation; returns lo, hi, r_hi, total):
//!     m0 = floor(z) as an integer (z.to_f64() as u64)
//!     up:   r = 1, m = m0, total = 1;
//!           loop { r = r * z / (m + 1); m += 1; total = total + r; if r <= EPS2 { break } }
//!           hi = m, r_hi = r
//!     down: r = 1, m = m0;
//!           while m > 0 { r = r * m / z; m -= 1; total = total + r; if r <= EPS2 { break } }
//!           lo = m
//! (lo_x, hi_x, rx, tot_x) = window(x);  (lo_y, hi_y, ry, tot_y) = window(y)
//! top = max(hi_x, hi_y);  floor_n = min(lo_x, lo_y);  tx = 0, ty = 0, s = 0
//! for m from top down to floor_n + 1:
//!     if lo_x <= m <= hi_x { tx = tx + rx; rx = rx * m / x }
//!     if lo_y <= m <= hi_y { ty = ty + ry; ry = ry * m / y }
//!     s = s + (tx / tot_x) * (ty / tot_y)            // the term n = m - 1
//! s = s + floor_n                                     // the terms n < floor_n are 1 each
//! eps = s / y
//! ```
//!
//! The loop runs at most about `24 sqrt(NTU) + 100` times beside the windows. The result goes
//! through `crate::error::value`.

// The closed-form textbook approximation is deliberately separate from the exact series.

use crate::error::{Error, check_capacity_ratio, check_ntu, value};
use crate::float::Float;

/// Relative Poisson weights around the mode, with both ends below epsilon squared.
fn window<T: Float>(z: T) -> (u32, u32, T, T) {
    let eps2 = T::EPSILON * T::EPSILON;
    // z is finite in [0, 1e6]. Binary search its integer part using exact
    // u32-to-f64 conversions; 20 bits cover the validated domain.
    let mut mode = 0_u32;
    let mut step = 1_u32 << 19;
    while step > 0 {
        let candidate = mode + step;
        if f64::from(candidate) <= z.to_f64() {
            mode = candidate;
        }
        step /= 2;
    }
    let mut m = mode;
    let mut r = T::ONE;
    let mut total = T::ONE;
    loop {
        r = r * z / T::from_f64(f64::from(m + 1));
        m += 1;
        total = total + r;
        if r <= eps2 {
            break;
        }
    }
    let hi = m;
    let r_hi = r;
    m = mode;
    r = T::ONE;
    while m > 0 {
        r = r * T::from_f64(f64::from(m)) / z;
        m -= 1;
        total = total + r;
        if r <= eps2 {
            break;
        }
    }
    (m, hi, r_hi, total)
}

/// The effectiveness of a crossflow exchanger with both fluids unmixed.
///
/// For `x = ntu`, `y = cr * ntu`, and Poisson tails `P(n + 1, z) = Pr[X > n]`,
/// the exact series is `eps = sum(P(n + 1, x) * P(n + 1, y)) / y` over `n >= 0`.
/// Relative weights about each Poisson mode avoid exponential underflow at large NTU.
/// At `ntu = 0` the result is zero; at `cr = 0` it is `1 - exp(-ntu)`.
///
/// `ntu` must be finite and in `[0, 1e6]`. The capacity rate ratio `cr = Cmin / Cmax`
/// must be finite and in `[0, 1]`. Inputs are checked in argument order.
///
/// # Usage
///
/// Use for crossflow with neither stream mixed transversely; choose
/// [`crate::crossflow_cmax_mixed_effectiveness`] if the larger-capacity stream mixes.
/// `ntu = UA / Cmin` is finite in `[0, 1e6]`; `cr = Cmin / Cmax` is finite in
/// `[0, 1]`. Both inputs and the returned effectiveness have no unit.
/// The NTU cap keeps series indices exact even in `f32`; `f64` gives more precision.
/// Use consistent units for `UA` and capacity rates. Do not exceed the NTU cap
/// even at `cr = 0`; use [`crate::phase_change_effectiveness`] for that case.
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the effectiveness-NTU and LMTD relations of two-stream heat exchangers, as the heat
/// transfer textbooks give them; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for an input outside these ranges, and
/// [`Error::NoValue`] if the result is not finite in the float type.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_unmixed_effectiveness;
///
/// // Cr = 0: a constant-temperature stream, as in a condenser.
/// let e = crossflow_unmixed_effectiveness(2.0_f64, 0.0).unwrap();
/// let expected = 1.0 - (-2.0_f64).exp();
/// assert!((e - expected).abs() <= 128.0 * f64::EPSILON * expected);
/// ```
///
/// # See also
///
/// - [`crate::crossflow_unmixed_ntu`]: inverse relation.
/// - [`crate::crossflow_cmax_mixed_effectiveness`]: larger-capacity stream mixed.
/// - [`crate::effectiveness`]: arrangement dispatcher.
pub fn crossflow_unmixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    if ntu > T::from_f64(1e6) {
        return Err(Error::InvalidInput {
            name: "ntu",
            reason: "must be at most 1e6",
        });
    }
    check_capacity_ratio(cr)?;
    if ntu == T::ZERO {
        return value(T::ZERO);
    }
    // Cr below EPSILON (zero and subnormal included): the first term in Cr of the series is
    // -Cr NTU^2 exp(-NTU) / 2, at most about Cr / 3 relative to the Cr = 0 value, so the
    // Cr = 0 form is within one rounding there and `Cr * NTU` does not underflow (F6, D3.27).
    if cr < T::EPSILON {
        return value(-(-ntu).exp_m1());
    }
    let x = ntu;
    let y = cr * ntu;
    let (lo_x, hi_x, mut rx, tot_x) = window(x);
    let (lo_y, hi_y, mut ry, tot_y) = window(y);
    let top = hi_x.max(hi_y);
    let floor_n = lo_x.min(lo_y);
    let mut tx = T::ZERO;
    let mut ty = T::ZERO;
    let mut s = T::ZERO;
    let mut m = top;
    while m > floor_n {
        if lo_x <= m && m <= hi_x {
            tx = tx + rx;
            rx = rx * T::from_f64(f64::from(m)) / x;
        }
        if lo_y <= m && m <= hi_y {
            ty = ty + ry;
            ry = ry * T::from_f64(f64::from(m)) / y;
        }
        s = s + (tx / tot_x) * (ty / tot_y);
        m -= 1;
    }
    s = s + T::from_f64(f64::from(floor_n));
    value(s / y)
}

/// Approximate effectiveness for crossflow with both streams unmixed.
///
/// This closed-form approximation is `1 - exp((NTU^0.22 / Cr) *
/// (exp(-Cr * NTU^0.78) - 1))`. It is evaluated with logarithms and `exp_m1`;
/// the limiting value at `Cr = 0` is `1 - exp(-NTU)`. Its error versus the
/// exact series is below 0.04 over the tested domain `NTU <= 50`.
///
/// Inputs are checked in argument order: `ntu` is finite and nonnegative, then
/// `cr` is finite in `[0, 1]`.
///
/// # Usage
///
/// Use for a quick estimate when a closed form is useful. Use
/// [`crossflow_unmixed_effectiveness`] when the exact series is required.
/// The approximation differs from that series by less than 0.04 on the
/// tested grid through `ntu = 50`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
///
/// let e = crossflow_unmixed_effectiveness_approx(2.0_f64, 0.5).unwrap();
/// assert!((0.0..=1.0).contains(&e));
/// ```
///
/// f32 rule: computes in the caller's number type (`f32` or `f64`); no step goes through `f64`.
///
/// Citation: the textbook approximation for crossflow with both streams unmixed, recalled and
/// checked against the exact series; locator: missing; read: none (no source text was read).
///
/// # Errors
///
/// Returns [`Error::InvalidInput`] for invalid inputs and [`Error::NoValue`]
/// when the result is not finite.
///
/// # See also
///
/// - [`crossflow_unmixed_effectiveness`]: exact series.
pub fn crossflow_unmixed_effectiveness_approx<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    if ntu == T::ZERO {
        return value(T::ZERO);
    }
    let inner = if cr == T::ZERO {
        -ntu
    } else {
        let p22 = (T::from_f64(0.22) * ntu.ln()).exp();
        let p78 = (T::from_f64(0.78) * ntu.ln()).exp();
        p22 * (-(cr * p78)).exp_m1() / cr
    };
    value(-inner.exp_m1())
}

#[cfg(test)]
mod tests {
    use super::window;

    #[test]
    fn small_window_reaches_zero() {
        let (lo, hi, r_hi, total) = window(0.5_f64);
        assert_eq!(lo, 0);
        assert!(hi > 0);
        assert!(r_hi > 0.0 && total > 1.0);
    }

    #[test]
    fn large_window_straddles_mode_and_stays_narrow() {
        let (lo, hi, r_hi, total) = window(100.0_f64);
        assert!(lo < 100 && hi > 100);
        assert!(hi - lo < 300);
        assert!(r_hi > 0.0 && total > 1.0);
    }
}
