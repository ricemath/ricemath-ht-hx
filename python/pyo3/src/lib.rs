//! The Python extension module `pyrmathhthx._native_pyo3` over `ricemath-ht-hx`.
//!
//! This part holds the exception classes. They have the names, base classes, fields and status
//! numbers of `python/pyrmathhthx/_errors.py`. A core error gets the status code of the C library
//! (`ricemath_ht_hx_capi::error_code`), and the class of the kind of that code, so the module
//! raises the class that the ctypes layer raises for the same C status.

mod functions;
mod keep;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::PyDict;
use ricemath_ht_hx::Error;
use ricemath_ht_hx_capi::{error_code, rm_hx_error_kind};

/// The Python source of the exception classes; `__name__` is the module name, so each class has
/// `__module__ == "pyrmathhthx._native_pyo3"`.
const CLASSES: &core::ffi::CStr = cr#"
import enum
from dataclasses import dataclass

POSITIONED = 256  # the lowest status that names an input
_FIELDS = ("expected", "found", "index", "expected_value", "found_value")
_KIND_NAMES = {
    0: "ok",
    1: "invalid_input",
    2: "no_value",
    3: "no_convergence",
    4: "null_pointer",
    5: "panic",
    6: "unknown_error",
}


class HtHxError(Exception):
    """Base class: one C error with its status code and detail."""

    def __init__(self, status, name="", reason=""):
        """Copy the status and the core name and reason; no number is set by this crate."""
        self.status = status
        self.kind = status & 255
        self.kind_name = _KIND_NAMES.get(self.kind, "unknown")
        self.name = name
        self.reason = reason
        self.position = (status >> 8) - 1 if status >= POSITIONED else None
        for field in _FIELDS:
            setattr(self, field, None)
        super().__init__(f"{self.kind_name}: {self.name}: {self.reason}")


class InvalidInputError(HtHxError, ValueError):
    """An input is invalid."""


class NoValueError(HtHxError, ArithmeticError):
    """No finite value exists."""


class NoConvergenceError(HtHxError, ArithmeticError):
    """The solver did not converge."""


class NullPointerError(HtHxError):
    """An output pointer is null."""


class PanicError(HtHxError):
    """A core call panicked."""


class UnknownError(HtHxError):
    """An unrecognized core error."""


class Arrangement(enum.IntEnum):
    """Arrangement codes of the C library."""

    COUNTERFLOW = 0
    PARALLEL_FLOW = 1
    SHELL_TUBE = 2
    CROSSFLOW_UNMIXED = 3
    CROSSFLOW_CMAX_MIXED = 4
    CROSSFLOW_CMIN_MIXED = 5
    CROSSFLOW_BOTH_MIXED = 6


@dataclass(frozen=True)
class Rating:
    """Heat duty and outlet temperatures (result of the rating functions)."""

    duty: float
    t_hot_out: float
    t_cold_out: float


KINDS = {
    1: InvalidInputError,
    2: NoValueError,
    3: NoConvergenceError,
    4: NullPointerError,
    5: PanicError,
}
"#;

/// The names that the module exports from [`CLASSES`].
const EXPORTS: [&str; 11] = [
    "Arrangement",
    "Rating",
    "POSITIONED",
    "HtHxError",
    "InvalidInputError",
    "NoValueError",
    "NoConvergenceError",
    "NullPointerError",
    "PanicError",
    "UnknownError",
    "KINDS",
];

/// Makes the Python exception of a core error. `inputs` are the core names of the arguments in
/// their C order; they give the position part of the status code.
///
/// # Errors
///
/// Returns the Python error of a failed lookup or call (the module is not initialized).
pub fn to_py_err(py: Python<'_>, e: &Error, inputs: &[&str]) -> PyResult<PyErr> {
    let status = error_code(e, inputs);
    let (name, reason) = match e {
        Error::InvalidInput { name, reason } => (*name, *reason),
        Error::NoValue { reason } | Error::NoConvergence { reason } => ("", *reason),
        _ => ("", ""),
    };
    let module = py.import("pyrmathhthx._native_pyo3")?;
    let kinds = module.getattr("KINDS")?;
    let class = match kinds.get_item(rm_hx_error_kind(status)) {
        Ok(class) => class,
        Err(_) => module.getattr("UnknownError")?,
    };
    let value = class.call1((status, name, reason))?;
    Ok(PyErr::from_value(value))
}

/// Test hook: raises the exception of one core error. `variant` is `invalid_input` (input name
/// `"ntu"`), `no_value` or `no_convergence`; `inputs` are the argument names in C order.
#[pyfunction]
#[pyo3(name = "_raise_error")]
fn raise_error(py: Python<'_>, variant: &str, inputs: &Bound<'_, PyAny>) -> PyResult<()> {
    let inputs: Vec<String> = inputs.extract()?;
    let e = match variant {
        "invalid_input" => Error::InvalidInput {
            name: "ntu",
            reason: "must be finite and at least 0",
        },
        "no_value" => Error::NoValue {
            reason: "no finite value",
        },
        "no_convergence" => Error::NoConvergence {
            reason: "step limit reached",
        },
        _ => return Err(PyValueError::new_err(format!("unknown variant {variant}"))),
    };
    let names: Vec<&str> = inputs.iter().map(String::as_str).collect();
    Err(to_py_err(py, &e, &names)?)
}

/// The module `pyrmathhthx._native_pyo3`.
#[cfg_attr(not(feature = "free-threaded"), pymodule(name = "_native_pyo3"))]
#[cfg_attr(
    feature = "free-threaded",
    pymodule(name = "_native_pyo3", gil_used = false)
)]
fn native_pyo3(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let py = m.py();
    let globals = PyDict::new(py);
    globals.set_item("__name__", "pyrmathhthx._native_pyo3")?;
    py.run(CLASSES, Some(&globals), None)?;
    for name in EXPORTS {
        if let Some(value) = globals.get_item(name)? {
            m.add(name, value)?;
        }
    }
    m.add_function(wrap_pyfunction!(raise_error, m)?)?;
    m.add("__version__", ricemath_ht_hx::VERSION)?;
    functions::register(m)?;
    Ok(())
}
