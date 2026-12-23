//! The `_u` and `_propagate` forms of part 3: the shell-and-tube relations, the flow relations,
//! and the rating functions.
//!
//! Each `_u` function takes one [`Measured`] for each real input, in the order of the plain
//! function. An arrangement, a shell count or a unit count stays plain. Each `_propagate`
//! function takes arrays of values and standard deviations, an optional correlation matrix, and
//! also returns the full gradient. The derivatives are exact: the plain formula on forward-mode
//! numbers, with the removable points (`cr = 1`, `ntu = 0`, `effectiveness = 0`) written as their
//! limits, so that no branch of a plain function loses a derivative.
//!
//! Seam: where the heat capacity rates are equal (`c_hot = c_cold`) the smaller one changes, so
//! `cr = cmin / cmax` has a kink. The result is continuous there (step 0), the two sides have
//! different slopes. The functions that use it calculate the standard deviation with the full
//! gradient of each side, give the larger one, and carry the `near_limit` warning when the
//! nominal point is within 2 standard deviations of the seam.

use crate::arrangement::Arrangement;
use crate::error::Error;
use crate::float::Float;
use crate::flow::{
    counterflow_effectiveness, counterflow_temperatures_at, parallel_flow_effectiveness,
    parallel_flow_temperatures_at, phase_change_effectiveness,
};
use crate::rating::{effectiveness, ntu, rate, size_ua};
use crate::shell_tube::{
    largest_effectiveness, series_counterflow_effectiveness, series_counterflow_unit_effectiveness,
    series_parallel_effectiveness, series_parallel_unit_effectiveness, shell_tube_effectiveness,
    shell_tube_ntu,
};
use crate::uncertain::{
    Dual, Field, Limit, Measured, Propagated, Unavailable, Uncertain, UncertainError, Warning,
    WarningKind, propagate_with, seed, split,
};
use crate::uncertain_calls::{counterflow_ntu_dual, crossflow_unmixed_ntu_plain};
use crate::uncertain_hx::apply_checks;
use crate::{Rating, crossflow_mixed as cm};

const NTU: Limit = ("ntu", 0.0, f64::INFINITY);
const CR: Limit = ("cr", 0.0, 1.0);

/// A forward-mode constant.
fn k<const N: usize>(x: f64) -> Dual<N> {
    Dual::<N>::from_f64(x)
}

/// A value with the chain rule applied to two inputs: `g` is the gradient of the value with
/// respect to `x` and `y`.
fn compose<const N: usize>(v: f64, g: [f64; 2], x: Dual<N>, y: Dual<N>) -> Dual<N> {
    let (gx, gy) = (x.gradient(), y.gradient());
    let mut d = [0.0; N];
    for ((o, a), b) in d.iter_mut().zip(gx).zip(gy) {
        *o = g[0] * a + g[1] * b;
    }
    k::<N>(v).with_gradient(d)
}

// ---------------------------------------------------------------------------------------
// Shell and tube.

/// Counterflow series of `n` units, from the effectiveness `e` of one unit: the effectiveness
/// of the series. The point `cr = 1` is written with the first term of the limit in `d = 1 - cr`.
fn series_eff_d(e: Dual<2>, cr: Dual<2>, n: u32) -> Dual<2> {
    let nn = k::<2>(f64::from(n));
    let d = Dual::<2>::ONE - cr;
    let w = e / (Dual::<2>::ONE - e);
    if d.to_f64() == 0.0 {
        let e0 = (nn * w) / (nn * w + Dual::<2>::ONE);
        let slope = e0.to_f64() * e0.to_f64() * (f64::from(n) - 1.0) / (2.0 * f64::from(n));
        return e0 + d * k::<2>(slope);
    }
    let g = (nn * (w * d).ln_1p()).exp_m1();
    Dual::<2>::ONE / (Dual::<2>::ONE + d / g)
}

/// The inverse of [`series_eff_d`]: the effectiveness of one unit from the one of the series.
fn series_unit_d(e: Dual<2>, cr: Dual<2>, n: u32) -> Dual<2> {
    let nn = k::<2>(f64::from(n));
    let d = Dual::<2>::ONE - cr;
    if d.to_f64() == 0.0 {
        let f0 = e / (nn - (nn - Dual::<2>::ONE) * e);
        let a = e.to_f64() / (1.0 - e.to_f64());
        let c = a / f64::from(n);
        let slope = -c * a * (f64::from(n) - 1.0) / (2.0 * f64::from(n) * (c + 1.0) * (c + 1.0));
        return f0 + d * k::<2>(slope);
    }
    let h = ((e * d / (Dual::<2>::ONE - e)).ln_1p() / nn).exp_m1();
    h / (h + d)
}

/// The gradient of `series_counterflow_effectiveness` (`inverse` false) or of
/// `series_counterflow_unit_effectiveness`, with respect to `(effectiveness, cr)`.
fn series_cf_grad(inverse: bool, x: f64, cr: f64, n: u32) -> Result<[f64; 2], Error> {
    if inverse {
        series_counterflow_unit_effectiveness::<f64>(x, cr, n)?;
    } else {
        series_counterflow_effectiveness::<f64>(x, cr, n)?;
    }
    if n == 1 || x == 0.0 {
        return Ok([1.0, 0.0]);
    }
    if x.to_bits() == 1.0_f64.to_bits() {
        // At the end of the range: the slope of the series is 1/n at cr = 1 and 0 below it; the
        // inverse has the reciprocal slope, which is infinite below cr = 1.
        let f = f64::from(n);
        return Ok(match (inverse, cr.to_bits() == 1.0_f64.to_bits()) {
            (false, true) => [1.0 / f, 0.0],
            (false, false) => [0.0, 0.0],
            (true, true) => [f, 0.0],
            (true, false) => [f64::INFINITY, 0.0],
        });
    }
    let d = seed([x, cr]);
    Ok(if inverse {
        series_unit_d(d[0], d[1], n)
    } else {
        series_eff_d(d[0], d[1], n)
    }
    .gradient())
}

/// The value and gradient of `shell_tube_effectiveness` with respect to `(ntu, cr)`.
fn shell_tube_eff_d(x: Dual<2>, cr: Dual<2>, n: u32) -> Dual<2> {
    let one = Dual::<2>::ONE;
    let two = k::<2>(2.0);
    let nn = k::<2>(f64::from(n));
    let s = (one + cr * cr).sqrt();
    let e = (-((x / nn) * s)).exp_m1();
    let e1 = (-two * e) / (s * (two + e) - (one + cr) * e);
    if n == 1 {
        return e1;
    }
    series_eff_d(e1, cr, n)
}

fn shell_tube_eff_grad(x: f64, cr: f64, n: u32) -> Result<[f64; 2], Error> {
    shell_tube_effectiveness::<f64>(x, cr, n)?;
    if x == 0.0 {
        return Ok([1.0, 0.0]);
    }
    let d = seed([x, cr]);
    Ok(shell_tube_eff_d(d[0], d[1], n).gradient())
}

fn shell_tube_ntu_grad(v: f64, cr: f64, n: u32) -> Result<[f64; 2], Error> {
    shell_tube_ntu::<f64>(v, cr, n)?;
    if v == 0.0 {
        return Ok([1.0, 0.0]);
    }
    let d = seed([v, cr]);
    let (e, c) = (d[0], d[1]);
    let one = Dual::<2>::ONE;
    let nn = k::<2>(f64::from(n));
    let e1 = if n == 1 { e } else { series_unit_d(e, c, n) };
    let s = (one + c * c).sqrt();
    let q = (k::<2>(2.0) / e1 - (one + c)) / s;
    Ok((nn * ((k::<2>(2.0) / (q - one)).ln_1p() / s)).gradient())
}

// ---------------------------------------------------------------------------------------
// Effectiveness and NTU of an arrangement.

/// The gradient of `effectiveness(arrangement, ntu, cr)` with respect to `(ntu, cr)`.
pub(crate) fn eff_grad(a: Arrangement, x: f64, cr: f64) -> Result<(f64, [f64; 2]), Error> {
    let v = effectiveness::<f64>(a, x, cr)?;
    let d = seed([x, cr]);
    let g = match a {
        Arrangement::Counterflow => {
            if cr.to_bits() == 1.0_f64.to_bits() {
                let t = 1.0 + x;
                [1.0 / (t * t), -x * x / (2.0 * t * t)]
            } else {
                counterflow_effectiveness::<Dual<2>>(d[0], d[1])?.gradient()
            }
        }
        Arrangement::ParallelFlow => parallel_flow_effectiveness::<Dual<2>>(d[0], d[1])?.gradient(),
        Arrangement::ShellTube { shell_passes } => shell_tube_eff_grad(x, cr, shell_passes)?,
        Arrangement::CrossflowUnmixed => {
            if x == 0.0 {
                [1.0, 0.0]
            } else {
                crate::crossflow_unmixed::effectiveness_gradient(x, cr)?
            }
        }
        Arrangement::CrossflowCmaxMixed => {
            cm::crossflow_cmax_mixed_effectiveness::<Dual<2>>(d[0], d[1])?.gradient()
        }
        Arrangement::CrossflowCminMixed => {
            cm::crossflow_cmin_mixed_effectiveness::<Dual<2>>(d[0], d[1])?.gradient()
        }
        Arrangement::CrossflowBothMixed => {
            cm::crossflow_both_mixed_effectiveness::<Dual<2>>(d[0], d[1])?.gradient()
        }
    };
    Ok((v, g))
}

/// The gradient of `ntu(arrangement, effectiveness, cr)` with respect to `(effectiveness, cr)`.
pub(crate) fn ntu_grad(a: Arrangement, e: f64, cr: f64) -> Result<(f64, [f64; 2]), Error> {
    let v = ntu::<f64>(a, e, cr)?;
    let d = seed([e, cr]);
    let g = match a {
        Arrangement::Counterflow => counterflow_ntu_dual(d[0], d[1])?.gradient(),
        Arrangement::ParallelFlow => {
            crate::flow_inverse::parallel_flow_ntu::<Dual<2>>(d[0], d[1])?.gradient()
        }
        Arrangement::ShellTube { shell_passes } => shell_tube_ntu_grad(e, cr, shell_passes)?,
        Arrangement::CrossflowUnmixed => {
            let n = crossflow_unmixed_ntu_plain::<f64>(e, cr)?;
            let g = crate::crossflow_unmixed::effectiveness_gradient(n, cr)?;
            [1.0 / g[0], -g[1] / g[0]]
        }
        Arrangement::CrossflowCmaxMixed => {
            cm::crossflow_cmax_mixed_ntu::<Dual<2>>(d[0], d[1])?.gradient()
        }
        Arrangement::CrossflowCminMixed => {
            cm::crossflow_cmin_mixed_ntu::<Dual<2>>(d[0], d[1])?.gradient()
        }
        Arrangement::CrossflowBothMixed => {
            return Err(ntu::<f64>(a, e, cr).err().unwrap_or(Error::NoValue {
                reason: "no inverse",
            }));
        }
    };
    Ok((v, g))
}

/// The upper limit of the effectiveness of an arrangement at `cr`.
fn max_eff(a: Arrangement, cr: f64) -> f64 {
    match a {
        Arrangement::ParallelFlow => 1.0 / (1.0 + cr),
        Arrangement::ShellTube { shell_passes } if cr.is_finite() && (0.0..=1.0).contains(&cr) => {
            largest_effectiveness::<f64>(cr, shell_passes)
        }
        _ => 1.0,
    }
}

fn ntu_hi(a: Arrangement) -> f64 {
    if matches!(a, Arrangement::CrossflowUnmixed) {
        1e6
    } else {
        f64::INFINITY
    }
}

/// The single-output engine for a function of two real inputs and a plain argument.
fn two<T: Float>(
    plain: impl FnOnce([T; 2]) -> Result<T, Error>,
    grad: impl FnOnce([f64; 2]) -> Result<[f64; 2], Error>,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    limits: [Limit; 2],
) -> Result<Propagated<T, 2>, UncertainError> {
    propagate_with(plain, grad, values, std_devs, correlation, limits, true)
}

/// Defines `_propagate` and `_u` for a function `(a, b, plain_arg)`.
macro_rules! pair_n {
    (
        $u:ident, $prop:ident, $plain:ident, $a:ident, $b:ident, $ex:expr,
        limits: $limits:expr, grad: $grad:expr
    ) => {
        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard")]
        /// deviations, an optional correlation matrix, and the gradient (order of the plain
        /// function; `shell_passes` or `units` stays a plain argument).
        ///
        /// # Usage
        ///
        /// Use it when you need the gradient or a correlation matrix.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_ht_hx::uncertain_part3::", stringify!($prop), ";")]
        #[doc = concat!(" let p = ", stringify!($prop), "(", $ex, ", [0.01, 0.01], None, 2).unwrap();")]
        /// assert!(p.output.std_dev >= 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of
        /// the plain call, or an output that has no finite single derivative.
        pub fn $prop<T: Float>(
            values: [T; 2],
            std_devs: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
            count: u32,
        ) -> Result<Propagated<T, 2>, UncertainError> {
            let lim: fn([f64; 2], u32) -> [Limit; 2] = $limits;
            let g: fn([f64; 2], u32) -> Result<[f64; 2], Error> = $grad;
            two(
                |v| $plain::<T>(v[0], v[1], count),
                |v| g(v, count),
                values,
                std_devs,
                correlation,
                lim([values[0].to_f64(), values[1].to_f64()], count),
            )
        }

        #[doc = concat!("Uncertain form of [`", stringify!($plain), "`] (`", stringify!($a), "`, `", stringify!($b), "`).")]
        ///
        /// One [`Measured`] for each real input, in the order of the plain function. The count
        /// stays plain. The value has the bits of the plain result.
        ///
        /// # Usage
        ///
        /// Use it when the inputs are measured numbers with a standard deviation.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_hx::uncertain::Measured;
        #[doc = concat!(" use ricemath_ht_hx::uncertain_part3::", stringify!($u), ";")]
        /// let m = |x| Measured::new(x, 0.01).unwrap();
        #[doc = concat!(" let [a, b] = ", $ex, ";")]
        #[doc = concat!(" let r = ", stringify!($u), "(m(a), m(b), 2).unwrap();")]
        /// assert!(r.std_dev >= 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`], as for the `_propagate` form.
        pub fn $u<T: Float>(
            $a: Measured<T>,
            $b: Measured<T>,
            count: u32,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (v, s) = split([$a, $b]);
            $prop(v, s, None, count).map(|p| p.output)
        }
    };
}

/// Defines `_propagate` and `_u` for a function `(a, b)` of two real inputs.
macro_rules! pair {
    (
        $u:ident, $prop:ident, $plain:ident, $a:ident, $b:ident, $ex:expr,
        limits: $limits:expr, grad: $grad:expr
    ) => {
        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard")]
        /// deviations, an optional correlation matrix, and the gradient (order of the plain
        /// function).
        ///
        /// # Usage
        ///
        /// Use it when you need the gradient or a correlation matrix.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_ht_hx::uncertain_part3::", stringify!($prop), ";")]
        #[doc = concat!(" let p = ", stringify!($prop), "(", $ex, ", [0.01, 0.01], None).unwrap();")]
        /// assert!(p.output.std_dev >= 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of
        /// the plain call, or an output that has no finite single derivative.
        pub fn $prop<T: Float>(
            values: [T; 2],
            std_devs: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<Propagated<T, 2>, UncertainError> {
            let lim: fn([f64; 2]) -> [Limit; 2] = $limits;
            let g: fn([f64; 2]) -> Result<[f64; 2], Error> = $grad;
            two(
                |v| $plain::<T>(v[0], v[1]),
                g,
                values,
                std_devs,
                correlation,
                lim([values[0].to_f64(), values[1].to_f64()]),
            )
        }

        #[doc = concat!("Uncertain form of [`", stringify!($plain), "`] (`", stringify!($a), "`, `", stringify!($b), "`).")]
        ///
        /// One [`Measured`] for each real input, in the order of the plain function. The value
        /// has the bits of the plain result.
        ///
        /// # Usage
        ///
        /// Use it when the inputs are measured numbers with a standard deviation.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_hx::uncertain::Measured;
        #[doc = concat!(" use ricemath_ht_hx::uncertain_part3::", stringify!($u), ";")]
        /// let m = |x| Measured::new(x, 0.01).unwrap();
        #[doc = concat!(" let [a, b] = ", $ex, ";")]
        #[doc = concat!(" let r = ", stringify!($u), "(m(a), m(b)).unwrap();")]
        /// assert!(r.std_dev >= 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`], as for the `_propagate` form.
        pub fn $u<T: Float>(
            $a: Measured<T>,
            $b: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (v, s) = split([$a, $b]);
            $prop(v, s, None).map(|p| p.output)
        }
    };
}

const EFF: &str = "effectiveness";

pair_n!(shell_tube_effectiveness_u, shell_tube_effectiveness_propagate,
    shell_tube_effectiveness, ntu, cr, "[2.0, 0.5]",
    limits: |_, _| [NTU, CR],
    grad: |v, n| shell_tube_eff_grad(v[0], v[1], n));
pair_n!(shell_tube_ntu_u, shell_tube_ntu_propagate, shell_tube_ntu, effectiveness, cr,
    "[0.5, 0.5]",
    limits: |v, n| [(EFF, 0.0, if (0.0..=1.0).contains(&v[1]) { largest_effectiveness::<f64>(v[1], n) } else { 1.0 }), CR],
    grad: |v, n| shell_tube_ntu_grad(v[0], v[1], n));
pair_n!(series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate,
    series_counterflow_effectiveness, unit_effectiveness, cr, "[0.5, 0.5]",
    limits: |_, _| [("unit_effectiveness", 0.0, 1.0), CR],
    grad: |v, n| series_cf_grad(false, v[0], v[1], n));
pair_n!(series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate,
    series_counterflow_unit_effectiveness, effectiveness, cr, "[0.5, 0.5]",
    limits: |_, _| [(EFF, 0.0, 1.0), CR],
    grad: |v, n| series_cf_grad(true, v[0], v[1], n));
pair_n!(series_parallel_effectiveness_u, series_parallel_effectiveness_propagate,
series_parallel_effectiveness, unit_effectiveness, cr, "[0.3, 0.5]",
limits: |v, _| [("unit_effectiveness", 0.0, 1.0 / (1.0 + v[1])), CR],
grad: |v, n| {
    series_parallel_effectiveness::<f64>(v[0], v[1], n)?;
    let d = seed(v);
    let s = Dual::<2>::ONE + d[1];
    let t = -((-d[0] * s).ln_1p() * k::<2>(f64::from(n))).exp_m1() / s;
    Ok(t.gradient())
});
pair_n!(series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate,
series_parallel_unit_effectiveness, effectiveness, cr, "[0.3, 0.5]",
limits: |v, _| [(EFF, 0.0, 1.0 / (1.0 + v[1])), CR],
grad: |v, n| {
    series_parallel_unit_effectiveness::<f64>(v[0], v[1], n)?;
    let d = seed(v);
    let s = Dual::<2>::ONE + d[1];
    let t = -((-d[0] * s).ln_1p() / k::<2>(f64::from(n))).exp_m1() / s;
    Ok(t.gradient())
});

pair!(counterflow_effectiveness_u, counterflow_effectiveness_propagate,
    counterflow_effectiveness, ntu, cr, "[2.0, 0.5]",
    limits: |_| [NTU, CR],
    grad: |v| eff_grad(Arrangement::Counterflow, v[0], v[1]).map(|x| x.1));
pair!(parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate,
    parallel_flow_effectiveness, ntu, cr, "[2.0, 0.5]",
    limits: |_| [NTU, CR],
    grad: |v| eff_grad(Arrangement::ParallelFlow, v[0], v[1]).map(|x| x.1));

/// The `_propagate` form of [`phase_change_effectiveness`].
///
/// # Usage
///
/// Use it when you need the gradient for `phase_change_effectiveness`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_part3::phase_change_effectiveness_propagate;
/// let p = phase_change_effectiveness_propagate([1.5], [0.01], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`phase_change_effectiveness`] for the plain call.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, or the error of the
/// plain call.
pub fn phase_change_effectiveness_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    propagate_with(
        |v| phase_change_effectiveness::<T>(v[0]),
        |v| {
            let d = seed(v);
            phase_change_effectiveness::<Dual<1>>(d[0]).map(|x| x.gradient())
        },
        values,
        std_devs,
        correlation,
        [NTU],
        true,
    )
}

/// Uncertain form of [`phase_change_effectiveness`] (`ntu`).
///
/// # Usage
///
/// Use it when the NTU is a measured number with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_part3::phase_change_effectiveness_u;
/// let r = phase_change_effectiveness_u(Measured::new(1.5, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`phase_change_effectiveness`] for the plain call.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn phase_change_effectiveness_u<T: Float>(
    ntu: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([ntu]);
    phase_change_effectiveness_propagate(v, s, None).map(|p| p.output)
}

// ---------------------------------------------------------------------------------------
// Rating.

/// The `_propagate` form of [`effectiveness`] of an arrangement.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix. The arrangement stays plain.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain_part3::effectiveness_propagate;
/// let p = effectiveness_propagate(Arrangement::Counterflow, [2.0, 0.5], [0.01; 2], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`effectiveness`] for the plain call.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, or the error of the
/// plain call.
pub fn effectiveness_propagate<T: Float>(
    arrangement: Arrangement,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    two(
        |v| effectiveness::<T>(arrangement, v[0], v[1]),
        |v| eff_grad(arrangement, v[0], v[1]).map(|x| x.1),
        values,
        std_devs,
        correlation,
        [("ntu", 0.0, ntu_hi(arrangement)), CR],
    )
}

/// Uncertain form of [`effectiveness`] (`ntu`, `cr`; the arrangement stays plain).
///
/// # Usage
///
/// Use it when the NTU and the capacity ratio are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_part3::effectiveness_u;
/// let m = |x| Measured::new(x, 0.01).unwrap();
/// let r = effectiveness_u(Arrangement::Counterflow, m(2.0), m(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`effectiveness`] for the plain call.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn effectiveness_u<T: Float>(
    arrangement: Arrangement,
    ntu: Measured<T>,
    cr: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([ntu, cr]);
    effectiveness_propagate(arrangement, v, s, None).map(|p| p.output)
}

/// The `_propagate` form of [`ntu`] of an arrangement.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix. The arrangement stays plain.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain_part3::ntu_propagate;
/// let p = ntu_propagate(Arrangement::Counterflow, [0.5, 0.5], [0.01; 2], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`ntu`] for the plain call.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, or the error of the
/// plain call.
pub fn ntu_propagate<T: Float>(
    arrangement: Arrangement,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    two(
        |v| ntu::<T>(arrangement, v[0], v[1]),
        |v| ntu_grad(arrangement, v[0], v[1]).map(|x| x.1),
        values,
        std_devs,
        correlation,
        [(EFF, 0.0, max_eff(arrangement, values[1].to_f64())), CR],
    )
}

/// Uncertain form of [`ntu`] (`effectiveness`, `cr`; the arrangement stays plain).
///
/// # Usage
///
/// Use it when the effectiveness and the capacity ratio are measured numbers.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_part3::ntu_u;
/// let m = |x| Measured::new(x, 0.01).unwrap();
/// let r = ntu_u(Arrangement::Counterflow, m(0.5), m(0.5)).unwrap();
/// assert!(r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`ntu`] for the plain call.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn ntu_u<T: Float>(
    arrangement: Arrangement,
    effectiveness: Measured<T>,
    cr: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([effectiveness, cr]);
    ntu_propagate(arrangement, v, s, None).map(|p| p.output)
}

/// The inputs `(t_hot_in, t_cold_in, c_hot, c_cold, last)` of `rate`, `size_ua` and the
/// temperature profiles: the range of each input.
fn rate_limits<const N: usize>(v: [f64; N], last: Limit, z: Option<Limit>) -> [Limit; N] {
    let mut out = [last; N];
    let base = [
        ("t_hot_in", v[1], f64::INFINITY),
        ("t_cold_in", f64::NEG_INFINITY, v[0]),
        ("c_hot", 0.0, f64::INFINITY),
        ("c_cold", 0.0, f64::INFINITY),
        last,
    ];
    for (o, b) in out.iter_mut().zip(base) {
        *o = b;
    }
    if let (Some(z), Some(o)) = (z, out.get_mut(5)) {
        *o = z;
    }
    out
}

/// `rate` on forward-mode numbers. `hot_min` chooses the side of the seam `c_hot = c_cold`:
/// `true` when `c_hot` is the smaller capacity rate. Returns `[duty, t_hot_out, t_cold_out]`.
fn rate_d<const N: usize>(
    a: Arrangement,
    v: [Dual<N>; 5],
    hot_min: bool,
) -> Result<[Dual<N>; 3], Error> {
    let [thi, tci, ch, cc, ua] = v;
    let (cmin, cmax) = if hot_min { (ch, cc) } else { (cc, ch) };
    let cr = cmin / cmax;
    let x = ua / cmin;
    let crv = Float::min(cr.to_f64(), 1.0);
    let (e, g) = eff_grad(a, x.to_f64(), crv)?;
    let e = compose(e, g, x, cr);
    let dt = thi - tci;
    let duty = (e * cmin) * dt;
    let tho = thi - (e * (cmin / ch)) * dt;
    let tco = tci + (e * (cmin / cc)) * dt;
    Ok([duty, tho, tco])
}

/// The seam `c_hot = c_cold` as a check on `(c_hot, c_cold)` at positions 2 and 3.
fn cap_seam<const N: usize>() -> [([f64; N], f64, &'static str, bool); 1] {
    let mut coef = [0.0; N];
    if let Some(c) = coef.get_mut(2) {
        *c = 1.0;
    }
    if let Some(c) = coef.get_mut(3) {
        *c = -1.0;
    }
    [(coef, 0.0, "c_hot", true)]
}

type Out<T, const N: usize> = Result<Propagated<T, N>, Unavailable>;

/// All outputs of a function with the seam `c_hot = c_cold`. `grad(v, hot_min)` gives the
/// gradients of all outputs for one side of the seam.
fn sided<T: Float, const N: usize, const M: usize>(
    plain: impl Fn([T; N]) -> Result<[T; M], Error>,
    grad: impl Fn([f64; N], bool) -> Result<[[f64; N]; M], Error>,
    values: [T; N],
    std_devs: [T; N],
    correlation: Option<&[[T; N]; N]>,
    limits: [Limit; N],
    seam: bool,
) -> Result<[Out<T, N>; M], UncertainError> {
    let hot_min = values.get(2).zip(values.get(3)).is_none_or(|(h, c)| h <= c);
    let mut dummy = Uncertain {
        value: T::ZERO,
        std_dev: T::ZERO,
        warning: None,
    };
    if seam {
        apply_checks(
            &mut dummy,
            &values,
            &std_devs,
            correlation,
            &cap_seam::<N>(),
        );
    }
    let at_seam = dummy.warning.is_some();
    let mut outs: [Out<T, N>; M] = [Err(Unavailable { reason: "" }); M];
    let mut any = false;
    let mut first = None;
    for (m, slot) in outs.iter_mut().enumerate() {
        let run = |side: bool| {
            propagate_with(
                |v| {
                    plain(v)
                        .and_then(|a| a.get(m).copied().ok_or(Error::NoValue { reason: "output" }))
                },
                |v| grad(v, side).map(|g| g.get(m).copied().unwrap_or([0.0; N])),
                values,
                std_devs,
                correlation,
                limits,
                true,
            )
        };
        let mut res = run(hot_min);
        if at_seam {
            if let (Ok(a), Ok(b)) = (&mut res, run(!hot_min)) {
                if b.output.std_dev > a.output.std_dev {
                    *a = b;
                }
                if a.output.warning.is_none() {
                    a.output.warning = Some(Warning {
                        kind: WarningKind::NearLimit,
                        input: "c_hot",
                    });
                }
            }
        }
        match res {
            Ok(p) => {
                any = true;
                *slot = Ok(p);
            }
            Err(UncertainError::Unavailable(u)) => *slot = Err(u),
            Err(e) => {
                first = Some(e);
                break;
            }
        }
    }
    if let Some(e) = first {
        return Err(e);
    }
    if !any {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "no output has a finite single derivative",
        }));
    }
    Ok(outs)
}

fn grads<const N: usize, const M: usize>(o: [Dual<N>; M]) -> [[f64; N]; M] {
    let mut g = [[0.0; N]; M];
    for (a, b) in g.iter_mut().zip(o) {
        *a = b.gradient();
    }
    g
}

/// The `_propagate` form of [`rate`]: `[duty, t_hot_out, t_cold_out]`, each with its gradient
/// (order `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`) or unavailable with a reason.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix. The arrangement stays plain.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain_part3::rate_propagate;
/// let p = rate_propagate(
///     Arrangement::Counterflow, [100.0, 20.0, 2.0, 3.0, 4.0], [0.5; 5], None,
/// )
/// .unwrap();
/// assert!(p[0].unwrap().output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`rate`] for the plain call.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of the
/// plain call, or when no output is available.
pub fn rate_propagate<T: Float>(
    arrangement: Arrangement,
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<[Out<T, 5>; 3], UncertainError> {
    let mut v64 = [0.0; 5];
    for (o, x) in v64.iter_mut().zip(values) {
        *o = x.to_f64();
    }
    sided(
        |v| {
            let r = rate::<T>(arrangement, v[0], v[1], v[2], v[3], v[4])?;
            Ok([r.duty, r.t_hot_out, r.t_cold_out])
        },
        |v, side| rate_d(arrangement, seed(v), side).map(grads),
        values,
        std_devs,
        correlation,
        rate_limits(v64, ("ua", 0.0, f64::INFINITY), None),
        true,
    )
}

/// Uncertain form of [`rate`]: the duty and the two outlet temperatures, each with its standard
/// deviation or unavailable with a reason (`t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`).
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_part3::rate_u;
/// let m = |x| Measured::new(x, 0.5).unwrap();
/// let r = rate_u(Arrangement::Counterflow, m(100.0), m(20.0), m(2.0), m(3.0), m(4.0)).unwrap();
/// assert!(r.duty.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`rate`] for the plain call.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn rate_u<T: Float>(
    arrangement: Arrangement,
    t_hot_in: Measured<T>,
    t_cold_in: Measured<T>,
    c_hot: Measured<T>,
    c_cold: Measured<T>,
    ua: Measured<T>,
) -> Result<Rating<Field<T>>, UncertainError> {
    let (v, s) = split([t_hot_in, t_cold_in, c_hot, c_cold, ua]);
    let [a, b, c] = rate_propagate(arrangement, v, s, None)?;
    let f = |o: Out<T, 5>| o.map(|p| p.output);
    Ok(Rating {
        duty: f(a),
        t_hot_out: f(b),
        t_cold_out: f(c),
    })
}

/// `size_ua` on forward-mode numbers (inputs `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `duty`).
fn size_d(a: Arrangement, v: [Dual<5>; 5], hot_min: bool) -> Result<Dual<5>, Error> {
    let [thi, tci, ch, cc, duty] = v;
    let (cmin, cmax) = if hot_min { (ch, cc) } else { (cc, ch) };
    let dt = thi - tci;
    if dt.to_f64() == 0.0 {
        // The duty is a multiple of `dt`: the sensitivity to the inlet temperatures is not finite.
        return Ok(k::<5>(0.0).with_gradient([f64::INFINITY; 5]));
    }
    let eps = duty / (cmin * dt);
    let cr = cmin / cmax;
    let (nv, g) = ntu_grad(a, eps.to_f64(), Float::min(cr.to_f64(), 1.0))?;
    Ok(compose(nv, g, eps, cr) * cmin)
}

/// The `_propagate` form of [`size_ua`].
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix (order `t_hot_in`, `t_cold_in`,
/// `c_hot`, `c_cold`, `duty`). The arrangement stays plain.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain_part3::size_ua_propagate;
/// let p = size_ua_propagate(
///     Arrangement::Counterflow, [100.0, 20.0, 2.0, 3.0, 100.0], [0.5; 5], None,
/// )
/// .unwrap();
/// assert!(p.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`size_ua`] for the plain call.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of the
/// plain call, or an output that has no finite single derivative.
pub fn size_ua_propagate<T: Float>(
    arrangement: Arrangement,
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, UncertainError> {
    let mut v64 = [0.0; 5];
    for (o, x) in v64.iter_mut().zip(values) {
        *o = x.to_f64();
    }
    let [one] = sided(
        |v| Ok([size_ua::<T>(arrangement, v[0], v[1], v[2], v[3], v[4])?]),
        |v, side| size_d(arrangement, seed(v), side).map(|x| [x.gradient()]),
        values,
        std_devs,
        correlation,
        rate_limits(v64, ("duty", 0.0, f64::INFINITY), None),
        true,
    )?;
    one.map_err(UncertainError::Unavailable)
}

/// Uncertain form of [`size_ua`] (`t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `duty`).
///
/// # Usage
///
/// Use it when the inputs are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_part3::size_ua_u;
/// let m = |x| Measured::new(x, 0.5).unwrap();
/// let r = size_ua_u(Arrangement::Counterflow, m(100.0), m(20.0), m(2.0), m(3.0), m(100.0));
/// assert!(r.unwrap().std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`size_ua`] for the plain call.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn size_ua_u<T: Float>(
    arrangement: Arrangement,
    t_hot_in: Measured<T>,
    t_cold_in: Measured<T>,
    c_hot: Measured<T>,
    c_cold: Measured<T>,
    duty: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([t_hot_in, t_cold_in, c_hot, c_cold, duty]);
    size_ua_propagate(arrangement, v, s, None).map(|p| p.output)
}

// ---------------------------------------------------------------------------------------
// Temperature profiles.

/// `phi(s) = (1 - exp(-s)) / s` on forward-mode numbers, with its series near 0.
fn phi_d<const N: usize>(s: Dual<N>) -> Dual<N> {
    let x = s.to_f64();
    if Float::abs(x) < 1e-3 {
        let v = 1.0 - x / 2.0 + x * x / 6.0 - x * x * x / 24.0;
        let dv = -0.5 + x / 3.0 - x * x / 8.0;
        return compose(v, [dv, 0.0], s, k::<N>(0.0));
    }
    -(-s).exp_m1() / s
}

fn profile_d(parallel: bool, v: &[Dual<6>; 6], hot_min: bool) -> Result<[Dual<6>; 2], Error> {
    let [thi, tci, ch, cc, ua, z] = *v;
    let one = Dual::<6>::ONE;
    if parallel {
        let b = ua * (one / ch + one / cc);
        let q = (thi - tci) * ua * z * phi_d(b * z);
        return Ok([thi - q / ch, tci + q / cc]);
    }
    let [_, tho, tco] = rate_d(Arrangement::Counterflow, [thi, tci, ch, cc, ua], hot_min)?;
    let a = ua * (one / ch - one / cc);
    if a.to_f64() >= 0.0 {
        let q = (thi - tco) * ua * z * phi_d(a * z);
        Ok([thi - q / ch, tco - q / cc])
    } else {
        let w = one - z;
        let q = (tho - tci) * ua * w * phi_d(-a * w);
        Ok([tho + q / ch, tci + q / cc])
    }
}

macro_rules! profile {
    ($u:ident, $prop:ident, $plain:ident, $parallel:expr) => {
        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: the two temperatures at `z`,")]
        /// each with its gradient (order `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z`)
        /// or unavailable with a reason.
        ///
        /// # Usage
        ///
        /// Use it when you need the gradient or a correlation matrix.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_ht_hx::uncertain_part3::", stringify!($prop), ";")]
        #[doc = concat!(" let p = ", stringify!($prop), "([100.0, 20.0, 2.0, 3.0, 4.0, 0.5], [0.5; 6], None).unwrap();")]
        /// assert!(p[0].unwrap().output.std_dev > 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of
        /// the plain call, or when no output is available.
        pub fn $prop<T: Float>(
            values: [T; 6],
            std_devs: [T; 6],
            correlation: Option<&[[T; 6]; 6]>,
        ) -> Result<[Out<T, 6>; 2], UncertainError> {
            let mut v64 = [0.0; 6];
            for (o, x) in v64.iter_mut().zip(values) {
                *o = x.to_f64();
            }
            sided(
                |v| $plain::<T>(v[0], v[1], v[2], v[3], v[4], v[5]),
                |v, side| profile_d($parallel, &seed(v), side).map(grads),
                values,
                std_devs,
                correlation,
                rate_limits(v64, ("ua", 0.0, f64::INFINITY), Some(("z", 0.0, 1.0))),
                !$parallel,
            )
        }

        #[doc = concat!("Uncertain form of [`", stringify!($plain), "`]: the hot and the cold temperature at `z`.")]
        ///
        /// # Usage
        ///
        /// Use it when the inputs are measured numbers with a standard deviation.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_hx::uncertain::Measured;
        #[doc = concat!(" use ricemath_ht_hx::uncertain_part3::", stringify!($u), ";")]
        /// let m = |x| Measured::new(x, 0.5).unwrap();
        #[doc = concat!(" let [h, _c] = ", stringify!($u), "(m(100.0), m(20.0), m(2.0), m(3.0), m(4.0), m(0.5)).unwrap();")]
        /// assert!(h.unwrap().std_dev > 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`], as for the `_propagate` form.
        pub fn $u<T: Float>(
            t_hot_in: Measured<T>,
            t_cold_in: Measured<T>,
            c_hot: Measured<T>,
            c_cold: Measured<T>,
            ua: Measured<T>,
            z: Measured<T>,
        ) -> Result<[Field<T>; 2], UncertainError> {
            let (v, s) = split([t_hot_in, t_cold_in, c_hot, c_cold, ua, z]);
            let [a, b] = $prop(v, s, None)?;
            Ok([a.map(|p| p.output), b.map(|p| p.output)])
        }
    };
}

profile!(
    counterflow_temperatures_at_u,
    counterflow_temperatures_at_propagate,
    counterflow_temperatures_at,
    false
);
profile!(
    parallel_flow_temperatures_at_u,
    parallel_flow_temperatures_at_propagate,
    parallel_flow_temperatures_at,
    true
);
