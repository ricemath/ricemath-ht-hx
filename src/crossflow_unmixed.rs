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
//! for it, `tools/oracle/mirror.py`). Both float types evaluate it in `f64` and round the
//! result; `EPS2 = f64::EPSILON * f64::EPSILON`; an integer `m` is used as `f64::from(m)`.
//! Where `eps` is above one half it is replaced by the complement form of `series` (no
//! cancellation, so the result is at most 1 and rises with NTU):
//!
//! ```text
//! ntu == 0: 0.   cr == 0: -exp_m1(-ntu).
//! y = cr * ntu
//! window(z) for z = x and z = y (no allocation; returns lo, hi, r_hi, total):
//!     m0 = floor(z) as an integer (z.to_f64() as u64)
//!     up:   r = 1, m = m0, total = 1;
//!           loop { r = r * z / (m + 1); m += 1; total += r; if r <= EPS2 { break } }
//!           hi = m, r_hi = r
//!     down: r = 1, m = m0;
//!           while m > 0 { r = r * m / z; m -= 1; total += r; if r <= EPS2 { break } }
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
fn window(z: f64) -> (u32, u32, f64, f64) {
    let eps2 = f64::EPSILON * f64::EPSILON;
    // z is finite in [0, 1e6]. Binary search its integer part using exact
    // u32-to-f64 conversions; 20 bits cover the validated domain.
    let mut mode = 0_u32;
    let mut step = 1_u32 << 19;
    while step > 0 {
        let candidate = mode + step;
        if f64::from(candidate) <= z {
            mode = candidate;
        }
        step /= 2;
    }
    let mut m = mode;
    let mut r = 1.0;
    let mut total = 1.0;
    loop {
        r = r * z / f64::from(m + 1);
        m += 1;
        total += r;
        if r <= eps2 {
            break;
        }
    }
    let hi = m;
    let r_hi = r;
    m = mode;
    r = 1.0;
    while m > 0 {
        r = r * f64::from(m) / z;
        m -= 1;
        total += r;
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
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crate::crossflow_unmixed_ntu`]: inverse relation.
/// - [`crate::crossflow_cmax_mixed_effectiveness`]: larger-capacity stream mixed.
/// - [`crate::effectiveness`]: arrangement dispatcher.
///
/// # References
///
/// - Method: `docs/methods/crossflow_unmixed.md#crossflow_unmixed_effectiveness`.
/// - Kind: derived.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: complete.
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
    value(T::from_f64(series(ntu.to_f64(), cr.to_f64())))
}

/// The exact series in `f64` for `ntu` in `(0, 1e6]` and `cr` in `(0, 1]`.
///
/// Both float types use this `f64` path, so the `f32` result is the rounded `f64` value
/// (design statement D4.27). Where the direct sum is above one half, the result is
/// `1 - c / y` with the complement `c = sum over n of Pr[Y > n] * Pr[X <= n]`
/// (`sum over n of Pr[Y > n]` is `y`). It is computed as `sum over j of Pr[X = j] * G(j)`
/// with `G(j) = sum over n >= j of Pr[Y > n]`: every term is positive, so the result near 1
/// is accurate, at most 1 and does not fall as NTU rises (statements D4.1, D4.2, D4.3).
/// The exact partial derivatives `[d/d ntu, d/d cr]` of [`crossflow_unmixed_effectiveness`] in
/// f64, for the uncertain forms. With `Q(m; z) = Pr[Poisson(z) >= m]` the result is
/// `S / y` with `S = sum Q(m; x) Q(m; y)`, `y = cr x`, and `dQ(m; z)/dz = pmf(m - 1; z)`: the
/// same windows as `series`, with the weight of index `m - 1` as the density.
pub(crate) fn effectiveness_gradient(ntu: f64, cr: f64) -> Result<[f64; 2], Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    if ntu > 1e6 {
        return Err(Error::InvalidInput {
            name: "ntu",
            reason: "must be at most 1e6",
        });
    }
    if ntu == 0.0 {
        return Ok([1.0, 0.0]);
    }
    let x = ntu;
    if cr < f64::EPSILON {
        let e = (-x).exp();
        return Ok([e, -x * x * e / 2.0]);
    }
    let y = cr * x;
    let (lo_x, hi_x, x_top_weight, tot_x) = window(x);
    let (lo_y, hi_y, y_top_weight, tot_y) = window(y);
    let top = hi_x.max(hi_y);
    let floor_n = lo_x.min(lo_y);
    let (mut rx, mut ry) = (x_top_weight, y_top_weight);
    let (mut tx, mut ty) = (0.0, 0.0);
    let (mut s, mut sx, mut sy) = (0.0, 0.0, 0.0);
    let mut m = top;
    while m > floor_n {
        if lo_x <= m && m <= hi_x {
            tx += rx;
            rx = rx * f64::from(m) / x;
        }
        if lo_y <= m && m <= hi_y {
            ty += ry;
            ry = ry * f64::from(m) / y;
        }
        let (qx, qy) = (tx / tot_x, ty / tot_y);
        let px = if lo_x < m && m - 1 <= hi_x {
            rx / tot_x
        } else {
            0.0
        };
        let py = if lo_y < m && m - 1 <= hi_y {
            ry / tot_y
        } else {
            0.0
        };
        s += qx * qy;
        sx += px * qy;
        sy += qx * py;
        m -= 1;
    }
    s += f64::from(floor_n);
    Ok([
        (sx + cr * sy) / y - s * cr / (y * y),
        x * sy / y - s * x / (y * y),
    ])
}

fn series(x: f64, cr: f64) -> f64 {
    let y = cr * x;
    let (lo_x, hi_x, x_top_weight, tot_x) = window(x);
    let (lo_y, hi_y, y_top_weight, tot_y) = window(y);
    let top = hi_x.max(hi_y);
    let floor_n = lo_x.min(lo_y);
    let (mut rx, mut ry) = (x_top_weight, y_top_weight);
    let mut tx = 0.0;
    let mut ty = 0.0;
    let mut s = 0.0;
    let mut m = top;
    while m > floor_n {
        if lo_x <= m && m <= hi_x {
            tx += rx;
            rx = rx * f64::from(m) / x;
        }
        if lo_y <= m && m <= hi_y {
            ty += ry;
            ry = ry * f64::from(m) / y;
        }
        s += (tx / tot_x) * (ty / tot_y);
        m -= 1;
    }
    s += f64::from(floor_n);
    let direct = s / y;
    if direct <= 0.5 {
        return direct;
    }
    // Complement: m runs from top down to lo_x; g holds G(m) before the update at m.
    let (mut rx, mut ry) = (x_top_weight, y_top_weight);
    let mut ty = 0.0;
    let mut g = 0.0;
    let mut c = 0.0;
    let mut m = top;
    loop {
        if lo_x <= m && m <= hi_x {
            c += (rx / tot_x) * g;
            rx = rx * f64::from(m) / x;
        }
        if m <= lo_x {
            break;
        }
        if lo_y <= m && m <= hi_y {
            ty += ry;
            ry = ry * f64::from(m) / y;
        }
        // Pr[Y > m - 1] is the weight at m and above; below the window of y it is 1.
        g += if m < lo_y { 1.0 } else { ty / tot_y };
        m -= 1;
    }
    1.0 - c / y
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
/// - Read more: [cross-flow heat exchanger](https://en.wikipedia.org/wiki/Heat_exchanger#Cross-flow_heat_exchanger).
/// - [`crossflow_unmixed_effectiveness`]: exact series.
///
/// # References
///
/// - Method: `docs/methods/crossflow_unmixed.md#crossflow_unmixed_effectiveness_approx`.
/// - Kind: published.
/// - Shah, R. K., Sekulic, D. P. (2003), Fundamentals of Heat Exchanger Design; locator: missing; not read by the authors of this crate.
/// - Status: gap: published formula; nobody read the source (read: none).
pub fn crossflow_unmixed_effectiveness_approx<T: Float>(ntu: T, cr: T) -> Result<T, Error> {
    check_ntu(ntu)?;
    check_capacity_ratio(cr)?;
    if ntu == T::ZERO {
        return value(T::ZERO);
    }
    // Evaluated in f64 for both float types (statement D4.27).
    let (n, c) = (ntu.to_f64(), cr.to_f64());
    let inner = if c == 0.0 {
        -n
    } else {
        let p22 = Float::exp(0.22 * Float::ln(n));
        let p78 = Float::exp(0.78 * Float::ln(n));
        p22 * Float::exp_m1(-(c * p78)) / c
    };
    value(T::from_f64(-Float::exp_m1(inner)))
}

/// The exact partial derivatives `[d/d ntu, d/d cr]` of
/// [`crossflow_unmixed_effectiveness_approx`] in f64 (for the uncertain forms). At `ntu = 0`
/// the slope in `ntu` is infinite (a power 0.22), which the caller turns into "unavailable".
pub(crate) fn approx_gradient(n: f64, c: f64) -> Result<[f64; 2], Error> {
    check_ntu(n)?;
    check_capacity_ratio(c)?;
    if n == 0.0 {
        return Ok([f64::INFINITY, 0.0]);
    }
    let a = Float::exp(0.22 * Float::ln(n));
    let p = Float::exp(0.78 * Float::ln(n));
    if c == 0.0 {
        let inner = -n;
        let w = Float::exp(inner);
        return Ok([w, -w * a * p * p / 2.0]);
    }
    let b = Float::exp_m1(-(c * p));
    let eb = Float::exp(-(c * p));
    let inner = a * b / c;
    let w = Float::exp(inner);
    let dn = (0.22 * a / n * b + a * eb * (-c * 0.78 * p / n)) / c;
    let dc = a * (-p * eb * c - b) / (c * c);
    Ok([-w * dn, -w * dc])
}

#[rustfmt::skip]
#[path = "generated/crossflow_unmixed.rs"]
mod forms;
pub use forms::*;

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

    /// The top weight of the window is below epsilon squared (the contract of `window`),
    /// not only below epsilon.
    #[test]
    fn top_weight_is_below_epsilon_squared() {
        let eps2 = f64::EPSILON * f64::EPSILON;
        for z in [0.5_f64, 1.0, 3.0, 10.0, 100.5, 1e4] {
            let (_, _, r_hi, _) = window(z);
            assert!(r_hi > 0.0 && r_hi <= eps2, "z {z}: {r_hi:e}");
        }
    }
}
