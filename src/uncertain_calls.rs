//! The `_u` and `_propagate` forms of part 1: crossflow, inverse flow and correction functions.
//!
//! Each `_u` function takes one [`Measured`] for each real input, in the order of the plain
//! function, and returns an [`Uncertain`]. Each `_propagate` function takes arrays of values and
//! standard deviations, an optional correlation matrix, and also returns the full gradient.
//! The value is the plain result. The gradient is exact: the plain formula runs on a
//! forward-mode number. A result of a root search uses the implicit derivative.

use crate::arrangement::Arrangement;
use crate::correction::{correction_factor, shell_tube_correction_factor, shell_tube_max_p};
use crate::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor;
use crate::crossflow_mixed::{
    crossflow_both_mixed_effectiveness, crossflow_both_mixed_ntu, crossflow_both_mixed_peak,
    crossflow_cmax_mixed_effectiveness, crossflow_cmax_mixed_ntu,
    crossflow_cmin_mixed_effectiveness, crossflow_cmin_mixed_ntu, peak_condition,
};
use crate::crossflow_unmixed::{
    crossflow_unmixed_effectiveness, crossflow_unmixed_effectiveness_approx,
};
use crate::error::Error;
use crate::float::Float;
use crate::flow_inverse::{counterflow_ntu, parallel_flow_ntu, phase_change_ntu};
use crate::uncertain::{
    Dual, Field, Limit, Measured, Propagated, Unavailable, Uncertain, UncertainError,
    propagate_with, seed, split,
};

const NTU: Limit = ("ntu", 0.0, f64::INFINITY);
const CR: Limit = ("cr", 0.0, 1.0);
const EFF: Limit = ("effectiveness", 0.0, 1.0);
const P: Limit = ("p", 0.0, 1.0);
const R: Limit = ("r", 0.0, f64::INFINITY);

/// Defines `_propagate` and `_u` for a function of two real inputs whose formula runs on
/// forward-mode numbers directly.
macro_rules! direct2 {
    ($(#[$m:meta])* $u:ident, $prop:ident, $plain:ident, $l0:expr, $l1:expr) => {
        direct2!($(#[$m])* $u, $prop, $plain, $l0, $l1, |v: [f64; 2]| {
            let d = seed(v);
            $plain::<Dual<2>>(d[0], d[1]).map(|x| x.gradient())
        });
    };
    ($(#[$m:meta])* $u:ident, $prop:ident, $plain:ident, $l0:expr, $l1:expr, $gr:expr) => {
        $(#[$m])*
        ///
        /// Takes arrays of values and standard deviations and an optional correlation matrix
        /// (identity when `None`). The gradient holds the partial derivative of every input.
        ///
        /// # Usage
        ///
        /// Use it when the inputs are measured numbers with a standard deviation.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_hx::uncertain::Measured;
        /// let m = Measured::new(0.5_f64, 0.01).unwrap();
        /// assert_eq!(m.value(), 0.5);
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
            propagate_with(
                |v| $plain::<T>(v[0], v[1]),
                $gr,
                values,
                std_devs,
                correlation,
                [$l0, $l1],
                true,
            )
        }

        $(#[$m])*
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
        /// let m = Measured::new(0.5_f64, 0.01).unwrap();
        /// assert_eq!(m.value(), 0.5);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`], as for the `_propagate` form.
        pub fn $u<T: Float>(
            a: Measured<T>,
            b: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (v, s) = split([a, b]);
            propagate_with(
                |v| $plain::<T>(v[0], v[1]),
                $gr,
                v,
                s,
                None,
                [$l0, $l1],
                false,
            )
            .map(|p| p.output)
        }
    };
}

/// Defines the two forms for an inverse that a root search gives: the implicit derivative of
/// `forward(x, cr) = effectiveness` at the solution.
macro_rules! implicit2 {
    ($(#[$m:meta])* $u:ident, $prop:ident, $plain:ident, $fg:expr) => {
        $(#[$m])*
        ///
        /// Takes arrays of values and standard deviations and an optional correlation matrix
        /// (identity when `None`). The derivative is the implicit derivative of the equation
        /// that the root search solves.
        ///
        /// # Usage
        ///
        /// Use it when the inputs are measured numbers with a standard deviation.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_hx::uncertain::Measured;
        /// let m = Measured::new(0.5_f64, 0.01).unwrap();
        /// assert_eq!(m.value(), 0.5);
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
            propagate_with(
                |v| $plain::<T>(v[0], v[1]),
                |v| {
                    let x = $plain::<f64>(v[0], v[1])?;
                    let g = $fg(x, v[1])?;
                    Ok([1.0 / g[0], -g[1] / g[0]])
                },
                values,
                std_devs,
                correlation,
                [EFF, CR],
                true,
            )
        }

        $(#[$m])*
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
        /// let m = Measured::new(0.5_f64, 0.01).unwrap();
        /// assert_eq!(m.value(), 0.5);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`], as for the `_propagate` form.
        pub fn $u<T: Float>(
            a: Measured<T>,
            b: Measured<T>,
        ) -> Result<Uncertain<T>, UncertainError> {
            let (v, s) = split([a, b]);
            $prop(v, s, None).map(|p| p.output)
        }
    };
}

direct2!(
    /// Uncertain form of [`crossflow_cmax_mixed_effectiveness`] (`ntu`, `cr`).
    crossflow_cmax_mixed_effectiveness_u,
    crossflow_cmax_mixed_effectiveness_propagate,
    crossflow_cmax_mixed_effectiveness,
    NTU,
    CR
);
direct2!(
    /// Uncertain form of [`crossflow_cmin_mixed_effectiveness`] (`ntu`, `cr`).
    crossflow_cmin_mixed_effectiveness_u,
    crossflow_cmin_mixed_effectiveness_propagate,
    crossflow_cmin_mixed_effectiveness,
    NTU,
    CR
);
direct2!(
    /// Uncertain form of [`crossflow_both_mixed_effectiveness`] (`ntu`, `cr`).
    crossflow_both_mixed_effectiveness_u,
    crossflow_both_mixed_effectiveness_propagate,
    crossflow_both_mixed_effectiveness,
    NTU,
    CR
);
direct2!(
    /// Uncertain form of [`crossflow_cmax_mixed_ntu`] (`effectiveness`, `cr`).
    crossflow_cmax_mixed_ntu_u,
    crossflow_cmax_mixed_ntu_propagate,
    crossflow_cmax_mixed_ntu,
    EFF,
    CR
);
direct2!(
    /// Uncertain form of [`crossflow_cmin_mixed_ntu`] (`effectiveness`, `cr`).
    crossflow_cmin_mixed_ntu_u,
    crossflow_cmin_mixed_ntu_propagate,
    crossflow_cmin_mixed_ntu,
    EFF,
    CR
);
direct2!(
    /// Uncertain form of [`crossflow_unmixed_effectiveness`] (`ntu`, `cr`).
    crossflow_unmixed_effectiveness_u,
    crossflow_unmixed_effectiveness_propagate,
    crossflow_unmixed_effectiveness,
    NTU,
    CR,
    |v: [f64; 2]| crate::crossflow_unmixed::effectiveness_gradient(v[0], v[1])
);
direct2!(
    /// Uncertain form of [`crossflow_unmixed_effectiveness_approx`] (`ntu`, `cr`).
    crossflow_unmixed_effectiveness_approx_u,
    crossflow_unmixed_effectiveness_approx_propagate,
    crossflow_unmixed_effectiveness_approx,
    NTU,
    CR,
    |v: [f64; 2]| crate::crossflow_unmixed::approx_gradient(v[0], v[1])
);
direct2!(
    /// Uncertain form of [`counterflow_ntu`] (`effectiveness`, `cr`).
    counterflow_ntu_u,
    counterflow_ntu_propagate,
    counterflow_ntu,
    EFF,
    CR,
    |v: [f64; 2]| {
        let d = seed(v);
        counterflow_ntu_dual(d[0], d[1]).map(|x| x.gradient())
    }
);
direct2!(
    /// Uncertain form of [`parallel_flow_ntu`] (`effectiveness`, `cr`).
    parallel_flow_ntu_u,
    parallel_flow_ntu_propagate,
    parallel_flow_ntu,
    EFF,
    CR
);
implicit2!(
    /// Uncertain form of [`crossflow_both_mixed_ntu`] (`effectiveness`, `cr`).
    crossflow_both_mixed_ntu_u,
    crossflow_both_mixed_ntu_propagate,
    crossflow_both_mixed_ntu,
    both_mixed_forward_gradient
);
implicit2!(
    /// Uncertain form of [`crate::crossflow_inverse::crossflow_unmixed_ntu`]
    /// (`effectiveness`, `cr`).
    crossflow_unmixed_ntu_u,
    crossflow_unmixed_ntu_propagate,
    crossflow_unmixed_ntu_plain,
    crate::crossflow_unmixed::effectiveness_gradient
);

/// `counterflow_ntu` on forward-mode numbers. At `cr = 1` the plain code takes the branch
/// `NTU = w`, which has no `cr` term; the derivative there is the limit `NTU = w - w^2 d / 2`
/// (`d = 1 - cr`), so that branch keeps the slope of `cr`.
pub(crate) fn counterflow_ntu_dual(e: Dual<2>, cr: Dual<2>) -> Result<Dual<2>, Error> {
    if cr.to_f64() >= 1.0 && e.to_f64() < 1.0 {
        counterflow_ntu::<Dual<2>>(e, cr)?;
        let w = e / (Dual::<2>::ONE - e);
        let d = Dual::<2>::ONE - cr;
        let half = Dual::<2>::from_f64(0.5);
        return Ok(w - w * w * d * half);
    }
    counterflow_ntu::<Dual<2>>(e, cr)
}

fn both_mixed_forward_gradient(x: f64, cr: f64) -> Result<[f64; 2], Error> {
    let d = seed([x, cr]);
    Ok(crossflow_both_mixed_effectiveness::<Dual<2>>(d[0], d[1])?.gradient())
}

pub(crate) fn crossflow_unmixed_ntu_plain<T: Float>(e: T, cr: T) -> Result<T, Error> {
    crate::crossflow_inverse::crossflow_unmixed_ntu(e, cr)
}

/// Uncertain form of [`phase_change_ntu`] (`effectiveness`).
///
/// # Usage
///
/// Use it for `phase_change_ntu` when the inputs are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_calls::phase_change_ntu_u;
/// let r = phase_change_ntu_u(Measured::new(0.5, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`phase_change_ntu`] for the plain call, and [`phase_change_ntu_propagate`] for the gradient.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn phase_change_ntu_u<T: Float>(e: Measured<T>) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([e]);
    phase_change_ntu_propagate(v, s, None).map(|p| p.output)
}

/// The `_propagate` form of [`phase_change_ntu`]: arrays of one value and one standard
/// deviation, an optional correlation matrix, and the gradient.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `phase_change_ntu`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_calls::phase_change_ntu_propagate;
/// let _ = phase_change_ntu_propagate::<f64>;
/// ```
///
/// # See also
///
/// [`phase_change_ntu`] for the plain call, and [`phase_change_ntu_u`] for the simple form.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of the plain
/// call, or an output that has no finite single derivative.
pub fn phase_change_ntu_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<Propagated<T, 1>, UncertainError> {
    propagate_with(
        |v| phase_change_ntu::<T>(v[0]),
        |v| {
            let d = seed(v);
            phase_change_ntu::<Dual<1>>(d[0]).map(|x| x.gradient())
        },
        values,
        std_devs,
        correlation,
        [EFF],
        true,
    )
}

/// Uncertain form of [`shell_tube_max_p`] (`r`; `shell_passes` stays plain).
///
/// # Usage
///
/// Use it for `shell_tube_max_p` when the inputs are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_calls::shell_tube_max_p_u;
/// let r = shell_tube_max_p_u(Measured::new(1.0, 0.01).unwrap(), 1).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`shell_tube_max_p`] for the plain call, and [`shell_tube_max_p_propagate`] for the gradient.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn shell_tube_max_p_u<T: Float>(
    r: Measured<T>,
    shell_passes: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([r]);
    shell_tube_max_p_propagate(v, s, None, shell_passes).map(|p| p.output)
}

/// The `_propagate` form of [`shell_tube_max_p`].
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `shell_tube_max_p`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_calls::shell_tube_max_p_propagate;
/// let _ = shell_tube_max_p_propagate::<f64>;
/// ```
///
/// # See also
///
/// [`shell_tube_max_p`] for the plain call, and [`shell_tube_max_p_u`] for the simple form.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of the plain
/// call, or an output that has no finite single derivative.
pub fn shell_tube_max_p_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
    shell_passes: u32,
) -> Result<Propagated<T, 1>, UncertainError> {
    propagate_with(
        |v| shell_tube_max_p::<T>(v[0], shell_passes),
        |v| {
            let d = seed(v);
            shell_tube_max_p::<Dual<1>>(d[0], shell_passes).map(|x| x.gradient())
        },
        values,
        std_devs,
        correlation,
        [R],
        true,
    )
}

/// Uncertain form of [`shell_tube_correction_factor`] (`p`, `r`; `shell_passes` stays plain).
///
/// # Usage
///
/// Use it for `shell_tube_correction_factor` when the inputs are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_calls::shell_tube_correction_factor_u;
/// let r = shell_tube_correction_factor_u(Measured::new(0.3, 0.01).unwrap(), Measured::new(1.0, 0.01).unwrap(), 1).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`shell_tube_correction_factor`] for the plain call, and [`shell_tube_correction_factor_propagate`] for the gradient.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn shell_tube_correction_factor_u<T: Float>(
    p: Measured<T>,
    r: Measured<T>,
    shell_passes: u32,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([p, r]);
    shell_tube_correction_factor_propagate(v, s, None, shell_passes).map(|x| x.output)
}

/// The `_propagate` form of [`shell_tube_correction_factor`].
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `shell_tube_correction_factor`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_calls::shell_tube_correction_factor_propagate;
/// let _ = shell_tube_correction_factor_propagate::<f64>;
/// ```
///
/// # See also
///
/// [`shell_tube_correction_factor`] for the plain call, and [`shell_tube_correction_factor_u`] for the simple form.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of the plain
/// call, or an output that has no finite single derivative.
pub fn shell_tube_correction_factor_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
    shell_passes: u32,
) -> Result<Propagated<T, 2>, UncertainError> {
    propagate_with(
        |v| shell_tube_correction_factor::<T>(v[0], v[1], shell_passes),
        |v| {
            let d = seed(v);
            shell_tube_correction_factor::<Dual<2>>(d[0], d[1], shell_passes).map(|x| x.gradient())
        },
        values,
        std_devs,
        correlation,
        [P, R],
        true,
    )
}

/// Uncertain form of [`crossflow_both_mixed_correction_factor`] (`p`, `r`).
///
/// # Usage
///
/// Use it for `crossflow_both_mixed_correction_factor` when the inputs are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_correction_factor_u;
/// let r = crossflow_both_mixed_correction_factor_u(Measured::new(0.3, 0.01).unwrap(), Measured::new(1.0, 0.01).unwrap()).unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`crossflow_both_mixed_correction_factor`] for the plain call, and [`crossflow_both_mixed_correction_factor_propagate`] for the gradient.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn crossflow_both_mixed_correction_factor_u<T: Float>(
    p: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([p, r]);
    crossflow_both_mixed_correction_factor_propagate(v, s, None).map(|x| x.output)
}

/// The `_propagate` form of [`crossflow_both_mixed_correction_factor`]. The NTU of the
/// both-mixed arrangement comes from a root search, so its derivative is the implicit one.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `crossflow_both_mixed_correction_factor`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_correction_factor_propagate;
/// let _ = crossflow_both_mixed_correction_factor_propagate::<f64>;
/// ```
///
/// # See also
///
/// [`crossflow_both_mixed_correction_factor`] for the plain call, and [`crossflow_both_mixed_correction_factor_u`] for the simple form.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of the plain
/// call, or an output that has no finite single derivative.
pub fn crossflow_both_mixed_correction_factor_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    propagate_with(
        |v| crossflow_both_mixed_correction_factor::<T>(v[0], v[1]),
        |v| {
            // The branch of the plain formula, then the chain rule through v and cr.
            let [p, r] = seed(v);
            if p.to_f64() == 0.0 {
                return Ok([0.0, 0.0]);
            }
            let (e, cr) = if r.to_f64() <= 1.0 {
                (p, r)
            } else {
                (p * r, Dual::<2>::ONE / r)
            };
            let ntu_c = counterflow_ntu_dual(e, cr)?;
            let n = crossflow_both_mixed_ntu::<f64>(e.to_f64(), cr.to_f64())?;
            let fwd = crossflow_both_mixed_effectiveness::<Dual<2>>(
                Dual::variable(n, 0),
                Dual::variable(cr.to_f64(), 1),
            )?
            .gradient();
            // dn/de = 1 / E_n, dn/dcr = -E_cr / E_n; then through e and cr of (p, r).
            let (dn_de, dn_dcr) = (1.0 / fwd[0], -fwd[1] / fwd[0]);
            let ntu_b = Dual::<2>::from_f64(n).with_gradient([
                dn_de * e.gradient()[0] + dn_dcr * cr.gradient()[0],
                dn_de * e.gradient()[1] + dn_dcr * cr.gradient()[1],
            ]);
            Ok((ntu_c / ntu_b).gradient())
        },
        values,
        std_devs,
        correlation,
        [P, R],
        true,
    )
}

/// Uncertain form of [`correction_factor`] (`p`, `r`; `arrangement` stays plain).
///
/// # Usage
///
/// Use it for `correction_factor` when `p` and `r` are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_calls::correction_factor_u;
/// let r = correction_factor_u(
///     Arrangement::ParallelFlow,
///     Measured::new(0.3, 0.01).unwrap(),
///     Measured::new(0.5, 0.01).unwrap(),
/// )
/// .unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`correction_factor`] for the plain call, and [`correction_factor_propagate`] for the gradient.
///
/// # Errors
/// [`UncertainError`], as for the `_propagate` form.
pub fn correction_factor_u<T: Float>(
    arrangement: Arrangement,
    p: Measured<T>,
    r: Measured<T>,
) -> Result<Uncertain<T>, UncertainError> {
    let (v, s) = split([p, r]);
    correction_factor_propagate(arrangement, v, s, None).map(|x| x.output)
}

/// The `_propagate` form of [`correction_factor`]. The NTU of the unmixed and both-mixed
/// arrangements comes from a root search, so its derivative is the implicit one.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `correction_factor`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_calls::correction_factor_propagate;
/// let _ = correction_factor_propagate::<f64>;
/// ```
///
/// # See also
///
/// [`correction_factor`] for the plain call, and [`correction_factor_u`] for the simple form.
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, the error of the plain
/// call, or an output that has no finite single derivative.
pub fn correction_factor_propagate<T: Float>(
    arrangement: Arrangement,
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, UncertainError> {
    propagate_with(
        |v| correction_factor::<T>(arrangement, v[0], v[1]),
        |v| correction_factor_gradient(arrangement, v),
        values,
        std_devs,
        correlation,
        [P, R],
        true,
    )
}

/// The gradient of `correction_factor` in f64, with the branches of the plain formula.
pub(crate) fn correction_factor_gradient(
    arrangement: Arrangement,
    v: [f64; 2],
) -> Result<[f64; 2], Error> {
    let [p, r] = seed(v);
    match arrangement {
        Arrangement::ShellTube { shell_passes } => {
            return Ok(shell_tube_correction_factor::<Dual<2>>(p, r, shell_passes)?.gradient());
        }
        Arrangement::Counterflow => return Ok([0.0, 0.0]),
        _ => {}
    }
    if v[0] <= 0.0 {
        return Ok([0.0, 0.0]);
    }
    let (e, cr) = if v[1] <= 1.0 {
        (p, r)
    } else {
        (p * r, Dual::<2>::ONE / r)
    };
    let ntu_c = counterflow_ntu_dual(e, cr)?;
    let ntu_a = match arrangement {
        Arrangement::ParallelFlow => parallel_flow_ntu::<Dual<2>>(e, cr)?,
        Arrangement::CrossflowCmaxMixed => crossflow_cmax_mixed_ntu::<Dual<2>>(e, cr)?,
        Arrangement::CrossflowCminMixed => crossflow_cmin_mixed_ntu::<Dual<2>>(e, cr)?,
        _ => {
            // Cross-flow unmixed: the implicit derivative of the forward relation.
            let (ev, cv) = (e.to_f64(), cr.to_f64());
            let n = crossflow_unmixed_ntu_plain::<f64>(ev, cv)?;
            let g = crate::crossflow_unmixed::effectiveness_gradient(n, cv)?;
            let (dn_de, dn_dcr) = (1.0 / g[0], -g[1] / g[0]);
            Dual::<2>::from_f64(n).with_gradient([
                dn_de * e.gradient()[0] + dn_dcr * cr.gradient()[0],
                dn_de * e.gradient()[1] + dn_dcr * cr.gradient()[1],
            ])
        }
    };
    Ok((ntu_c / ntu_a).gradient())
}

/// The two outputs of the peak of the both-mixed cross-flow relation, each available or not.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct PeakUncertain<T> {
    /// The NTU at the peak.
    pub ntu: Field<T>,
    /// The effectiveness at the peak.
    pub effectiveness: Field<T>,
}

/// The two outputs of [`crossflow_both_mixed_peak_propagate`], each with its gradient.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub struct PeakPropagated<T> {
    /// The NTU at the peak, with its gradient.
    pub ntu: Result<Propagated<T, 1>, Unavailable>,
    /// The effectiveness at the peak, with its gradient.
    pub effectiveness: Result<Propagated<T, 1>, Unavailable>,
}

/// Uncertain form of [`crossflow_both_mixed_peak`] (`cr`).
///
/// # Usage
///
/// Use it when `cr` is a measured number. An output that has no finite derivative is
/// unavailable with a reason; the other output stays normal.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_peak_u;
/// let r = crossflow_both_mixed_peak_u(Measured::new(0.5, 0.01).unwrap()).unwrap();
/// assert!(r.ntu.is_ok());
/// ```
///
/// # See also
///
/// [`crossflow_both_mixed_peak`] for the plain call, and [`crossflow_both_mixed_peak_propagate`].
///
/// # Errors
/// [`UncertainError`] of the plain call or for a bad standard deviation.
pub fn crossflow_both_mixed_peak_u<T: Float>(
    cr: Measured<T>,
) -> Result<PeakUncertain<T>, UncertainError> {
    let (v, s) = split([cr]);
    let p = crossflow_both_mixed_peak_propagate(v, s, None)?;
    Ok(PeakUncertain {
        ntu: p.ntu.map(|x| x.output),
        effectiveness: p.effectiveness.map(|x| x.output),
    })
}

/// The `_propagate` form of [`crossflow_both_mixed_peak`]. The peak NTU is the root of
/// `peak_condition(n, cr) = 0`, so its derivative is the implicit one.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `crossflow_both_mixed_peak`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_calls::crossflow_both_mixed_peak_propagate;
/// let _ = crossflow_both_mixed_peak_propagate::<f64>;
/// ```
///
/// # See also
///
/// [`crossflow_both_mixed_peak`] for the plain call, and [`crossflow_both_mixed_peak_u`].
///
/// # Errors
/// [`UncertainError`] for a bad standard deviation or correlation matrix, or the error of the
/// plain call.
pub fn crossflow_both_mixed_peak_propagate<T: Float>(
    values: [T; 1],
    std_devs: [T; 1],
    correlation: Option<&[[T; 1]; 1]>,
) -> Result<PeakPropagated<T>, UncertainError> {
    let one = |k: usize| {
        propagate_with(
            |v| crossflow_both_mixed_peak::<T>(v[0]).map(|[n, e]| if k == 0 { n } else { e }),
            |v| {
                let [n, e] = crossflow_both_mixed_peak::<f64>(v[0])?;
                let c = peak_condition::<Dual<2>>(Dual::variable(n, 0), Dual::variable(v[0], 1))?
                    .gradient();
                let dn = -c[1] / c[0];
                if k == 0 {
                    return Ok([dn]);
                }
                let _ = e;
                let f = crossflow_both_mixed_effectiveness::<Dual<2>>(
                    Dual::variable(n, 0),
                    Dual::variable(v[0], 1),
                )?
                .gradient();
                Ok([f[0] * dn + f[1]])
            },
            values,
            std_devs,
            correlation,
            [CR],
            true,
        )
    };
    let field = |k: usize| match one(k) {
        Ok(x) => Ok(Ok(x)),
        Err(UncertainError::Unavailable(u)) => Ok(Err(u)),
        Err(e) => Err(e),
    };
    Ok(PeakPropagated {
        ntu: field(0)?,
        effectiveness: field(1)?,
    })
}
