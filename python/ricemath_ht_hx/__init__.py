# Copyright (c) 2026 Kevin J. Rice
"""Pure-Python ctypes bindings of the ricemath-ht-hx C library."""

from ricemath_ht_hx._errors import (
    HtHxError,
    InvalidInputError,
    NoConvergenceError,
    NoValueError,
    NullPointerError,
    PanicError,
    UnknownError,
)
from ricemath_ht_hx._functions import PUBLIC, Arrangement, Rating
from ricemath_ht_hx._native import LibraryNotFoundError, load

globals().update(PUBLIC)
__version__ = load().rm_hx_version().decode()
__all__ = [
    "Arrangement",
    "HtHxError",
    "InvalidInputError",
    "LibraryNotFoundError",
    "NoConvergenceError",
    "NoValueError",
    "NullPointerError",
    "PanicError",
    "Rating",
    "UnknownError",
    "__version__",
]
__all__ += list(PUBLIC)
