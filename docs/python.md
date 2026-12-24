# Python package

## Install

Install the package from PyPI:

```sh
pip install pyrmathhthx
```

```python
import pyrmathhthx
```

The package supports CPython 3.11 and later. The wheel is `cp311-abi3-<platform>`: one wheel
serves every CPython 3.11 or later on its platform. Wheels are available for Linux (x86_64,
aarch64; manylinux and musllinux), macOS (x86_64, arm64) and Windows (AMD64). A wheel has no
runtime dependency.

To build a wheel from source, install Rust and maturin, then run this command from the
repository root:

```sh
cd python && maturin build --release --offline --locked -j 2 --out ../target/wheels
pip install ../target/wheels/pyrmathhthx-*.whl
```

## Status

The `pyrmathhthx` package lives in [python/](../python/). The wheel uses the compiled pyo3
module `pyrmathhthx._native_pyo3`: maturin builds it from `python/pyo3` and packs it with the
ctypes layer (the Python files of `pyrmathhthx/`). Its runtime uses only the Python standard
library. Development checks use ruff and plain pytest, as run by the gate.

In an installed wheel, `import pyrmathhthx` uses the compiled pyo3 module
`pyrmathhthx._native_pyo3`; the ctypes layer is the fallback when that module cannot be
imported (for example the source tree on `PYTHONPATH`). The ctypes layer searches for the
C library in `RICEMATH_HT_HX_LIB`, then `_lib/` next to `_native.py`, then the checkout's
`target/release/`; the wheel holds no C library.
`.github/workflows/wheels.yml` builds the Linux (x86_64, aarch64; manylinux and
musllinux), macOS (x86_64, arm64) and Windows (AMD64) wheels with maturin-action and runs
the replay test through the pyo3 module on each. On a `py-v*` tag it publishes the wheels to PyPI by
trusted publishing, with no token and no secret; see [python-release.md](python-release.md).
`python/pyproject.toml` sets the maturin build backend with `bindings = "pyo3"`,
`module-name = "pyrmathhthx._native_pyo3"` and the pyo3 feature `abi3-py311`. To build a
wheel locally:

```sh
cd python && maturin build --release --offline --locked -j 2 --out ../target/wheels
```

The gate builds this wheel, installs it in a fresh virtual environment, checks that
`pyrmathhthx._native_pyo3` is the compiled module in use and replays
`python/tests/test_replay.py` (f64 and f32, equal bits).

## Why ctypes

The package calls the existing [C library](c-api.md) through `ctypes.CDLL`.
The ctypes layer has no formulas, compiled Python extension or numerical dependency of its own.
The C boundary calls the Rust core; Python copies its values and error details.
Build the shared C library once and use the Python source package directly.

## Setup

From the repository root, build the C library and run the example:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-ht-hx-capi
PYTHONPATH=python python3 python/examples/example.py
```

`PYTHONPATH=python` makes the source package importable. By default, importing it
loads the library from this checkout's `target/release/`: on Linux,
`libricemath_ht_hx_capi.so`; on macOS, `libricemath_ht_hx_capi.dylib`; on Windows,
`ricemath_ht_hx_capi.dll`. The filename is selected for the running platform.
To choose another shared library, set `RICEMATH_HT_HX_LIB` to its full path before
importing (this does not replace the need to put the package on the Python path):

```sh
PYTHONPATH=python RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so" python3 python/examples/example.py
```

The library is cached after loading. If no file is found, import raises
`LibraryNotFoundError`; a supplied path takes precedence over `_lib/` and `target/release/`.
Use a C library built from the same revision as the Python package.

## API

```python
import pyrmathhthx as hx

eps = hx.counterflow_effectiveness(2.0, 0.5)
rated = hx.rate(hx.Arrangement.COUNTERFLOW, 100.0, 20.0, 2.0, 3.0, 4.0)
```

Names without a suffix call the f64 C function. Each `_f32` name calls its f32
twin: inputs round to C float, and results widen exactly to Python float.
Keyword arguments are supported. Arrangement dispatchers take `shell_passes=1`
as their optional **last** Python argument; in C it follows the arrangement code.
For shell-and-tube functions without a dispatcher, the shell count is required.
The `a` parameter of `mean_temperature_difference` and `ua_from_temperatures`
is an arrangement code, like the `arrangement` parameter of the other dispatchers.

All units must be consistent: temperatures in one unit, capacity rates and UA
in the same capacity-rate units, and duty in capacity rate times temperature
difference. For example use degrees C, W/K and W. NTU, effectiveness, `cr`,
P, R and correction factor F are dimensionless. Temperature differences use
the temperature unit's scale.

The tables name every public export in `__all__`. In the function table, the
arguments apply to both precisions; each C name omits its final `out, detail`
pointers. Results are Python objects, rather than status codes or pointers.

| Python functions (f64; f32) | Python arguments | C functions (f64; f32) | Result type |
|---|---|---|---|
| `crossflow_cmax_mixed_effectiveness`, `crossflow_cmax_mixed_effectiveness_f32` | `ntu, cr` | `rm_hx_crossflow_cmax_mixed_effectiveness`, `rm_hx_crossflow_cmax_mixed_effectiveness_f32` | `float` |
| `crossflow_cmin_mixed_effectiveness`, `crossflow_cmin_mixed_effectiveness_f32` | `ntu, cr` | `rm_hx_crossflow_cmin_mixed_effectiveness`, `rm_hx_crossflow_cmin_mixed_effectiveness_f32` | `float` |
| `crossflow_both_mixed_effectiveness`, `crossflow_both_mixed_effectiveness_f32` | `ntu, cr` | `rm_hx_crossflow_both_mixed_effectiveness`, `rm_hx_crossflow_both_mixed_effectiveness_f32` | `float` |
| `crossflow_cmax_mixed_ntu`, `crossflow_cmax_mixed_ntu_f32` | `effectiveness, cr` | `rm_hx_crossflow_cmax_mixed_ntu`, `rm_hx_crossflow_cmax_mixed_ntu_f32` | `float` |
| `crossflow_cmin_mixed_ntu`, `crossflow_cmin_mixed_ntu_f32` | `effectiveness, cr` | `rm_hx_crossflow_cmin_mixed_ntu`, `rm_hx_crossflow_cmin_mixed_ntu_f32` | `float` |
| `crossflow_unmixed_effectiveness`, `crossflow_unmixed_effectiveness_f32` | `ntu, cr` | `rm_hx_crossflow_unmixed_effectiveness`, `rm_hx_crossflow_unmixed_effectiveness_f32` | `float` |
| `crossflow_unmixed_ntu`, `crossflow_unmixed_ntu_f32` | `effectiveness, cr` | `rm_hx_crossflow_unmixed_ntu`, `rm_hx_crossflow_unmixed_ntu_f32` | `float` |
| `counterflow_ntu`, `counterflow_ntu_f32` | `effectiveness, cr` | `rm_hx_counterflow_ntu`, `rm_hx_counterflow_ntu_f32` | `float` |
| `parallel_flow_ntu`, `parallel_flow_ntu_f32` | `effectiveness, cr` | `rm_hx_parallel_flow_ntu`, `rm_hx_parallel_flow_ntu_f32` | `float` |
| `phase_change_ntu`, `phase_change_ntu_f32` | `effectiveness` | `rm_hx_phase_change_ntu`, `rm_hx_phase_change_ntu_f32` | `float` |
| `shell_tube_correction_factor`, `shell_tube_correction_factor_f32` | `p, r, shell_passes` | `rm_hx_shell_tube_correction_factor`, `rm_hx_shell_tube_correction_factor_f32` | `float` |
| `shell_tube_max_p`, `shell_tube_max_p_f32` | `r, shell_passes` | `rm_hx_shell_tube_max_p`, `rm_hx_shell_tube_max_p_f32` | `float` |
| `log_mean_temperature_difference`, `log_mean_temperature_difference_f32` | `dt_a, dt_b` | `rm_hx_log_mean_temperature_difference`, `rm_hx_log_mean_temperature_difference_f32` | `float` |
| `counterflow_lmtd`, `counterflow_lmtd_f32` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | `rm_hx_counterflow_lmtd`, `rm_hx_counterflow_lmtd_f32` | `float` |
| `parallel_flow_lmtd`, `parallel_flow_lmtd_f32` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | `rm_hx_parallel_flow_lmtd`, `rm_hx_parallel_flow_lmtd_f32` | `float` |
| `p_and_r`, `p_and_r_f32` | `t_in, t_out, t_other_in, t_other_out` | `rm_hx_p_and_r`, `rm_hx_p_and_r_f32` | `tuple[float, float]` |
| `mean_temperature_difference`, `mean_temperature_difference_f32` | `a, t_hot_in, t_hot_out, t_cold_in, t_cold_out, shell_passes=1` | `rm_hx_mean_temperature_difference`, `rm_hx_mean_temperature_difference_f32` | `float` |
| `ua_from_temperatures`, `ua_from_temperatures_f32` | `a, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty, shell_passes=1` | `rm_hx_ua_from_temperatures`, `rm_hx_ua_from_temperatures_f32` | `float` |
| `shell_tube_effectiveness`, `shell_tube_effectiveness_f32` | `ntu, cr, shell_passes` | `rm_hx_shell_tube_effectiveness`, `rm_hx_shell_tube_effectiveness_f32` | `float` |
| `shell_tube_ntu`, `shell_tube_ntu_f32` | `effectiveness, cr, shell_passes` | `rm_hx_shell_tube_ntu`, `rm_hx_shell_tube_ntu_f32` | `float` |
| `series_counterflow_effectiveness`, `series_counterflow_effectiveness_f32` | `unit_effectiveness, cr, units` | `rm_hx_series_counterflow_effectiveness`, `rm_hx_series_counterflow_effectiveness_f32` | `float` |
| `series_counterflow_unit_effectiveness`, `series_counterflow_unit_effectiveness_f32` | `effectiveness, cr, units` | `rm_hx_series_counterflow_unit_effectiveness`, `rm_hx_series_counterflow_unit_effectiveness_f32` | `float` |
| `series_parallel_effectiveness`, `series_parallel_effectiveness_f32` | `unit_effectiveness, cr, units` | `rm_hx_series_parallel_effectiveness`, `rm_hx_series_parallel_effectiveness_f32` | `float` |
| `series_parallel_unit_effectiveness`, `series_parallel_unit_effectiveness_f32` | `effectiveness, cr, units` | `rm_hx_series_parallel_unit_effectiveness`, `rm_hx_series_parallel_unit_effectiveness_f32` | `float` |
| `counterflow_effectiveness`, `counterflow_effectiveness_f32` | `ntu, cr` | `rm_hx_counterflow_effectiveness`, `rm_hx_counterflow_effectiveness_f32` | `float` |
| `parallel_flow_effectiveness`, `parallel_flow_effectiveness_f32` | `ntu, cr` | `rm_hx_parallel_flow_effectiveness`, `rm_hx_parallel_flow_effectiveness_f32` | `float` |
| `phase_change_effectiveness`, `phase_change_effectiveness_f32` | `ntu` | `rm_hx_phase_change_effectiveness`, `rm_hx_phase_change_effectiveness_f32` | `float` |
| `counterflow_temperatures_at`, `counterflow_temperatures_at_f32` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | `rm_hx_counterflow_temperatures_at`, `rm_hx_counterflow_temperatures_at_f32` | `tuple[float, float]` |
| `parallel_flow_temperatures_at`, `parallel_flow_temperatures_at_f32` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | `rm_hx_parallel_flow_temperatures_at`, `rm_hx_parallel_flow_temperatures_at_f32` | `tuple[float, float]` |
| `effectiveness`, `effectiveness_f32` | `arrangement, ntu, cr, shell_passes=1` | `rm_hx_effectiveness`, `rm_hx_effectiveness_f32` | `float` |
| `rate`, `rate_f32` | `arrangement, t_hot_in, t_cold_in, c_hot, c_cold, ua, shell_passes=1` | `rm_hx_rate`, `rm_hx_rate_f32` | `Rating` |
| `ntu`, `ntu_f32` | `arrangement, effectiveness, cr, shell_passes=1` | `rm_hx_ntu`, `rm_hx_ntu_f32` | `float` |
| `size_ua`, `size_ua_f32` | `arrangement, t_hot_in, t_cold_in, c_hot, c_cold, duty, shell_passes=1` | `rm_hx_size_ua`, `rm_hx_size_ua_f32` | `float` |
| `crossflow_both_mixed_peak`, `crossflow_both_mixed_peak_f32` | `cr` | `rm_hx_crossflow_both_mixed_peak`, `rm_hx_crossflow_both_mixed_peak_f32` | `tuple[float, float]` |
| `crossflow_both_mixed_ntu`, `crossflow_both_mixed_ntu_f32` | `effectiveness, cr` | `rm_hx_crossflow_both_mixed_ntu`, `rm_hx_crossflow_both_mixed_ntu_f32` | `float` |
| `crossflow_unmixed_effectiveness_approx`, `crossflow_unmixed_effectiveness_approx_f32` | `ntu, cr` | `rm_hx_crossflow_unmixed_effectiveness_approx`, `rm_hx_crossflow_unmixed_effectiveness_approx_f32` | `float` |
| `correction_factor`, `correction_factor_f32` | `arrangement, p, r, shell_passes=1` | `rm_hx_correction_factor`, `rm_hx_correction_factor_f32` | `float` |
| `crossflow_both_mixed_correction_factor`, `crossflow_both_mixed_correction_factor_f32` | `p, r` | `rm_hx_crossflow_both_mixed_correction_factor`, `rm_hx_crossflow_both_mixed_correction_factor_f32` | `float` |
| `shell_f_p`, `shell_f_p_f32` | `ntu1, r` | `rm_hx_shell_f_p`, `rm_hx_shell_f_p_f32` | `float` |
| `shell_f_ntu1`, `shell_f_ntu1_f32` | `p, r` | `rm_hx_shell_f_ntu1`, `rm_hx_shell_f_ntu1_f32` | `float` |
| `shell_f_correction_factor`, `shell_f_correction_factor_f32` | `p, r` | `rm_hx_shell_f_correction_factor`, `rm_hx_shell_f_correction_factor_f32` | `float` |
| `shell_j_p`, `shell_j_p_f32` | `ntu1, r` | `rm_hx_shell_j_p`, `rm_hx_shell_j_p_f32` | `float` |
| `shell_j_ntu1`, `shell_j_ntu1_f32` | `p, r` | `rm_hx_shell_j_ntu1`, `rm_hx_shell_j_ntu1_f32` | `float` |
| `shell_j_correction_factor`, `shell_j_correction_factor_f32` | `p, r` | `rm_hx_shell_j_correction_factor`, `rm_hx_shell_j_correction_factor_f32` | `float` |
| `shell_x_p`, `shell_x_p_f32` | `ntu1, r` | `rm_hx_shell_x_p`, `rm_hx_shell_x_p_f32` | `float` |
| `shell_x_ntu1`, `shell_x_ntu1_f32` | `p, r` | `rm_hx_shell_x_ntu1`, `rm_hx_shell_x_ntu1_f32` | `float` |
| `shell_x_correction_factor`, `shell_x_correction_factor_f32` | `p, r` | `rm_hx_shell_x_correction_factor`, `rm_hx_shell_x_correction_factor_f32` | `float` |
| `shell_j2_p`, `shell_j2_p_f32` | `ntu1, r` | `rm_hx_shell_j2_p`, `rm_hx_shell_j2_p_f32` | `float` |
| `shell_j2_ntu1`, `shell_j2_ntu1_f32` | `p, r` | `rm_hx_shell_j2_ntu1`, `rm_hx_shell_j2_ntu1_f32` | `float` |
| `shell_j2_correction_factor`, `shell_j2_correction_factor_f32` | `p, r` | `rm_hx_shell_j2_correction_factor`, `rm_hx_shell_j2_correction_factor_f32` | `float` |

`crossflow_both_mixed_peak` returns `(ntu, effectiveness)`; its inverse selects
the rising branch below that peak. `p_and_r` returns `(p, r)`, and the two
`temperatures_at` functions return `(t_hot, t_cold)`.
`Rating` is a frozen dataclass with `duty`, `t_hot_out` and `t_cold_out` fields.
Tuple and Rating components are Python floats at either precision.

| Public name | C counterpart or meaning |
|---|---|
| `Arrangement` | Integer enum: COUNTERFLOW=0, PARALLEL_FLOW=1, SHELL_TUBE=2, CROSSFLOW_UNMIXED=3, CROSSFLOW_CMAX_MIXED=4, CROSSFLOW_CMIN_MIXED=5, CROSSFLOW_BOTH_MIXED=6 |
| `Rating` | Copied `rm_hx_rating` or `rm_hx_rating_f32` result |
| `__version__` | Version string from `rm_hx_version()` |
| `HtHxError` | Base exception for failed C calls |
| `InvalidInputError` | Kind 1, invalid input; also a ValueError |
| `NoValueError` | Kind 2, no finite value; also an ArithmeticError |
| `NoConvergenceError` | Kind 3, solver did not converge; also an ArithmeticError |
| `NullPointerError` | Kind 4, null output pointer |
| `PanicError` | Kind 5, caught core panic |
| `UnknownError` | Any other nonzero error kind |
| `LibraryNotFoundError` | OSError subclass raised when the shared library file is absent |
| `NearLimitWarning` | UserWarning given (with `warnings.warn`) when an uncertain input is near a limit; it names the input |
| `RatingU` | Result of `rate` for uncertain inputs: an uncertain number in each field; `unavailable` maps a field to its reason |
| `TupleU` | Tuple result for uncertain inputs (`p_and_r`, the peak, the temperature profiles); `unavailable` maps a position name to its reason |

Every `HtHxError` copies the following fields from the call. Nothing depends on
a later call's detail struct. The numeric detail fields below are currently
`None`: this C library sets no numeric detail bits.

| Exception field | Meaning |
|---|---|
| `status` | Original C status code |
| `kind` | Low byte, from `rm_hx_error_kind(status)` |
| `kind_name` | String from `rm_hx_error_kind_name(status)` |
| `name` | Core input name (`detail.field`), or the empty string |
| `reason` | Copied UTF-8 reason string |
| `position` | Zero-based **C** argument position, or `None` when absent |
| `expected`, `found`, `index` | Integer detail when its validity bit is set; otherwise `None` |
| `expected_value`, `found_value` | Floating detail when its validity bit is set; otherwise `None` |

The C status is `kind + 256 * (position + 1)` when it names an argument,
or just `kind` otherwise. A success returns its result directly. Signature
binding also raises Python `TypeError` for missing or extra arguments.
See the [C API](c-api.md) and [specifications](../spec/) for function domains.

## Uncertain numbers

Each function that `docs/uncertainty-scope.md` marks as in scope also takes numbers with the attributes `nominal` and `std_dev`, under the same name. The plain call is unchanged and is tried first; the package does not import an uncertainty package. Plain and uncertain arguments can be mixed; a `std_dev` of 0 is an exact input. The result is made with the operators of the caller's objects: `value + sum(g[i] * (x[i] - x[i].nominal))`, so correlations stay. If the type has a `covariance(other)` method, the correlation of two inputs goes to the C call. A `std_dev` that is negative, infinite or not a number raises an error that names `std_dev`. A corner gives `NearLimitWarning` and the std_dev `u + s`; a jump gives `None` for that field and a reason in `unavailable`. A function with no output left raises `NoValueError`. A count (`shell_passes`, `units`) must be an exact integer.

| Plain call | Uncertain call |
|---|---|
| `hx.counterflow_effectiveness(2.0, 0.5)` returns a float. | `hx.counterflow_effectiveness(ntu_u, 0.5)` returns the same value as a number of your library with the standard deviation of the result. |

Plain calls do not change.

## Threads

Calls may run concurrently. The C calculation layer has no state or stored
error. Each Python call creates its own output and detail struct, then copies
the result or error fields. `ctypes.CDLL` releases the Python interpreter lock
while executing the native function; Python argument preparation still needs
that lock. Concurrency does not imply a particular speedup.

[test_threads.py](../python/tests/test_threads.py) uses
`ThreadPoolExecutor(max_workers=8)` to run every native fixture-result row four
times. It compares every result bit, exception class, status, name and copied
detail field with a serial run, for both f64 and f32, and requires completion
within 20 seconds.

## Equal bits

Python does not recalculate any formula. The Rust core uses `libm` for
transcendental operations. For equal inputs at the selected precision, the
Python results have the same bits as the C and Rust results. An f32 result
widens to a Python float without losing its original bits; its value need not
equal the f64 result. Decimal display can hide these differences.

[test_replay.py](../python/tests/test_replay.py) reads the `R` rows emitted by
the Rust `fixture_results` example, checks all result bits and error statuses
and names, and verifies coverage of every function at both precisions.
The gate supplies `RICEMATH_HT_HX_RESULTS` with that generated result file.
It runs the package checks with:

```sh
ruff check --config tools/lint/ruff.toml python
ruff format --config tools/lint/ruff.toml --check python
mkdir -p target/python
cargo run --offline --locked -j 2 --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/python/fixture_results.tsv
PYTHONPATH=python RICEMATH_HT_HX_RESULTS="$PWD/target/python/fixture_results.tsv" python3 -m pytest -q -p no:cacheprovider python/tests
```

## Example

Run [python/examples/example.py](../python/examples/example.py) with the setup
above. It prints the same calculations as [the C example](../capi/examples/example.c),
using 15 significant digits for f64 and six for f32, and includes an invalid NTU.
[test_example.py](../python/tests/test_example.py) runs it in a subprocess and
compares its output with this nonempty block and the C document's block. It also
checks the required sections and every public name in the API tables.

<!-- expected output of python/examples/example.py -->
```text
counterflow effectiveness: 0.774600326439436
counterflow NTU: 2
shell tube effectiveness: 0.752227200587695
crossflow unmixed effectiveness: 0.732409252482147
counterflow LMTD: 60
shell tube correction factor: 0.938659599694142
rating: 110.568446559678 44.7157767201609 56.8561488532261
counterflow effectiveness f32: 0.7746
error: code=257 kind=1 name=invalid_input position=0 field=ntu reason=must be finite and at least 0
```

## The pyo3 module `pyrmathhthx._native_pyo3`

`python/pyo3` builds the extension module `pyrmathhthx._native_pyo3` (pyo3, abi3). It has every public
function of the ctypes layer, grouped by source module, in the `f64` form and the `_f32` form, with the
same parameter names, order and defaults. A C error status raises the same exception class as the
ctypes layer. The math runs with the GIL released. No public function takes a slice, so no function
reads a buffer. `import pyrmathhthx` uses the pyo3 module when it is importable, else the ctypes layer.
`python/tests/test_pyo3_functions.py` checks the names, signatures, results, error classes, stubs and
the import choice.
