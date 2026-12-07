# Copyright (c) 2026 Kevin J. Rice
"""Bindings of ricemath-ht-hx: the pyo3 module when present, else ctypes over the C library."""

from pyrmhthx._functions import PUBLIC as _CTYPES_PUBLIC
from pyrmhthx._native import LibraryNotFoundError, load

_CLASSES = (
    "Arrangement",
    "HtHxError",
    "InvalidInputError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Rating",
    "UnknownError",
)

try:
    from pyrmhthx import _native_pyo3 as _backend
except ImportError:
    from pyrmhthx import _errors, _functions

    _backend = None
    globals().update({name: getattr(_errors, name, None) for name in _CLASSES})
    globals().update({"Arrangement": _functions.Arrangement, "Rating": _functions.Rating})
    globals().update(_CTYPES_PUBLIC)
    __version__ = load().rm_hx_version().decode()
else:
    globals().update({name: getattr(_backend, name) for name in _CLASSES})
    globals().update({name: getattr(_backend, name) for name in _CTYPES_PUBLIC})
    __version__ = _backend.__version__

__all__ = ["LibraryNotFoundError", "__version__"]
__all__.extend(_CLASSES)
__all__.extend(_CTYPES_PUBLIC)
