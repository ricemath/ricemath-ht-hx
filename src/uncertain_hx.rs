//! The `_u` and `_propagate` forms of part 2: LMTD, the shell F and H, and the shell J and X
//! functions.
//!
//! Each `_u` function takes one [`Measured`] for each real input, in the order of the plain
//! function, and returns an [`Uncertain`]. An arrangement stays a plain argument. Each
//! `_propagate` function takes arrays of values and standard deviations, an optional correlation
//! matrix, and also returns the full gradient. The value is the plain result. The derivatives
//! are exact: closed forms, the plain formula on forward-mode numbers, or the implicit derivative
//! of the equation that a root search solves.
//!
//! A seam where the formula changes (`dt_a = dt_b`, `r = 1`, `r = 2`) is a corner: the result
//! has a step of 0 (the two sides are the same function), so the result is complete and carries
//! the `near_limit` warning when the nominal point is within 2 standard deviations of it.

use crate::arrangement::Arrangement;
use crate::error::Error;
use crate::float::Float;
use crate::lmtd::{
    counterflow_lmtd, log_mean_temperature_difference, mean_temperature_difference, p_and_r,
    parallel_flow_lmtd, ua_from_temperatures,
};
use crate::shell_f_h::{
    counter_ntu_p, parallel_p, shell_f_correction_factor, shell_f_ntu1, shell_f_p,
};
use crate::shell_j_x::{
    shell_j2_correction_factor,
    j2_p, j2_peak, shell_j_correction_factor, shell_j_ntu1, shell_j_p, shell_j2_ntu1, shell_j2_p,
    shell_x_correction_factor, shell_x_ntu1, shell_x_p,
};
use crate::uncertain::{
    Dual, Limit, Measured, Propagated, Uncertain, Warning, WarningKind, propagate_with, seed, split,
};
use crate::uncertain_calls::correction_factor_gradient;

pub(crate) type Check<const N: usize> = ([f64; N], f64, &'static str, bool);

/// Adds a `near_limit` warning from linear tests: `coef . values + offset` is within 2 standard
/// deviations of 0 (a seam, `true`), or its lower side leaves 0 (a limit, `false`).
pub(crate) fn apply_checks<T: Float, const N: usize>(
    out: &mut Uncertain<T>,
    v: &[T; N],
    s: &[T; N],
    corr: Option<&[[T; N]; N]>,
    checks: &[Check<N>],
) {
    if out.warning.is_some() {
        return;
    }
    for (coef, offset, name, seam) in checks {
        let mut x = *offset;
        for (c, vi) in coef.iter().zip(v.iter()) {
            x += c * vi.to_f64();
        }
        let mut var = 0.0;
        for (i, (ci, si)) in coef.iter().zip(s.iter()).enumerate() {
            for (j, (cj, sj)) in coef.iter().zip(s.iter()).enumerate() {
                let rij = match corr {
                    Some(m) => m
                        .get(i)
                        .and_then(|row| row.get(j))
                        .map_or(0.0, |z| z.to_f64()),
                    None => f64::from(u8::from(i == j)),
                };
                var += ci * cj * si.to_f64() * sj.to_f64() * rij;
            }
        }
        let sd = if var > 0.0 { Float::sqrt(var) } else { 0.0 };
        let hit = if *seam {
            Float::abs(x) <= 2.0 * sd
        } else {
            x - 2.0 * sd < 0.0
        };
        if sd > 0.0 && hit {
            out.warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
            return;
        }
    }
}

fn scaled<const N: usize>(a: [f64; N], k: f64) -> [f64; N] {
    let mut o = a;
    for x in &mut o {
        *x *= k;
    }
    o
}

// ---------------------------------------------------------------------------------------
// Log mean.

/// The partial derivatives of the log mean `L(a, b) = (a - b) / ln(a / b)` for `a, b > 0`.
///
/// With `z = (a - b) / (a + b)` and `t = atanh z`: `L = (a + b) z / (2 t)`. The factor
/// `h(z) = z / t` and its derivative have series for small `z`, so there is no 0/0 near `a = b`.
fn log_mean_grad(a: f64, b: f64) -> [f64; 2] {
    if a.to_bits() == b.to_bits() {
        return [0.5, 0.5];
    }
    let s = a + b;
    let z = (a - b) / s;
    let t = 0.5 * Float::ln_1p(2.0 * z / (1.0 - z));
    let (h, hp) = if Float::abs(z) < 1e-2 {
        let z2 = z * z;
        (
            1.0 - z2 / 3.0 - 4.0 * z2 * z2 / 45.0,
            -2.0 * z / 3.0 - 16.0 * z2 * z / 45.0,
        )
    } else {
        (z / t, (t - z / (1.0 - z * z)) / (t * t))
    };
    [
        0.5 * h + 0.5 * s * hp * 2.0 * b / (s * s),
        0.5 * h - 0.5 * s * hp * 2.0 * a / (s * s),
    ]
}

const DT_A: Limit = ("dt_a", 0.0, f64::INFINITY);
const DT_B: Limit = ("dt_b", 0.0, f64::INFINITY);
const NO_LIMIT: [&str; 4] = ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"];

/// The `_propagate` form of [`log_mean_temperature_difference`]: arrays of values and standard
/// deviations, an optional correlation matrix, and the gradient.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for the log mean temperature
/// difference.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_hx::log_mean_temperature_difference_propagate;
/// let p = log_mean_temperature_difference_propagate([40.0, 20.0], [0.4, 0.2], None).unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`log_mean_temperature_difference`] for the plain call, and
/// [`log_mean_temperature_difference_u`] for the simple form.
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation or
/// correlation matrix, or the error of the plain call.
pub fn log_mean_temperature_difference_propagate<T: Float>(
    values: [T; 2],
    std_devs: [T; 2],
    correlation: Option<&[[T; 2]; 2]>,
) -> Result<Propagated<T, 2>, crate::uncertain::UncertainError> {
    let mut p = propagate_with(
        |v| log_mean_temperature_difference::<T>(v[0], v[1]),
        |v| Ok(log_mean_grad(v[0], v[1])),
        values,
        std_devs,
        correlation,
        [DT_A, DT_B],
        true,
    )?;
    apply_checks(
        &mut p.output,
        &values,
        &std_devs,
        correlation,
        &[([1.0, -1.0], 0.0, "dt_a", true)],
    );
    Ok(p)
}

/// Uncertain form of [`log_mean_temperature_difference`] (`dt_a`, `dt_b`).
///
/// # Usage
///
/// Use it when the end temperature differences are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_hx::log_mean_temperature_difference_u;
/// let r = log_mean_temperature_difference_u(
///     Measured::new(40.0, 0.4).unwrap(),
///     Measured::new(20.0, 0.2).unwrap(),
/// )
/// .unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`log_mean_temperature_difference`] for the plain call, and
/// [`log_mean_temperature_difference_propagate`] for the gradient.
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError), as for the `_propagate` form.
pub fn log_mean_temperature_difference_u<T: Float>(
    dt_a: Measured<T>,
    dt_b: Measured<T>,
) -> Result<Uncertain<T>, crate::uncertain::UncertainError> {
    let (v, s) = split([dt_a, dt_b]);
    log_mean_temperature_difference_propagate(v, s, None).map(|p| p.output)
}

// ---------------------------------------------------------------------------------------
// The four-temperature functions.

/// The gradient of `counterflow_lmtd` (`parallel` false) or `parallel_flow_lmtd` in f64, with
/// the order `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out`.
fn lmtd4_grad(parallel: bool, v: [f64; 4]) -> [f64; 4] {
    let [thi, tho, tci, tco] = v;
    if parallel {
        let [la, lb] = log_mean_grad(thi - tci, tho - tco);
        [la, lb, -la, -lb]
    } else {
        let [la, lb] = log_mean_grad(thi - tco, tho - tci);
        [la, lb, -lb, -la]
    }
}

/// Seam and limit checks of the end differences of the four-temperature functions.
fn end_checks(parallel: bool) -> [Check<4>; 3] {
    if parallel {
        [
            ([1.0, -1.0, -1.0, 1.0], 0.0, "t_hot_in", true),
            ([1.0, 0.0, -1.0, 0.0], 0.0, "t_hot_in", false),
            ([0.0, 1.0, 0.0, -1.0], 0.0, "t_hot_out", false),
        ]
    } else {
        [
            ([1.0, -1.0, 1.0, -1.0], 0.0, "t_hot_in", true),
            ([1.0, 0.0, 0.0, -1.0], 0.0, "t_hot_in", false),
            ([0.0, 1.0, -1.0, 0.0], 0.0, "t_hot_out", false),
        ]
    }
}

fn temperature_limits() -> [Limit; 4] {
    [
        (NO_LIMIT[0], f64::NEG_INFINITY, f64::INFINITY),
        (NO_LIMIT[1], f64::NEG_INFINITY, f64::INFINITY),
        (NO_LIMIT[2], f64::NEG_INFINITY, f64::INFINITY),
        (NO_LIMIT[3], f64::NEG_INFINITY, f64::INFINITY),
    ]
}

macro_rules! lmtd4 {
    ($u:ident, $prop:ident, $plain:ident, $parallel:expr, $what:literal) => {
        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard")]
        /// deviations, an optional correlation matrix, and the gradient (order `t_hot_in`,
        /// `t_hot_out`, `t_cold_in`, `t_cold_out`).
        ///
        /// # Usage
        ///
        /// Use it when you need the gradient or a correlation matrix.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_ht_hx::uncertain_hx::", stringify!($prop), ";")]
        #[doc = concat!(" let p = ", stringify!($prop), "([100.0, 60.0, 20.0, 50.0], [0.5; 4], None).unwrap();")]
        /// assert!(p.output.std_dev >= 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation or
        /// correlation matrix, or the error of the plain call.
        pub fn $prop<T: Float>(
            values: [T; 4],
            std_devs: [T; 4],
            correlation: Option<&[[T; 4]; 4]>,
        ) -> Result<Propagated<T, 4>, crate::uncertain::UncertainError> {
            let mut p = propagate_with(
                |v| $plain::<T>(v[0], v[1], v[2], v[3]),
                |v| Ok(lmtd4_grad($parallel, v)),
                values,
                std_devs,
                correlation,
                temperature_limits(),
                true,
            )?;
            apply_checks(&mut p.output, &values, &std_devs, correlation, &end_checks($parallel));
            Ok(p)
        }

        #[doc = concat!("Uncertain form of [`", stringify!($plain), "`]: one [`Measured`] for each")]
        /// temperature, in the order of the plain function.
        ///
        /// # Usage
        ///
        /// Use it when the temperatures are measured numbers with a standard deviation.
        ///
        /// # Examples
        ///
        /// ```
        /// use ricemath_ht_hx::uncertain::Measured;
        #[doc = concat!(" use ricemath_ht_hx::uncertain_hx::", stringify!($u), ";")]
        /// let m = |x| Measured::new(x, 0.5).unwrap();
        #[doc = concat!(" let r = ", stringify!($u), "(m(100.0), m(60.0), m(20.0), m(50.0)).unwrap();")]
        /// assert!(r.std_dev >= 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`](crate::uncertain::UncertainError), as for the `_propagate` form.
        pub fn $u<T: Float>(
            t_hot_in: Measured<T>,
            t_hot_out: Measured<T>,
            t_cold_in: Measured<T>,
            t_cold_out: Measured<T>,
        ) -> Result<Uncertain<T>, crate::uncertain::UncertainError> {
            let (v, s) = split([t_hot_in, t_hot_out, t_cold_in, t_cold_out]);
            $prop(v, s, None).map(|p| p.output)
        }
    };
}

lmtd4!(
    counterflow_lmtd_u,
    counterflow_lmtd_propagate,
    counterflow_lmtd,
    false,
    "counterflow"
);
lmtd4!(
    parallel_flow_lmtd_u,
    parallel_flow_lmtd_propagate,
    parallel_flow_lmtd,
    true,
    "parallel"
);

/// `p` and `r` of [`p_and_r`] with their gradients, in the argument order
/// `t_in`, `t_out`, `t_other_in`, `t_other_out`.
fn pr_grads(v: [f64; 4]) -> Result<(f64, f64, [f64; 4], [f64; 4]), Error> {
    let [p, r] = p_and_r::<f64>(v[0], v[1], v[2], v[3])?;
    let change = v[1] - v[0];
    let inlet = v[2] - v[0];
    let other = v[2] - v[3];
    let gp = [
        (change - inlet) / (inlet * inlet),
        1.0 / inlet,
        -change / (inlet * inlet),
        0.0,
    ];
    let gr = [
        other / (change * change),
        -other / (change * change),
        1.0 / change,
        -1.0 / change,
    ];
    Ok((p, r, gp, gr))
}

/// The `_propagate` form of [`p_and_r`]: the gradient of `p` and of `r`.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `p_and_r`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain_hx::p_and_r_propagate;
/// let [p, r] = p_and_r_propagate([20.0, 50.0, 100.0, 60.0], [0.5; 4], None).unwrap();
/// assert!(p.output.std_dev > 0.0 && r.output.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`p_and_r`] for the plain call, and [`p_and_r_u`] for the simple form.
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation or
/// correlation matrix, or the error of the plain call.
pub fn p_and_r_propagate<T: Float>(
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<[Propagated<T, 4>; 2], crate::uncertain::UncertainError> {
    let one = |k: usize| -> Result<Propagated<T, 4>, crate::uncertain::UncertainError> {
        let mut p = propagate_with(
            |v| p_and_r::<T>(v[0], v[1], v[2], v[3]).map(|[p, r]| if k == 0 { p } else { r }),
            |v| pr_grads(v).map(|(_, _, gp, gr)| if k == 0 { gp } else { gr }),
            values,
            std_devs,
            correlation,
            [
                ("t_in", f64::NEG_INFINITY, f64::INFINITY),
                ("t_out", f64::NEG_INFINITY, f64::INFINITY),
                ("t_other_in", f64::NEG_INFINITY, f64::INFINITY),
                ("t_other_out", f64::NEG_INFINITY, f64::INFINITY),
            ],
            true,
        )?;
        // `p` is in [0, 1] and `r` at least 0: the output is the quantity with the range.
        let (x, sd) = (p.output.value.to_f64(), p.output.std_dev.to_f64());
        let leaves = if k == 0 {
            x - 2.0 * sd < 0.0 || x + 2.0 * sd > 1.0
        } else {
            x - 2.0 * sd < 0.0
        };
        if sd > 0.0 && leaves {
            p.output.warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: if k == 0 { "p" } else { "r" },
            });
        }
        Ok(p)
    };
    Ok([one(0)?, one(1)?])
}

/// Uncertain form of [`p_and_r`]: `[p, r]`, each with its standard deviation.
///
/// # Usage
///
/// Use it when the temperatures are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_hx::p_and_r_u;
/// let m = |x| Measured::new(x, 0.5).unwrap();
/// let [p, r] = p_and_r_u(m(20.0), m(50.0), m(100.0), m(60.0)).unwrap();
/// assert!(p.std_dev > 0.0 && r.std_dev > 0.0);
/// ```
///
/// # See also
///
/// [`p_and_r`] for the plain call, and [`p_and_r_propagate`] for the gradient.
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError), as for the `_propagate` form.
pub fn p_and_r_u<T: Float>(
    t_in: Measured<T>,
    t_out: Measured<T>,
    t_other_in: Measured<T>,
    t_other_out: Measured<T>,
) -> Result<[Uncertain<T>; 2], crate::uncertain::UncertainError> {
    let (v, s) = split([t_in, t_out, t_other_in, t_other_out]);
    p_and_r_propagate(v, s, None).map(|[p, r]| [p.output, r.output])
}

/// The value and the gradient of the mean temperature difference, in the order `t_hot_in`,
/// `t_hot_out`, `t_cold_in`, `t_cold_out`.
fn mtd_grad(a: Arrangement, v: [f64; 4]) -> Result<(f64, [f64; 4]), Error> {
    let [thi, tho, tci, tco] = v;
    let m = mean_temperature_difference::<f64>(a, thi, tho, tci, tco)?;
    let l = counterflow_lmtd::<f64>(thi, tho, tci, tco)?;
    let (p, r, gp, gr) = pr_grads([tci, tco, thi, tho])?;
    let [fp, fr] = correction_factor_gradient(a, [p, r])?;
    let f = m / l;
    let gl = lmtd4_grad(false, v);
    // The arguments of `p_and_r` are `[t_cold_in, t_cold_out, t_hot_in, t_hot_out]`.
    let map = |g: [f64; 4]| [g[2], g[3], g[0], g[1]];
    let (gp, gr) = (map(gp), map(gr));
    let mut out = [0.0; 4];
    for (k, o) in out.iter_mut().enumerate() {
        let (dl, dp, dr) = (
            gl.get(k).copied().unwrap_or(0.0),
            gp.get(k).copied().unwrap_or(0.0),
            gr.get(k).copied().unwrap_or(0.0),
        );
        *o = f * dl + l * (fp * dp + fr * dr);
    }
    Ok((m, out))
}

/// The `_propagate` form of [`mean_temperature_difference`].
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for the mean temperature
/// difference. The arrangement stays a plain argument.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain_hx::mean_temperature_difference_propagate;
/// let p = mean_temperature_difference_propagate(
///     Arrangement::Counterflow, [100.0, 60.0, 20.0, 50.0], [0.5; 4], None,
/// )
/// .unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`mean_temperature_difference`] for the plain call, and [`mean_temperature_difference_u`].
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation or
/// correlation matrix, or the error of the plain call.
pub fn mean_temperature_difference_propagate<T: Float>(
    arrangement: Arrangement,
    values: [T; 4],
    std_devs: [T; 4],
    correlation: Option<&[[T; 4]; 4]>,
) -> Result<Propagated<T, 4>, crate::uncertain::UncertainError> {
    let mut p = propagate_with(
        |v| mean_temperature_difference::<T>(arrangement, v[0], v[1], v[2], v[3]),
        |v| mtd_grad(arrangement, v).map(|(_, g)| g),
        values,
        std_devs,
        correlation,
        temperature_limits(),
        true,
    )?;
    apply_checks(
        &mut p.output,
        &values,
        &std_devs,
        correlation,
        &end_checks(false),
    );
    Ok(p)
}

/// Uncertain form of [`mean_temperature_difference`] (the arrangement stays plain).
///
/// # Usage
///
/// Use it when the temperatures are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_hx::mean_temperature_difference_u;
/// let m = |x| Measured::new(x, 0.5).unwrap();
/// let r = mean_temperature_difference_u(Arrangement::Counterflow, m(100.0), m(60.0), m(20.0), m(50.0))
///     .unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`mean_temperature_difference`] for the plain call.
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError), as for the `_propagate` form.
pub fn mean_temperature_difference_u<T: Float>(
    arrangement: Arrangement,
    t_hot_in: Measured<T>,
    t_hot_out: Measured<T>,
    t_cold_in: Measured<T>,
    t_cold_out: Measured<T>,
) -> Result<Uncertain<T>, crate::uncertain::UncertainError> {
    let (v, s) = split([t_hot_in, t_hot_out, t_cold_in, t_cold_out]);
    mean_temperature_difference_propagate(arrangement, v, s, None).map(|p| p.output)
}

/// The `_propagate` form of [`ua_from_temperatures`]: the order of the inputs is
/// `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out`, `duty`.
///
/// # Usage
///
/// Use it when you need the gradient or a correlation matrix for `ua_from_temperatures`.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain_hx::ua_from_temperatures_propagate;
/// let p = ua_from_temperatures_propagate(
///     Arrangement::Counterflow, [100.0, 60.0, 20.0, 50.0, 500.0], [0.5; 5], None,
/// )
/// .unwrap();
/// assert!(p.output.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`ua_from_temperatures`] for the plain call, and [`ua_from_temperatures_u`].
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation or
/// correlation matrix, or the error of the plain call.
pub fn ua_from_temperatures_propagate<T: Float>(
    arrangement: Arrangement,
    values: [T; 5],
    std_devs: [T; 5],
    correlation: Option<&[[T; 5]; 5]>,
) -> Result<Propagated<T, 5>, crate::uncertain::UncertainError> {
    let mut p = propagate_with(
        |v| ua_from_temperatures::<T>(arrangement, v[0], v[1], v[2], v[3], v[4]),
        |v| {
            let t = [v[0], v[1], v[2], v[3]];
            let (m, g) = mtd_grad(arrangement, t)?;
            let duty = v[4];
            let k = -duty / (m * m);
            Ok([g[0] * k, g[1] * k, g[2] * k, g[3] * k, 1.0 / m])
        },
        values,
        std_devs,
        correlation,
        [
            temperature_limits()[0],
            temperature_limits()[1],
            temperature_limits()[2],
            temperature_limits()[3],
            ("duty", 0.0, f64::INFINITY),
        ],
        true,
    )?;
    let e = end_checks(false);
    let widen = |c: [f64; 4]| [c[0], c[1], c[2], c[3], 0.0];
    let checks: [Check<5>; 3] = [
        (widen(e[0].0), e[0].1, e[0].2, e[0].3),
        (widen(e[1].0), e[1].1, e[1].2, e[1].3),
        (widen(e[2].0), e[2].1, e[2].2, e[2].3),
    ];
    apply_checks(&mut p.output, &values, &std_devs, correlation, &checks);
    Ok(p)
}

/// Uncertain form of [`ua_from_temperatures`] (the arrangement stays plain).
///
/// # Usage
///
/// Use it when the temperatures and the duty are measured numbers with a standard deviation.
///
/// # Examples
///
/// ```
/// use ricemath_ht_hx::Arrangement;
/// use ricemath_ht_hx::uncertain::Measured;
/// use ricemath_ht_hx::uncertain_hx::ua_from_temperatures_u;
/// let m = |x| Measured::new(x, 0.5).unwrap();
/// let r = ua_from_temperatures_u(
///     Arrangement::Counterflow, m(100.0), m(60.0), m(20.0), m(50.0), m(500.0),
/// )
/// .unwrap();
/// assert!(r.std_dev >= 0.0);
/// ```
///
/// # See also
///
/// [`ua_from_temperatures`] for the plain call.
///
/// # Errors
/// [`UncertainError`](crate::uncertain::UncertainError), as for the `_propagate` form.
pub fn ua_from_temperatures_u<T: Float>(
    arrangement: Arrangement,
    t_hot_in: Measured<T>,
    t_hot_out: Measured<T>,
    t_cold_in: Measured<T>,
    t_cold_out: Measured<T>,
    duty: Measured<T>,
) -> Result<Uncertain<T>, crate::uncertain::UncertainError> {
    let (v, s) = split([t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty]);
    ua_from_temperatures_propagate(arrangement, v, s, None).map(|p| p.output)
}

// ---------------------------------------------------------------------------------------
// The shell functions.

/// `g(x) = (1 - exp(-x)) / x` of the shell F formula, and its derivative.
fn g_deriv(x: f64) -> f64 {
    if x >= 0.05 {
        return (Float::exp(-x) * (x + 1.0) - 1.0) / (x * x);
    }
    // sum over k of (-1)^k k x^(k-1) / (k + 1)!
    let (mut s, mut xp, mut fact, mut sign) = (0.0, 1.0, 2.0, -1.0);
    for k in 1_u32..=10 {
        s += sign * f64::from(k) * xp / fact;
        xp *= x;
        fact *= f64::from(k + 2);
        sign = -sign;
    }
    s
}

fn g_value(x: f64) -> f64 {
    if x < 1e-8 {
        1.0 - x * 0.5
    } else {
        -Float::exp_m1(-x) / x
    }
}

fn g_dual(x: Dual<2>) -> Dual<2> {
    let xv = x.to_f64();
    Dual::<2>::from_f64(g_value(xv)).with_gradient(scaled(x.gradient(), g_deriv(xv)))
}

/// `counter_p` on forward-mode numbers with a stable derivative of `g`.
fn counter_p_dual(ntu: Dual<2>, r: Dual<2>) -> Dual<2> {
    let one = Dual::<2>::ONE;
    if r <= one {
        let ng = ntu * g_dual(ntu * (one - r));
        ng / (one + r * ng)
    } else {
        let ng = ntu * g_dual(ntu * (r - one));
        ng / (one + ng)
    }
}

/// `j_p` on forward-mode numbers: the same formula as the plain one with [`counter_p_dual`].
fn j_p_dual(ntu: Dual<2>, r: Dual<2>) -> Dual<2> {
    let one = Dual::<2>::ONE;
    let rh = r * Dual::<2>::HALF;
    let pc = counter_p_dual(ntu, rh);
    let pp = parallel_p::<Dual<2>>(ntu, rh);
    (pc + pp * (one - rh * pc)) * Dual::<2>::HALF
}

/// `phi(z) = -ln(1 - z) / z` and its derivative.
fn phi(z: f64) -> (f64, f64) {
    if Float::abs(z) < 1e-3 {
        let (mut f, mut d, mut zp) = (0.0, 0.0, 1.0);
        for k in 0_u32..=7 {
            f += zp / f64::from(k + 1);
            d += f64::from(k + 1) * zp / f64::from(k + 2);
            zp *= z;
        }
        (f, d)
    } else {
        let f = -Float::ln_1p(-z) / z;
        (f, (1.0 / (1.0 - z) - f) / z)
    }
}

/// The value and gradient of the single-shell NTU: the closed form of `counter_ntu_p`.
fn f_ntu_grad(p: f64, r: f64) -> (f64, [f64; 2]) {
    let den = 1.0 - r * p;
    let u = p / den;
    let d = 1.0 - r;
    let (f, fp) = phi(d * u);
    let (up, ur) = (1.0 / (den * den), p * p / (den * den));
    (
        u * f,
        [f * up + u * fp * d * up, f * ur + u * fp * (d * ur - u)],
    )
}

/// The implicit derivative `[1 / P_x, -P_r / P_x]` of the solution `x` of `P(x, r) = p`.
fn implicit_grad(forward: [f64; 2]) -> [f64; 2] {
    [1.0 / forward[0], -forward[1] / forward[0]]
}

fn unmixed_ntu_grad(e: f64, c: f64) -> Result<(f64, [f64; 2]), Error> {
    let n = crate::crossflow_inverse::crossflow_unmixed_ntu::<f64>(e, c)?;
    let g = crate::crossflow_unmixed::effectiveness_gradient(n, c)?;
    Ok((n, implicit_grad(g)))
}

/// The gradient of `shell_x_p`.
fn x_p_grad(ntu1: f64, r: f64) -> Result<[f64; 2], Error> {
    if r <= 1.0 {
        return crate::crossflow_unmixed::effectiveness_gradient(ntu1, r);
    }
    let (n, c) = (ntu1 * r, 1.0 / r);
    let e = crate::crossflow_unmixed::effectiveness_gradient(n, c)?;
    let v = crate::crossflow_unmixed::crossflow_unmixed_effectiveness::<f64>(n, c)?;
    Ok([e[0], (e[0] * ntu1 - e[1] / (r * r)) / r - v / (r * r)])
}

/// The gradient of `shell_x_ntu1` (the implicit derivative of `x_p`).
fn x_ntu_grad(p: f64, r: f64) -> Result<(f64, [f64; 2]), Error> {
    if r <= 1.0 {
        return unmixed_ntu_grad(p, r);
    }
    let (n, g) = unmixed_ntu_grad(p * r, 1.0 / r)?;
    Ok((n / r, [g[0], (g[0] * p - g[1] / (r * r)) / r - n / (r * r)]))
}

fn j_ntu_grad(p: f64, r: f64) -> Result<(f64, [f64; 2]), Error> {
    let x = shell_j_ntu1::<f64>(p, r)?;
    let d = seed([x, r]);
    Ok((x, implicit_grad(j_p_dual(d[0], d[1]).gradient())))
}

fn j2_ntu_grad(p: f64, r: f64) -> Result<(f64, [f64; 2]), Error> {
    let x = shell_j2_ntu1::<f64>(p, r)?;
    let d = seed([x, r]);
    Ok((x, implicit_grad(j2_p::<Dual<2>>(d[0], d[1]).gradient())))
}

fn j_pmax(r: f64) -> f64 {
    if r < 2.0 { 2.0 / (2.0 + r) } else { 1.0 / r }
}

const NTU1: Limit = ("ntu1", 0.0, f64::INFINITY);
const R: Limit = ("r", 0.0, f64::INFINITY);

/// Defines `_propagate` and `_u` for a function of two real inputs `(a, b)`.
macro_rules! shell2 {
    (
        $u:ident, $prop:ident, $plain:ident, $a:ident, $b:ident, $ex:expr,
        limits: $limits:expr, grad: $grad:expr, seam: $seam:expr
    ) => {
        #[doc = concat!("The `_propagate` form of [`", stringify!($plain), "`]: arrays of values and standard")]
        /// deviations, an optional correlation matrix, and the gradient (order of the plain
        /// function). The gradient holds the partial derivative of every input.
        ///
        /// # Usage
        ///
        /// Use it when you need the gradient or a correlation matrix.
        ///
        /// # Examples
        ///
        /// ```
        #[doc = concat!(" use ricemath_ht_hx::uncertain_hx::", stringify!($prop), ";")]
        #[doc = concat!(" let p = ", stringify!($prop), "(", $ex, ", [0.01, 0.01], None).unwrap();")]
        /// assert!(p.output.std_dev >= 0.0);
        /// ```
        ///
        /// # See also
        ///
        /// The plain function of the same name without the suffix.
        ///
        /// # Errors
        /// [`UncertainError`](crate::uncertain::UncertainError) for a bad standard deviation or
        /// correlation matrix, the error of the plain call, or an output that has no finite
        /// single derivative.
        pub fn $prop<T: Float>(
            values: [T; 2],
            std_devs: [T; 2],
            correlation: Option<&[[T; 2]; 2]>,
        ) -> Result<Propagated<T, 2>, crate::uncertain::UncertainError> {
            let lim: fn([f64; 2]) -> [Limit; 2] = $limits;
            let mut p = propagate_with(
                |v| $plain::<T>(v[0], v[1]),
                $grad,
                values,
                std_devs,
                correlation,
                lim([values[0].to_f64(), values[1].to_f64()]),
                true,
            )?;
            let seam: Option<f64> = $seam;
            if let Some(point) = seam {
                apply_checks(
                    &mut p.output,
                    &values,
                    &std_devs,
                    correlation,
                    &[([0.0, 1.0], -point, "r", true)],
                );
            }
            Ok(p)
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
        #[doc = concat!(" use ricemath_ht_hx::uncertain_hx::", stringify!($u), ";")]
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
        /// [`UncertainError`](crate::uncertain::UncertainError), as for the `_propagate` form.
        pub fn $u<T: Float>(
            $a: Measured<T>,
            $b: Measured<T>,
        ) -> Result<Uncertain<T>, crate::uncertain::UncertainError> {
            let (v, s) = split([$a, $b]);
            $prop(v, s, None).map(|p| p.output)
        }
    };
}

fn lim_ntu_r(_: [f64; 2]) -> [Limit; 2] {
    [NTU1, R]
}
fn lim_p_r(_: [f64; 2]) -> [Limit; 2] {
    [("p", 0.0, 1.0), R]
}
fn lim_p_r_j(v: [f64; 2]) -> [Limit; 2] {
    [("p", 0.0, j_pmax(v[1])), R]
}
fn lim_p_r_x(v: [f64; 2]) -> [Limit; 2] {
    [("p", 0.0, if v[1] > 1.0 { 1.0 / v[1] } else { 1.0 }), R]
}
fn lim_j2(v: [f64; 2]) -> [Limit; 2] {
    [("ntu1", 0.0, Float::min(50.0, 60.0 / (1.0 + v[1]))), R]
}
fn lim_p_r_j2(v: [f64; 2]) -> [Limit; 2] {
    let hi = if v[1].is_finite() && v[1] >= 0.0 {
        j2_peak::<f64>(v[1]).1
    } else {
        1.0
    };
    [("p", 0.0, hi), R]
}

shell2!(shell_f_p_u, shell_f_p_propagate, shell_f_p, ntu1, r, "[2.0, 0.6]",
    limits: lim_ntu_r,
    grad: |v: [f64; 2]| {
        let d = seed(v);
        Ok(counter_p_dual(d[0], d[1]).gradient())
    },
    seam: Some(1.0));
shell2!(shell_f_ntu1_u, shell_f_ntu1_propagate, shell_f_ntu1, p, r, "[0.5, 0.6]",
    limits: lim_p_r,
    grad: |v: [f64; 2]| {
        counter_ntu_p::<f64>(v[0], v[1])?;
        Ok(f_ntu_grad(v[0], v[1]).1)
    },
    seam: Some(1.0));
shell2!(shell_f_correction_factor_u, shell_f_correction_factor_propagate,
    shell_f_correction_factor, p, r, "[0.5, 0.6]",
    limits: lim_p_r,
    grad: |v: [f64; 2]| {
        counter_ntu_p::<f64>(v[0], v[1])?;
        Ok([0.0, 0.0])
    },
    seam: None);
shell2!(shell_j_p_u, shell_j_p_propagate, shell_j_p, ntu1, r, "[1.5, 0.8]",
    limits: lim_ntu_r,
    grad: |v: [f64; 2]| {
        let d = seed(v);
        Ok(j_p_dual(d[0], d[1]).gradient())
    },
    seam: Some(2.0));
shell2!(shell_j_ntu1_u, shell_j_ntu1_propagate, shell_j_ntu1, p, r, "[0.4, 0.8]",
    limits: lim_p_r_j,
    grad: |v: [f64; 2]| j_ntu_grad(v[0], v[1]).map(|x| x.1),
    seam: Some(2.0));
shell2!(shell_j_correction_factor_u, shell_j_correction_factor_propagate,
    shell_j_correction_factor, p, r, "[0.4, 0.8]",
    limits: lim_p_r_j,
    grad: |v: [f64; 2]| ratio_grad(v[0], v[1], j_ntu_grad),
    seam: Some(2.0));
shell2!(shell_x_p_u, shell_x_p_propagate, shell_x_p, ntu1, r, "[1.5, 0.8]",
    limits: lim_ntu_r,
    grad: |v: [f64; 2]| x_p_grad(v[0], v[1]),
    seam: Some(1.0));
shell2!(shell_x_ntu1_u, shell_x_ntu1_propagate, shell_x_ntu1, p, r, "[0.4, 0.8]",
    limits: lim_p_r_x,
    grad: |v: [f64; 2]| x_ntu_grad(v[0], v[1]).map(|x| x.1),
    seam: Some(1.0));
shell2!(shell_x_correction_factor_u, shell_x_correction_factor_propagate,
    shell_x_correction_factor, p, r, "[0.4, 0.8]",
    limits: lim_p_r_x,
    grad: |v: [f64; 2]| ratio_grad(v[0], v[1], x_ntu_grad),
    seam: Some(1.0));
shell2!(shell_j2_p_u, shell_j2_p_propagate, shell_j2_p, ntu1, r, "[1.5, 0.8]",
    limits: lim_j2,
    grad: |v: [f64; 2]| {
        let d = seed(v);
        Ok(j2_p::<Dual<2>>(d[0], d[1]).gradient())
    },
    seam: None);
shell2!(shell_j2_ntu1_u, shell_j2_ntu1_propagate, shell_j2_ntu1, p, r, "[0.4, 0.8]",
    limits: lim_p_r_j2,
    grad: |v: [f64; 2]| j2_ntu_grad(v[0], v[1]).map(|x| x.1),
    seam: None);

/// An NTU function with its gradient.
type NtuGradFn = fn(f64, f64) -> Result<(f64, [f64; 2]), Error>;

/// The gradient of the correction factor `F = N_f / N` for the NTU function `other`.
fn ratio_grad(p: f64, r: f64, other: NtuGradFn) -> Result<[f64; 2], Error> {
    counter_ntu_p::<f64>(p, r)?;
    if p <= 0.0 {
        // F = 1 for every r, and the slope in p is 0 (both NTU series start x + (1 + r) x^2 / 2).
        return Ok([0.0, 0.0]);
    }
    let (nf, gf) = f_ntu_grad(p, r);
    let (n, g) = other(p, r)?;
    let k = n * n;
    Ok([(gf[0] * n - nf * g[0]) / k, (gf[1] * n - nf * g[1]) / k])
}

shell2!(shell_j2_correction_factor_u, shell_j2_correction_factor_propagate,
    shell_j2_correction_factor, p, r, "[0.4, 0.8]",
    limits: lim_p_r_j2,
    grad: |v: [f64; 2]| ratio_grad(v[0], v[1], j2_ntu_grad),
    seam: None);
