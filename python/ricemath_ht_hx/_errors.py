# Copyright (c) 2026 Kevin J. Rice
"""Exceptions that carry the status code and the detail of a failed C call."""

from ricemath_ht_hx._native import ErrorDetail, load

POSITIONED = 256  # the lowest status that names an input
_BITS = (
    (1, "expected"),
    (2, "found"),
    (4, "index"),
    (8, "expected_value"),
    (16, "found_value"),
)


class HtHxError(Exception):
    """Base class: one C error with its status code and detail."""

    def __init__(self, status: int, detail: ErrorDetail) -> None:
        """Copy the fields of the status and of the detail struct."""
        lib = load()
        self.status = status
        self.kind = lib.rm_hx_error_kind(status)
        self.kind_name = lib.rm_hx_error_kind_name(status).decode()
        self.name = detail.field.decode()
        self.reason = detail.reason.decode()
        self.position = (status >> 8) - 1 if status >= POSITIONED else None
        for bit, field in _BITS:
            setattr(self, field, getattr(detail, field) if detail.set & bit else None)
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


KINDS = {
    1: InvalidInputError,
    2: NoValueError,
    3: NoConvergenceError,
    4: NullPointerError,
    5: PanicError,
}


def check(code: int, detail: ErrorDetail) -> None:
    """Raise the class of the kind of `code`; do nothing for success."""
    if code != 0:
        raise KINDS.get(load().rm_hx_error_kind(code), UnknownError)(code, detail)
