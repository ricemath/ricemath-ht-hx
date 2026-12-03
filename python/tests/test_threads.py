# Copyright (c) 2026 Kevin J. Rice
"""Check concurrent calls against serial results, including error details."""

import struct
from concurrent.futures import ThreadPoolExecutor
from time import perf_counter

import ricemath_ht_hx as hx

from .test_replay import FUNCTIONS, Row, read_rows


def outcome(row: Row) -> tuple:
    """Capture every result bit or the exception class and copied details."""
    name, integers = FUNCTIONS[row.function]
    function = getattr(hx, name + ("_f32" if row.precision == "f32" else ""))
    args = [int(value) if i in integers else value for i, value in enumerate(row.args)]
    if integers == (0, 1):
        args.append(args.pop(1))
    try:
        result = function(*args)
    except hx.HtHxError as error:
        return (type(error), error.status, error.name, vars(error))
    if isinstance(result, hx.Rating):
        values = (result.duty, result.t_hot_out, result.t_cold_out)
    else:
        values = result if isinstance(result, tuple) else (result,)
    return (type(result), *(struct.pack(">d", value) for value in values))


def test_threads_equal_serial_bits() -> None:
    """Given eight threads, when every row runs four times, then serial bits match in 20 s."""
    start = perf_counter()
    rows, end = read_rows()
    assert rows
    assert len(rows) == end
    assert {(row.precision, row.function) for row in rows} == {
        (precision, index) for precision in ("f64", "f32") for index in range(len(FUNCTIONS))
    }
    serial = tuple(outcome(row) for row in rows)

    def repeat(worker: int) -> None:
        for _ in range(4):
            for index in range(worker, len(rows), 8):
                assert outcome(rows[index]) == serial[index], rows[index]

    # The C library has no state. Each call makes its own detail struct, and
    # ctypes.CDLL releases the Python interpreter lock during native calls.
    with ThreadPoolExecutor(max_workers=8) as pool:
        tuple(pool.map(repeat, range(8)))
    assert perf_counter() - start < 20, "thread replay must finish within 20 seconds"
