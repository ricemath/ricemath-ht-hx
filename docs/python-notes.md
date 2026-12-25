# pyrmathhthx: notes for Python users

## Number types

The standard functions take Python floats and integers.
They calculate in double precision (f64).
The functions with the suffix `_f32` round each input to single precision.
They calculate in single precision (f32).
All results are Python floats, also for `_f32`.

```python
import pyrmathhthx as hx

print(hx.counterflow_effectiveness(2.0, 0.5))
print(hx.counterflow_effectiveness(2, 0.5))
print(hx.counterflow_effectiveness_f32(2.0, 0.5))
```

## Arguments are single numbers

No function takes a list, a tuple, an `array.array` or a `memoryview`.
Each argument is one number.
The package does not use NumPy.
The compiled module raises `TypeError` for an argument that is not a number.
A count (`shell_passes` or `units`) must be an `int`.

## NaN and infinity

An input that is NaN or infinite is not valid.
The function raises `InvalidInputError`.
The error has the name of the argument in `name`.
It has the zero-based place of the argument in `position`.

```python
import math

import pyrmathhthx as hx

try:
    hx.counterflow_effectiveness(math.nan, 0.5)
except hx.InvalidInputError as error:
    print(error.name, error.position)
```

## Errors

Every failed calculation raises a subclass of `HtHxError`.
The class depends on the kind of the C status.

| Rust error | C status | Python class | Also a |
|---|---|---|---|
| `InvalidInput` | 1 | `InvalidInputError` | `ValueError` |
| `NoValue` | 2 | `NoValueError` | `ArithmeticError` |
| `NoConvergence` | 3 | `NoConvergenceError` | `ArithmeticError` |
| null pointer (C library) | 4 | `NullPointerError` | none |
| panic | 5 | `PanicError` | none |
| other error | other | `UnknownError` | none |

An error has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
It also has the fields `expected`, `found`, `index`, `expected_value` and `found_value`.
These five fields are `None` because this package sets no number detail.
For an input that has a place, `status` adds 256 times (place plus 1) to the kind.

```python
import pyrmathhthx as hx

try:
    hx.counterflow_effectiveness(-1.0, 0.5)
except hx.InvalidInputError as error:
    print(error.kind_name, error.name, error.status)
    print(isinstance(error, ValueError))
```

## Keyword arguments and defaults

Each argument has the name of the C function argument.
You can give an argument by position or by keyword.
The functions that take an arrangement also take `shell_passes` as the last argument.
Its default is 1.

```python
import pyrmathhthx as hx

print(hx.counterflow_effectiveness(ntu=2.0, cr=0.5))
print(hx.effectiveness(hx.Arrangement.SHELL_TUBE, 1.0, 0.5, shell_passes=2))
```

## Results

A function that returns one number returns a `float`.
A function that returns two numbers returns a `tuple` of two floats.
`rate` and `rate_f32` return a `Rating`.
`Rating` is a frozen dataclass, so you cannot change a field.
`Arrangement` is an `IntEnum`, so a function also takes the integer code from 0 to 6.

```python
import pyrmathhthx as hx

rating = hx.rate(hx.Arrangement.COUNTERFLOW, 100.0, 20.0, 2.0, 3.0, 4.0)
print(rating)
print(hx.p_and_r(100.0, 60.0, 20.0, 40.0))
```

## Uncertain numbers

A number with the attributes `nominal` and `std_dev` is accepted by each in-scope function under the same name.
Plain calls do not change; the plain path is tried first and the package does not import an uncertainty package.
A bad `std_dev` raises an error that names it. Near a corner or input limit the result carries a `NearLimitWarning`.
See [the uncertainty scope](uncertainty-scope.md).

## Threads and the GIL

The compiled module releases the GIL while it runs the Rust code.
The ctypes layer calls the C library through `ctypes.CDLL`, which also releases the GIL.
Each call makes its own detail structure, so threads share no state.
The tests give the same bits from 8 threads as from serial calls.

## Compiled module or ctypes layer

The wheel has a compiled pyo3 module and a ctypes layer.
The package uses the compiled module when it can import it.
Otherwise it uses the ctypes layer.
The error classes, the field names and the status codes are the same in both.
The name `pyrmathhthx._backend` is the compiled module, or `None` when the ctypes layer is in use.
The name starts with an underscore, so treat it as a tool for checks.

```python
import pyrmathhthx as hx

print(hx._backend)
```

The ctypes layer needs a C library.
To point it at a library that you built, set `RICEMATH_HT_HX_LIB`.
For the steps, see [python-install.md](python-install.md).

## Differences from the Rust API

- The Python name of a function is the name of the Rust function.
- The `f64` function has the plain name. The `f32` function has the suffix `_f32`. Rust uses one generic function.
- A Rust function that returns `[T; 2]` returns a `tuple` of two floats in Python.
- The Rust `Arrangement` enum is the Python `Arrangement` `IntEnum`. The Rust `ShellTube { shell_passes }` is the code `SHELL_TUBE` and the argument `shell_passes`.
- A Rust `Error` is an exception class of the table above.
- The package does no unit conversion. Use one temperature unit and one capacity-rate unit.

## Source package and free-threaded Python

The source package is made with `maturin sdist`. It holds the Rust sources of the core crate, `capi/` and `python/pyo3/`, and no built library; the pyo3 module links the C functions in and keeps them with `python/pyo3/src/keep.rs`, which `tools/gen_keep.py` writes from the C headers.
The ctypes layer looks for the C library last in the file of the pyo3 module, so an install from the source package needs no `_lib/` folder.
Free-threaded wheels (3.14t) are built with `--no-default-features --features free-threaded`, because PyO3 has no abi3 for the free-threaded build; the module declares `gil_used = false`.
