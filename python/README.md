# pyrmathhthx

`pyrmathhthx` calculates the thermal performance of heat exchangers in Python.
It gives effectiveness-NTU relations, log mean temperature difference (LMTD), the LMTD correction factor, heat duty and outlet temperatures.
It is for engineers, students and programs that rate or size heat exchangers.
The package uses the effectiveness-NTU method and the LMTD method with closed-form relations.
Each function has an f64 form and an `_f32` form.

## Install

```sh
pip install pyrmathhthx
```

The package supports CPython 3.11 and later.
Each wheel is `cp311-abi3`, so one wheel serves all these Python versions on its platform.
Wheels are available for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

A wheel has no runtime dependency. It uses only the Python standard library and its compiled module.
For more, read the [install guide](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/python-notes.md).

## Example

```python
import pyrmathhthx as hx

eps = hx.counterflow_effectiveness(2.0, 0.5)
print(f"effectiveness: {eps:.6f}")

rating = hx.rate(hx.Arrangement.COUNTERFLOW, 100.0, 20.0, 2.0, 3.0, 4.0)
print(f"duty: {rating.duty:.3f}")
print(f"hot outlet: {rating.t_hot_out:.3f}")
print(f"cold outlet: {rating.t_cold_out:.3f}")

try:
    hx.counterflow_effectiveness(-1.0, 0.5)
except hx.InvalidInputError as error:
    print(f"error: {error.name}: {error.reason}")
```

Output:

```text
effectiveness: 0.774600
duty: 118.368
hot outlet: 40.816
cold outlet: 59.456
error: ntu: must be finite and at least 0
```

Use consistent units. Use one temperature unit for all temperatures.
Use the same capacity-rate unit for capacity rates and UA, for example W/K.
Duty then has the unit of capacity rate times temperature difference, for example W.
NTU, effectiveness, `cr`, P, R and the correction factor F have no dimension.

## What you can calculate

Each name below also has an `_f32` form. An `_f32` form rounds its inputs to 32-bit float.

- Rating and sizing: `rate` (heat duty and outlet temperatures), `size_ua` (UA for a given duty).
- Effectiveness and NTU for a given arrangement: `effectiveness`, `ntu`.
- Counterflow and parallel flow: `counterflow_effectiveness`, `counterflow_ntu`, `parallel_flow_effectiveness`, `parallel_flow_ntu`.
- Phase change (`cr` = 0): `phase_change_effectiveness`, `phase_change_ntu`.
- Shell and tube: `shell_tube_effectiveness`, `shell_tube_ntu`, `shell_tube_correction_factor`, `shell_tube_max_p`.
- Crossflow: `crossflow_unmixed_effectiveness`, `crossflow_unmixed_effectiveness_approx`, `crossflow_unmixed_ntu`, `crossflow_cmax_mixed_effectiveness`, `crossflow_cmax_mixed_ntu`, `crossflow_cmin_mixed_effectiveness`, `crossflow_cmin_mixed_ntu`, `crossflow_both_mixed_effectiveness`, `crossflow_both_mixed_ntu`, `crossflow_both_mixed_peak`.
- Units in series: `series_counterflow_effectiveness`, `series_counterflow_unit_effectiveness`, `series_parallel_effectiveness`, `series_parallel_unit_effectiveness`.
- Temperature differences: `log_mean_temperature_difference`, `counterflow_lmtd`, `parallel_flow_lmtd`, `mean_temperature_difference`, `ua_from_temperatures`.
- LMTD correction: `p_and_r` (the P and R ratios), `correction_factor`.
- Temperature profiles: `counterflow_temperatures_at`, `parallel_flow_temperatures_at` (hot and cold temperature at position `z`).
- Types: `Arrangement` (integer enum of the flow arrangements), `Rating` (frozen dataclass with `duty`, `t_hot_out` and `t_cold_out`), `__version__`.

The `Arrangement` values are COUNTERFLOW, PARALLEL_FLOW, SHELL_TUBE, CROSSFLOW_UNMIXED, CROSSFLOW_CMAX_MIXED, CROSSFLOW_CMIN_MIXED and CROSSFLOW_BOTH_MIXED.
The functions that take an arrangement also take `shell_passes=1` as their optional last argument.
Keyword arguments are supported.

## Errors and number types

A failed calculation raises a subclass of `HtHxError`:

| Exception | Meaning |
|---|---|
| `InvalidInputError` | An input is not valid. It is also a `ValueError`. |
| `NoValueError` | No finite value exists. It is also an `ArithmeticError`. |
| `NoConvergenceError` | The solver did not converge. It is also an `ArithmeticError`. |
| `NullPointerError` | An output pointer was null. |
| `PanicError` | The core caught a panic. |
| `UnknownError` | Any other error kind. |

Each `HtHxError` has the fields `status`, `kind`, `kind_name`, `name`, `reason` and `position`.
`name` is the name of the bad input. `reason` tells why the input is bad.
A missing or extra argument raises the Python `TypeError`.
`LibraryNotFoundError` (an `OSError`) occurs only when the package runs without its compiled module and finds no C library.

Arguments are Python `float` or `int` values.
A function without a suffix calculates in 64-bit float (f64).
An `_f32` function rounds its inputs to 32-bit float (f32) and calculates in f32.
Its result widens exactly to a Python `float`.
Functions return a `float`, a `tuple` of two floats, or a `Rating`.
All results are Python floats at both precisions.

## Accuracy

Python does not calculate a formula again: it calls the Rust core.
For equal inputs, the Python results have the same bits as the Rust and C results.
The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has 44 entries: 22 functions, each for f64 and f32.
A reference route uses mpmath at 70 digits. A second route compares with numpy and scipy float64 values.
The largest error in the report is 16.5 times the machine epsilon multiplied by the row scale.
These numbers are fixture checks, not a universal accuracy bound.
For the full API, see the [Python document](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/python.md).

## Rust core

The package calls the Rust crate [`ricemath-ht-hx`](https://crates.io/crates/ricemath-ht-hx).
The wheel holds a compiled pyo3 module of that crate.
The source code is on [GitHub](https://github.com/ricemath/ricemath-ht-hx).

## Licence

`MIT OR Apache-2.0`.
