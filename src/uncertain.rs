//! Numbers with an uncertainty: the types of the `_u` and `_propagate` calls.
//!
//! The plain functions do not use this module. A `_u` function takes one [`Measured`] for each
//! real input and returns an [`Uncertain`] result: the value (the same bits as the plain call),
//! the standard deviation and an optional [`Warning`]. A `_propagate` function takes arrays and
//! an optional correlation matrix and also returns the gradient.
//!
//! Output variance = sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`, with `g` the partial
//! derivatives, `u` the standard deviations and `r` the correlation matrix (identity when none
//! is given). The derivatives are exact: the plain formula runs on a private forward-mode
//! number (`Dual`), and a result of a root search uses the implicit derivative.

use crate::error::Error;
use crate::float::Float;
use core::fmt;
use core::ops::{Add, Div, Mul, Neg, Sub};

/// One measured number: a value and its standard deviation (same unit as the value).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured<T> {
    value: T,
    std_dev: T,
}

impl<T: Float> Measured<T> {
    /// A measured number. The value is not checked: the function that receives it checks its
    /// range, as the plain call does.
    ///
    /// # Errors
    /// [`UncertainError::BadStdDev`] when `std_dev` is negative, infinite or NaN.
    ///
    /// # Usage
    ///
    /// Use it to build a measured number with a checked standard deviation.
    ///
    /// # See also
    ///
    /// [`Measured::exact`] for an exact number.
    ///
    /// # Examples
    /// ```
    /// use ricemath_ht_hx::uncertain::Measured;
    /// assert!(Measured::new(2.0_f64, 0.1).is_ok());
    /// assert!(Measured::new(2.0_f64, -0.1).is_err());
    /// ```
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measurednew`.
    /// - Kind: definition.
    /// - Status: complete.
    pub fn new(value: T, std_dev: T) -> Result<Self, UncertainError> {
        if std_dev.is_finite() && std_dev >= T::ZERO {
            Ok(Self { value, std_dev })
        } else {
            Err(UncertainError::BadStdDev { input: "" })
        }
    }

    /// An exact number: the standard deviation is 0.
    ///
    /// # Usage
    ///
    /// Use it to build or read a measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_hx::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`] and its other methods.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measuredexact`.
    /// - Kind: definition.
    /// - Status: complete.
    #[must_use]
    pub fn exact(value: T) -> Self {
        Self {
            value,
            std_dev: T::ZERO,
        }
    }

    /// The nominal value.
    ///
    /// # Usage
    ///
    /// Use it to build or read a measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_hx::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).value(), 2.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`] and its other methods.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - Kind: definition.
    /// - Status: complete.
    #[must_use]
    pub fn value(&self) -> T {
        self.value
    }

    /// The standard deviation.
    ///
    /// # Usage
    ///
    /// Use it to build or read a measured number.
    ///
    /// # Examples
    ///
    /// ```
    /// use ricemath_ht_hx::uncertain::Measured;
    /// assert_eq!(Measured::exact(2.0_f64).std_dev(), 0.0);
    /// ```
    ///
    /// # See also
    ///
    /// [`Measured`] and its other methods.
    ///
    /// # References
    ///
    /// - Method: `docs/methods/uncertain.md#measured-accessors`.
    /// - Kind: definition.
    /// - Status: complete.
    #[must_use]
    pub fn std_dev(&self) -> T {
        self.std_dev
    }
}

/// The kind of a warning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum WarningKind {
    /// The nominal value plus or minus 2 standard deviations leaves the range of an input.
    NearLimit,
}

/// A warning of an uncertain result: not a failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// The kind.
    pub kind: WarningKind,
    /// The name of the input.
    pub input: &'static str,
}

impl fmt::Display for Warning {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.kind {
            WarningKind::NearLimit => write!(f, "near_limit: {}", self.input),
        }
    }
}

/// An uncertain result.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Uncertain<T> {
    /// The value: the same bits as the plain result.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// A warning, when there is one.
    pub warning: Option<Warning>,
}

impl<T: fmt::Display> fmt::Display for Uncertain<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} +/- {}", self.value, self.std_dev)?;
        if let Some(w) = &self.warning {
            write!(f, " (warning: {w})")?;
        }
        Ok(())
    }
}

/// An output that has no correct standard deviation, with the reason.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unavailable {
    /// The reason.
    pub reason: &'static str,
}

impl fmt::Display for Unavailable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unavailable: {}", self.reason)
    }
}

/// One output of a function with more outputs.
pub type Field<T> = Result<Uncertain<T>, Unavailable>;

/// The error of an uncertain call.
#[derive(Debug, Clone, Copy, PartialEq)]
#[non_exhaustive]
pub enum UncertainError {
    /// A standard deviation that is negative, infinite or NaN.
    BadStdDev {
        /// The name of the input (empty when not known).
        input: &'static str,
    },
    /// A correlation matrix that is not symmetric, has a diagonal other than 1 or is not
    /// positive semidefinite.
    BadCorrelation {
        /// What is wrong.
        reason: &'static str,
    },
    /// The result has no correct standard deviation.
    Unavailable(Unavailable),
    /// The error of the plain call.
    Plain(Error),
}

impl fmt::Display for UncertainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadStdDev { input: "" } => {
                write!(f, "std_dev is negative, infinite or NaN")
            }
            Self::BadStdDev { input } => {
                write!(f, "std_dev of input `{input}` is negative, infinite or NaN")
            }
            Self::BadCorrelation { reason } => write!(f, "correlation matrix {reason}"),
            Self::Unavailable(u) => write!(f, "{u}"),
            Self::Plain(e) => write!(f, "{e}"),
        }
    }
}

impl core::error::Error for UncertainError {}

impl From<Error> for UncertainError {
    fn from(e: Error) -> Self {
        Self::Plain(e)
    }
}

/// The result of a `_propagate` form with one output.
#[derive(Debug, Clone, Copy, PartialEq)]
#[must_use]
pub struct Propagated<T, const N: usize> {
    /// The output.
    pub output: Uncertain<T>,
    /// The full partial derivatives, one for each input, also of an exact input.
    pub gradient: [T; N],
}

// ---------------------------------------------------------------------------------------
// Forward-mode number (private to the crate). It calculates in f64.

/// A value with its partial derivatives, for the exact derivative of a plain formula.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    v: f64,
    d: [f64; N],
}

impl<const N: usize> Dual<N> {
    pub(crate) fn variable(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        if let Some(x) = d.get_mut(i) {
            *x = 1.0;
        }
        Self { v, d }
    }

    fn chain(self, v: f64, slope: f64) -> Self {
        let mut d = [0.0; N];
        for (o, s) in d.iter_mut().zip(self.d) {
            *o = slope * s;
        }
        Self { v, d }
    }

    fn zip(self, o: Self, v: f64, a: f64, b: f64) -> Self {
        let mut d = [0.0; N];
        for (out, (x, y)) in d.iter_mut().zip(self.d.iter().zip(o.d.iter())) {
            *out = a * *x + b * *y;
        }
        Self { v, d }
    }
}

impl<const N: usize> PartialEq for Dual<N> {
    fn eq(&self, o: &Self) -> bool {
        self.v == o.v
    }
}
impl<const N: usize> PartialOrd for Dual<N> {
    fn partial_cmp(&self, o: &Self) -> Option<core::cmp::Ordering> {
        self.v.partial_cmp(&o.v)
    }
}
impl<const N: usize> fmt::Display for Dual<N> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.v)
    }
}
impl<const N: usize> Add for Dual<N> {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        self.zip(o, self.v + o.v, 1.0, 1.0)
    }
}
impl<const N: usize> Sub for Dual<N> {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self.zip(o, self.v - o.v, 1.0, -1.0)
    }
}
impl<const N: usize> Mul for Dual<N> {
    type Output = Self;
    fn mul(self, o: Self) -> Self {
        self.zip(o, self.v * o.v, o.v, self.v)
    }
}
impl<const N: usize> Div for Dual<N> {
    type Output = Self;
    fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        self.zip(o, q, 1.0 / o.v, -q / o.v)
    }
}
impl<const N: usize> Neg for Dual<N> {
    type Output = Self;
    fn neg(self) -> Self {
        self.chain(-self.v, -1.0)
    }
}

impl<const N: usize> crate::float::private::Sealed for Dual<N> {}

impl<const N: usize> Float for Dual<N> {
    const ZERO: Self = Self {
        v: 0.0,
        d: [0.0; N],
    };
    const ONE: Self = Self {
        v: 1.0,
        d: [0.0; N],
    };
    const TWO: Self = Self {
        v: 2.0,
        d: [0.0; N],
    };
    const HALF: Self = Self {
        v: 0.5,
        d: [0.0; N],
    };
    const PI: Self = Self {
        v: core::f64::consts::PI,
        d: [0.0; N],
    };
    const NAN: Self = Self {
        v: f64::NAN,
        d: [0.0; N],
    };
    const EPSILON: Self = Self {
        v: f64::EPSILON,
        d: [0.0; N],
    };
    const MAX: Self = Self {
        v: f64::MAX,
        d: [0.0; N],
    };
    const MIN_POSITIVE: Self = Self {
        v: f64::MIN_POSITIVE,
        d: [0.0; N],
    };
    const MANTISSA_DIGITS: u32 = 53;

    fn from_f64(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }
    fn to_f64(self) -> f64 {
        self.v
    }
    fn abs(self) -> Self {
        if self.v < 0.0 { -self } else { self }
    }
    fn min(self, o: Self) -> Self {
        if o.v < self.v || self.v.is_nan() {
            o
        } else {
            self
        }
    }
    fn max(self, o: Self) -> Self {
        if o.v > self.v || self.v.is_nan() {
            o
        } else {
            self
        }
    }
    fn sqrt(self) -> Self {
        let r = Float::sqrt(self.v);
        self.chain(r, 0.5 / r)
    }
    fn exp(self) -> Self {
        let r = Float::exp(self.v);
        self.chain(r, r)
    }
    fn exp_m1(self) -> Self {
        let r = Float::exp_m1(self.v);
        self.chain(r, Float::exp(self.v))
    }
    fn ln(self) -> Self {
        self.chain(Float::ln(self.v), 1.0 / self.v)
    }
    fn ln_1p(self) -> Self {
        self.chain(Float::ln_1p(self.v), 1.0 / (1.0 + self.v))
    }
    fn is_nan(self) -> bool {
        self.v.is_nan()
    }
    fn is_finite(self) -> bool {
        self.v.is_finite()
    }
}

// ---------------------------------------------------------------------------------------
// The core of every `_u` and `_propagate` function.

/// The range of an input: name, smallest and largest value.
pub(crate) type Limit = (&'static str, f64, f64);

/// Exact equality of two numbers (no NaN here: the matrix is checked finite first).
fn same(a: f64, b: f64) -> bool {
    a.partial_cmp(&b) == Some(core::cmp::Ordering::Equal)
}

/// A matrix cell, or 0 when the index is out of range.
fn at<const N: usize>(m: &[[f64; N]; N], i: usize, j: usize) -> f64 {
    m.get(i).and_then(|row| row.get(j)).copied().unwrap_or(0.0)
}

/// Sets a matrix cell; an index out of range changes nothing.
fn put<const N: usize>(m: &mut [[f64; N]; N], i: usize, j: usize, x: f64) {
    if let Some(c) = m.get_mut(i).and_then(|row| row.get_mut(j)) {
        *c = x;
    }
}

fn check_correlation<T: Float, const N: usize>(
    r: &[[T; N]; N],
) -> Result<[[f64; N]; N], UncertainError> {
    let mut m = [[0.0_f64; N]; N];
    for (mrow, rrow) in m.iter_mut().zip(r.iter()) {
        for (mv, rv) in mrow.iter_mut().zip(rrow.iter()) {
            *mv = rv.to_f64();
            if !mv.is_finite() {
                return Err(UncertainError::BadCorrelation {
                    reason: "has a value that is infinite or NaN",
                });
            }
        }
    }
    for i in 0..N {
        if !same(at(&m, i, i), 1.0) {
            return Err(UncertainError::BadCorrelation {
                reason: "has a diagonal other than 1",
            });
        }
        for j in 0..i {
            if !same(at(&m, i, j), at(&m, j, i)) {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not symmetric",
                });
            }
        }
    }
    // Positive semidefinite: Cholesky with a small tolerance (the matrix is at most 3 by 3).
    let tol = 1e-12;
    let mut l = [[0.0_f64; N]; N];
    for i in 0..N {
        for j in 0..=i {
            let mut s = at(&m, i, j);
            for k in 0..j {
                s -= at(&l, i, k) * at(&l, j, k);
            }
            if i == j {
                if s < -tol {
                    return Err(UncertainError::BadCorrelation {
                        reason: "is not positive semidefinite",
                    });
                }
                put(&mut l, i, i, if s > 0.0 { Float::sqrt(s) } else { 0.0 });
            } else if at(&l, j, j) > tol {
                let q = s / at(&l, j, j);
                put(&mut l, i, j, q);
            } else if s.abs() > tol.sqrt() {
                return Err(UncertainError::BadCorrelation {
                    reason: "is not positive semidefinite",
                });
            }
        }
    }
    Ok(m)
}

/// Runs a plain function on numbers, and the same formula on [`Dual`] numbers.
///
/// `plain` gives the value (so the bits equal the plain call). `grad` gives the full gradient
/// in f64. A gradient that is not finite makes the output unavailable when an input with
/// `std_dev > 0` has it (`strict`: also for an exact input, as `_propagate` promises it).
pub(crate) fn propagate_with<T: Float, const N: usize>(
    plain: impl FnOnce([T; N]) -> Result<T, Error>,
    grad: impl FnOnce([f64; N]) -> Result<[f64; N], Error>,
    values: [T; N],
    std_devs: [T; N],
    correlation: Option<&[[T; N]; N]>,
    limits: [Limit; N],
    strict: bool,
) -> Result<Propagated<T, N>, UncertainError> {
    for (sd, lim) in std_devs.iter().zip(limits.iter()) {
        if !(sd.is_finite() && *sd >= T::ZERO) {
            return Err(UncertainError::BadStdDev { input: lim.0 });
        }
    }
    let r = match correlation {
        Some(c) => Some(check_correlation(c)?),
        None => None,
    };
    let value = plain(values)?;
    let v64 = values.map(Float::to_f64);
    let g = grad(v64)?;
    let u = std_devs.map(Float::to_f64);
    for ((gi, ui), lim) in g.iter().zip(u.iter()).zip(limits.iter()) {
        if !gi.is_finite() && (strict || *ui > 0.0) {
            return Err(UncertainError::Unavailable(Unavailable { reason: lim.0 }));
        }
    }
    let mut var = 0.0;
    for (i, (gi, ui)) in g.iter().zip(u.iter()).enumerate() {
        for (j, (gj, uj)) in g.iter().zip(u.iter()).enumerate() {
            if *ui == 0.0 || *uj == 0.0 {
                continue;
            }
            let rij = r.map_or(f64::from(u8::from(i == j)), |m| at(&m, i, j));
            var += *gi * *gj * *ui * *uj * rij;
        }
    }
    let sd = if var > 0.0 { Float::sqrt(var) } else { 0.0 };
    if !sd.is_finite() {
        return Err(UncertainError::Unavailable(Unavailable {
            reason: "the standard deviation is not finite",
        }));
    }
    let mut warning = None;
    for ((vi, ui), (name, lo, hi)) in v64.iter().zip(u.iter()).zip(limits) {
        if *ui > 0.0 && (*vi - 2.0 * *ui < lo || *vi + 2.0 * *ui > hi) {
            warning = Some(Warning {
                kind: WarningKind::NearLimit,
                input: name,
            });
            break;
        }
    }
    let gradient = g.map(|x| T::from_f64(if x.is_finite() { x } else { 0.0 }));
    Ok(Propagated {
        output: Uncertain {
            value,
            std_dev: T::from_f64(sd),
            warning,
        },
        gradient,
    })
}

/// The identity correlation, from measured numbers.
pub(crate) fn split<T: Float, const N: usize>(m: [Measured<T>; N]) -> ([T; N], [T; N]) {
    (m.map(|x| x.value), m.map(|x| x.std_dev))
}

/// Seeds the inputs as [`Dual`] variables.
pub(crate) fn seed<const N: usize>(v: [f64; N]) -> [Dual<N>; N] {
    let mut i = 0;
    v.map(|x| {
        let d = Dual::variable(x, i);
        i += 1;
        d
    })
}

impl<const N: usize> Dual<N> {
    /// A number with the given partial derivatives.
    pub(crate) fn with_gradient(self, d: [f64; N]) -> Self {
        Self { v: self.v, d }
    }

    /// The partial derivatives.
    pub(crate) fn gradient(&self) -> [f64; N] {
        self.d
    }
}
