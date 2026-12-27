# pyrmathhthx

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
For example, you can find how much cold water warms as hot water flows past it in separate pipes.
You supply the flow conditions and the ability of the device to pass heat.
The library gives numbers that your program can use.

`pyrmathhthx` calculates the thermal performance of heat exchangers in Python.
It finds heat moved, required device size and outlet temperatures.
It uses the effectiveness-NTU method and the LMTD method.
Effectiveness is the share of possible heat moved.
NTU measures device size relative to flow capacity.
LMTD is a mean of the temperature differences at the two ends.

## Install

```sh
pip install pyrmathhthx
```

The package supports CPython 3.11 and later.
One wheel serves all supported Python versions on its platform.
Wheels are available for these platforms:

- Linux x86_64 and aarch64 (manylinux and musllinux)
- macOS x86_64 and arm64
- Windows AMD64

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | wheels (abi3) | on PyPI |
| Any platform with Rust (for example FreeBSD, riscv64, ppc64le) | source package | not on PyPI yet |
| Free-threaded Python 3.14t (Linux, macOS, Windows) | wheels without abi3 | built by the workflow, not on PyPI yet |

A wheel has no runtime dependency. It uses only the Python standard library and the installed package.
For more, read the [install guide](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/python-notes.md).

Import the package as `hx`:

```python
import pyrmathhthx as hx

print(hx.__version__)
```

Output:

```text
0.1.2
```

## Quick start

This complete program finds a heat share and then rates a device.
Heat duty is heat moved per second.
To rate a device is to find its duty and outlet temperatures for a known size.
The example uses °C, W/K and W.

```python
import pyrmathhthx as hx

eps = hx.counterflow_effectiveness(2.0, 0.5)
print(f"effectiveness: {eps:.6f}")

rating = hx.rate(hx.Arrangement.COUNTERFLOW, 100.0, 20.0, 2.0, 3.0, 4.0)
print(f"duty: {rating.duty:.3f}")
print(f"hot outlet: {rating.t_hot_out:.3f}")
print(f"cold outlet: {rating.t_cold_out:.3f}")
```

Output:

```text
effectiveness: 0.774600
duty: 118.368
hot outlet: 40.816
cold outlet: 59.456
```

This complete program shows how to catch a bad input.
A negative NTU is not valid.

```python
import pyrmathhthx as hx

try:
    hx.counterflow_effectiveness(-1.0, 0.5)
except hx.InvalidInputError as error:
    print(f"error: {error.name}: {error.reason}")
```

Output:

```text
error: ntu: must be finite and at least 0
```

Use consistent units. Use one temperature unit for all temperatures.
Use the same capacity-rate unit for capacity rates and UA, for example W/K.
Duty then has the unit of capacity rate times temperature difference, for example W.
The package does not convert units.

## Functions

Words used below:

- A **stream** is one flow of liquid or gas. Its **inlet** is where it enters. Its **outlet** is where it leaves.
- A **heat capacity rate** is the heat needed per second to warm a stream by one degree, in W/K.
- **Cmin** and **Cmax** are the smaller and larger heat capacity rates. The ratio `cr` is Cmin / Cmax.
- **Conductance (UA)** measures the ability of the whole device to pass heat, in W/K.
- **NTU**, the number of transfer units, is UA / Cmin. It measures device size and has no unit.
- **Effectiveness** is actual duty divided by the largest possible duty for the inlet conditions. It has no unit.
- **Counterflow** means the streams move in opposite directions. **Parallel flow** means they move in the same direction.
- **Crossflow** means the streams cross. A **mixed** stream can mix across its width. An **unmixed** stream stays in separate channels.
- **Phase change** means boiling or condensation at a fixed temperature in this model.
- A **shell** is a casing around tubes. A **pass** is one passage through it. Each shell here has one shell pass and an even number of tube passes.
- **Series** means equal units connected in turn. The two streams can pass through them in the same or opposite order.
- **LMTD** is the log mean temperature difference. This mean accounts for how the end differences change through the device.
- **F** is the factor that adjusts counterflow LMTD for another arrangement.
- **P** is a chosen stream's temperature change divided by the other inlet temperature minus its own inlet temperature.
- **R** is `(t_other_in - t_other_out) / (t_out - t_in)`. It is positive when one stream warms as the other cools.
- A **finite** number is neither infinity nor NaN (an undefined number).
- A **solver** tries successive values to find an answer. A **peak** is the highest value of a curve.
- An **exponential** and a **natural logarithm** are inverse operations based on the number e, about 2.718.

`Arrangement` is a named set of whole-number codes (an integer enum). Select one of these values with the `hx.Arrangement.` prefix:
COUNTERFLOW, PARALLEL_FLOW, SHELL_TUBE, CROSSFLOW_UNMIXED,
CROSSFLOW_CMAX_MIXED, CROSSFLOW_CMIN_MIXED or CROSSFLOW_BOTH_MIXED.
Functions with an arrangement take an optional last argument `shell_passes=1`.
This count applies only to SHELL_TUBE. In the other shell-and-tube functions the count is required.
Keyword arguments are supported.

Each section includes the `_f32` form. The signatures use `...` to stand for the function body.
See Number types for rounding rules.
All functions can raise `TypeError` (a built-in exception) for missing, extra or wrong argument types.
The Errors section describes unexpected failures shared by all calls.

| Calculation | Functions |
|---|---|
| Rating and sizing | [`rate`](#rate), [`rate_f32`](#rate), [`size_ua`](#size_ua), [`size_ua_f32`](#size_ua), [`effectiveness`](#effectiveness), [`effectiveness_f32`](#effectiveness), [`ntu`](#ntu), [`ntu_f32`](#ntu) |
| Counterflow and parallel flow | [`counterflow_effectiveness`](#counterflow_effectiveness), [`counterflow_effectiveness_f32`](#counterflow_effectiveness), [`parallel_flow_effectiveness`](#parallel_flow_effectiveness), [`parallel_flow_effectiveness_f32`](#parallel_flow_effectiveness), [`counterflow_ntu`](#counterflow_ntu), [`counterflow_ntu_f32`](#counterflow_ntu), [`parallel_flow_ntu`](#parallel_flow_ntu), [`parallel_flow_ntu_f32`](#parallel_flow_ntu), [`counterflow_temperatures_at`](#counterflow_temperatures_at), [`counterflow_temperatures_at_f32`](#counterflow_temperatures_at), [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at), [`parallel_flow_temperatures_at_f32`](#parallel_flow_temperatures_at), [`counterflow_lmtd`](#counterflow_lmtd), [`counterflow_lmtd_f32`](#counterflow_lmtd), [`parallel_flow_lmtd`](#parallel_flow_lmtd), [`parallel_flow_lmtd_f32`](#parallel_flow_lmtd) |
| Phase change | [`phase_change_effectiveness`](#phase_change_effectiveness), [`phase_change_effectiveness_f32`](#phase_change_effectiveness), [`phase_change_ntu`](#phase_change_ntu), [`phase_change_ntu_f32`](#phase_change_ntu) |
| Shell and tube | [`shell_tube_effectiveness`](#shell_tube_effectiveness), [`shell_tube_effectiveness_f32`](#shell_tube_effectiveness), [`shell_tube_ntu`](#shell_tube_ntu), [`shell_tube_ntu_f32`](#shell_tube_ntu), [`shell_tube_correction_factor`](#shell_tube_correction_factor), [`shell_tube_correction_factor_f32`](#shell_tube_correction_factor), [`shell_tube_max_p`](#shell_tube_max_p), [`shell_tube_max_p_f32`](#shell_tube_max_p) |
| Crossflow | [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness), [`crossflow_unmixed_effectiveness_f32`](#crossflow_unmixed_effectiveness), [`crossflow_unmixed_effectiveness_approx`](#crossflow_unmixed_effectiveness_approx), [`crossflow_unmixed_effectiveness_approx_f32`](#crossflow_unmixed_effectiveness_approx), [`crossflow_cmax_mixed_effectiveness`](#crossflow_cmax_mixed_effectiveness), [`crossflow_cmax_mixed_effectiveness_f32`](#crossflow_cmax_mixed_effectiveness), [`crossflow_cmin_mixed_effectiveness`](#crossflow_cmin_mixed_effectiveness), [`crossflow_cmin_mixed_effectiveness_f32`](#crossflow_cmin_mixed_effectiveness), [`crossflow_both_mixed_effectiveness`](#crossflow_both_mixed_effectiveness), [`crossflow_both_mixed_effectiveness_f32`](#crossflow_both_mixed_effectiveness), [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu), [`crossflow_unmixed_ntu_f32`](#crossflow_unmixed_ntu), [`crossflow_cmax_mixed_ntu`](#crossflow_cmax_mixed_ntu), [`crossflow_cmax_mixed_ntu_f32`](#crossflow_cmax_mixed_ntu), [`crossflow_cmin_mixed_ntu`](#crossflow_cmin_mixed_ntu), [`crossflow_cmin_mixed_ntu_f32`](#crossflow_cmin_mixed_ntu), [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu), [`crossflow_both_mixed_ntu_f32`](#crossflow_both_mixed_ntu), [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak), [`crossflow_both_mixed_peak_f32`](#crossflow_both_mixed_peak) |
| Correction factors F, J and X | [`crossflow_both_mixed_correction_factor`](#crossflow_both_mixed_correction_factor), [`crossflow_both_mixed_correction_factor_f32`](#crossflow_both_mixed_correction_factor), [`shell_f_p`](#shell_f_p), [`shell_f_p_f32`](#shell_f_p), [`shell_f_ntu1`](#shell_f_ntu1), [`shell_f_ntu1_f32`](#shell_f_ntu1), [`shell_f_correction_factor`](#shell_f_correction_factor), [`shell_f_correction_factor_f32`](#shell_f_correction_factor), [`shell_j_p`](#shell_j_p), [`shell_j_p_f32`](#shell_j_p), [`shell_j_ntu1`](#shell_j_ntu1), [`shell_j_ntu1_f32`](#shell_j_ntu1), [`shell_j_correction_factor`](#shell_j_correction_factor), [`shell_j_correction_factor_f32`](#shell_j_correction_factor), [`shell_x_p`](#shell_x_p), [`shell_x_p_f32`](#shell_x_p), [`shell_x_ntu1`](#shell_x_ntu1), [`shell_x_ntu1_f32`](#shell_x_ntu1), [`shell_x_correction_factor`](#shell_x_correction_factor), [`shell_x_correction_factor_f32`](#shell_x_correction_factor), [`shell_j2_p`](#shell_j2_p), [`shell_j2_p_f32`](#shell_j2_p), [`shell_j2_ntu1`](#shell_j2_ntu1), [`shell_j2_ntu1_f32`](#shell_j2_ntu1), [`shell_j2_correction_factor`](#shell_j2_correction_factor), [`shell_j2_correction_factor_f32`](#shell_j2_correction_factor) |
| Units in series | [`series_counterflow_effectiveness`](#series_counterflow_effectiveness), [`series_counterflow_effectiveness_f32`](#series_counterflow_effectiveness), [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness), [`series_counterflow_unit_effectiveness_f32`](#series_counterflow_unit_effectiveness), [`series_parallel_effectiveness`](#series_parallel_effectiveness), [`series_parallel_effectiveness_f32`](#series_parallel_effectiveness), [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness), [`series_parallel_unit_effectiveness_f32`](#series_parallel_unit_effectiveness) |
| Temperature differences | [`log_mean_temperature_difference`](#log_mean_temperature_difference), [`log_mean_temperature_difference_f32`](#log_mean_temperature_difference), [`mean_temperature_difference`](#mean_temperature_difference), [`mean_temperature_difference_f32`](#mean_temperature_difference), [`ua_from_temperatures`](#ua_from_temperatures), [`ua_from_temperatures_f32`](#ua_from_temperatures), [`p_and_r`](#p_and_r), [`p_and_r_f32`](#p_and_r), [`correction_factor`](#correction_factor), [`correction_factor_f32`](#correction_factor) |

Not in this language: `p_and_r_batch`, `abs`, `exp`, `exp_m1`, `from_f64`, `is_finite`, `is_nan`, `ln`, `ln_1p`, `max`, `min`, `sqrt`, `to_f64`, `phase_change_ntu_u`, `phase_change_ntu_propagate`, `shell_tube_max_p_u`, `shell_tube_max_p_propagate`, `shell_tube_correction_factor_u`, `shell_tube_correction_factor_propagate`, `crossflow_both_mixed_correction_factor_u`, `crossflow_both_mixed_correction_factor_propagate`, `crossflow_both_mixed_peak_u`, `crossflow_both_mixed_peak_propagate`, `correction_factor_u`, `correction_factor_propagate`., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.
Python supplies its own number operations.

### counterflow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Call:**

```python-signature
def counterflow_effectiveness(ntu: float, cr: float) -> float: ...
def counterflow_effectiveness_f32(ntu: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.counterflow_effectiveness(2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.774600
```

**Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### parallel_flow_effectiveness

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Call:**

```python-signature
def parallel_flow_effectiveness(ntu: float, cr: float) -> float: ...
def parallel_flow_effectiveness_f32(ntu: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.parallel_flow_effectiveness(2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.633475
```

**Method:** Uses the parallel-flow exponential relation.

### phase_change_effectiveness

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Call:**

```python-signature
def phase_change_effectiveness(ntu: float) -> float: ...
def phase_change_effectiveness_f32(ntu: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.phase_change_effectiveness(2.0)
print(f"{value:.6f}")
```

Output:

```text
0.864665
```

**Method:** Uses the zero-capacity-ratio exponential relation.

### shell_tube_effectiveness

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Call:**

```python-signature
def shell_tube_effectiveness(ntu: float, cr: float, shell_passes: int) -> float: ...
def shell_tube_effectiveness_f32(ntu: float, cr: float, shell_passes: int) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_tube_effectiveness(2.0, 0.5, 2)
print(f"{value:.6f}")
```

Output:

```text
0.752227
```

**Method:** Computes one shell and combines equal shells in counterflow series.

### crossflow_unmixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Call:**

```python-signature
def crossflow_unmixed_effectiveness(ntu: float, cr: float) -> float: ...
def crossflow_unmixed_effectiveness_f32(ntu: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite in [0, 1000000]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_unmixed_effectiveness(2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.732409
```

**Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### crossflow_unmixed_effectiveness_approx

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Call:**

```python-signature
def crossflow_unmixed_effectiveness_approx(ntu: float, cr: float) -> float: ...
def crossflow_unmixed_effectiveness_approx_f32(ntu: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_unmixed_effectiveness_approx(2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.738758
```

**Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### crossflow_cmax_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Call:**

```python-signature
def crossflow_cmax_mixed_effectiveness(ntu: float, cr: float) -> float: ...
def crossflow_cmax_mixed_effectiveness_f32(ntu: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_cmax_mixed_effectiveness(2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.702013
```

**Method:** Uses the Cmax-mixed exponential relation.

### crossflow_cmin_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Call:**

```python-signature
def crossflow_cmin_mixed_effectiveness(ntu: float, cr: float) -> float: ...
def crossflow_cmin_mixed_effectiveness_f32(ntu: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_cmin_mixed_effectiveness(2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.717546
```

**Method:** Uses the Cmin-mixed exponential relation.

### crossflow_both_mixed_effectiveness

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Call:**

```python-signature
def crossflow_both_mixed_effectiveness(ntu: float, cr: float) -> float: ...
def crossflow_both_mixed_effectiveness_f32(ntu: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_both_mixed_effectiveness(2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.690843
```

**Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### counterflow_ntu

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Call:**

```python-signature
def counterflow_ntu(effectiveness: float, cr: float) -> float: ...
def counterflow_ntu_f32(effectiveness: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness is 1. Choose a smaller heat share. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.counterflow_ntu(0.5, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.810930
```

**Method:** Uses the inverse counterflow relation with a logarithm.

### parallel_flow_ntu

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Call:**

```python-signature
def parallel_flow_ntu(effectiveness: float, cr: float) -> float: ...
def parallel_flow_ntu_f32(effectiveness: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness is at or above `1 / (1 + cr)`. Choose a smaller heat share. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.parallel_flow_ntu(0.5, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.924196
```

**Method:** Uses the inverse parallel-flow logarithmic relation.

### phase_change_ntu

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Call:**

```python-signature
def phase_change_ntu(effectiveness: float) -> float: ...
def phase_change_ntu_f32(effectiveness: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness is 1. Choose a smaller heat share. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.phase_change_ntu(0.5)
print(f"{value:.6f}")
```

Output:

```text
0.693147
```

**Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### shell_tube_ntu

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Call:**

```python-signature
def shell_tube_ntu(effectiveness: float, cr: float, shell_passes: int) -> float: ...
def shell_tube_ntu_f32(effectiveness: float, cr: float, shell_passes: int) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness reaches the shell limit. Choose a smaller heat share or more shells. The limit is the forward effectiveness as NTU grows without bound. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_tube_ntu(0.5, 0.5, 2)
print(f"{value:.6f}")
```

Output:

```text
0.822347
```

**Method:** Undoes the shell combination and then the one-shell relation.

### crossflow_unmixed_ntu

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Call:**

```python-signature
def crossflow_unmixed_ntu(effectiveness: float, cr: float) -> float: ...
def crossflow_unmixed_ntu_f32(effectiveness: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness is 1, or, for positive `cr`, reaches the forward value at NTU 1000000. Reduce the target. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_unmixed_ntu(0.5, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.845913
```

**Method:** Solves the exact forward series for NTU within its input limit.

### crossflow_cmax_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Call:**

```python-signature
def crossflow_cmax_mixed_ntu(effectiveness: float, cr: float) -> float: ...
def crossflow_cmax_mixed_ntu_f32(effectiveness: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness reaches `(1 - exp(-cr)) / cr`, with limit 1 at zero `cr`. Reduce the target. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_cmax_mixed_ntu(0.5, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.856523
```

**Method:** Uses the inverse Cmax-mixed logarithmic relation.

### crossflow_cmin_mixed_ntu

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Call:**

```python-signature
def crossflow_cmin_mixed_ntu(effectiveness: float, cr: float) -> float: ...
def crossflow_cmin_mixed_ntu_f32(effectiveness: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness reaches `1 - exp(-1 / cr)`, with limit 1 at zero `cr`. Reduce the target. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_cmin_mixed_ntu(0.5, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.851051
```

**Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### crossflow_both_mixed_ntu

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Call:**

```python-signature
def crossflow_both_mixed_ntu(effectiveness: float, cr: float) -> float: ...
def crossflow_both_mixed_ntu_f32(effectiveness: float, cr: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `float`. NTU, with no unit; multiply by Cmin to obtain conductance.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Effectiveness reaches the peak at positive `cr`, or equals 1 at zero `cr`. Reduce the target. This inverse selects the smaller NTU below the peak. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_both_mixed_ntu(0.5, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.861161
```

**Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### crossflow_both_mixed_peak

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Call:**

```python-signature
def crossflow_both_mixed_peak(cr: float) -> tuple[float, float]: ...
def crossflow_both_mixed_peak_f32(cr: float) -> tuple[float, float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |

**Result:** `tuple[float, float]`. Tuple `(ntu_at_peak, effectiveness_at_peak)`. Both fields have no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): At zero `cr`, no finite peak exists. Use a positive capacity ratio. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

first, second = hx.crossflow_both_mixed_peak(0.5)
print(f"{first:.6f}, {second:.6f}")
```

Output:

```text
4.102765, 0.742486
```

**Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### series_counterflow_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Call:**

```python-signature
def series_counterflow_effectiveness(unit_effectiveness: float, cr: float, units: int) -> float: ...
def series_counterflow_effectiveness_f32(
    unit_effectiveness: float, cr: float, units: int
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | `float` | no unit | one-unit effectiveness | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `units` | `int` | count, no unit | number of equal units | integer in 1..=4294967295. |

**Result:** `float`. Effectiveness of the group, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.series_counterflow_effectiveness(0.4, 0.5, 3)
print(f"{value:.6f}")
```

Output:

```text
0.732673
```

**Method:** Uses the counterflow series combination.

### series_counterflow_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Call:**

```python-signature
def series_counterflow_unit_effectiveness(effectiveness: float, cr: float, units: int) -> float: ...
def series_counterflow_unit_effectiveness_f32(
    effectiveness: float, cr: float, units: int
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | whole-group effectiveness | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `units` | `int` | count, no unit | number of equal units | integer in 1..=4294967295. |

**Result:** `float`. Effectiveness of one unit, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.series_counterflow_unit_effectiveness(0.5, 0.5, 3)
print(f"{value:.6f}")
```

Output:

```text
0.224463
```

**Method:** Uses the counterflow series combination in reverse.

### series_parallel_effectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Call:**

```python-signature
def series_parallel_effectiveness(unit_effectiveness: float, cr: float, units: int) -> float: ...
def series_parallel_effectiveness_f32(
    unit_effectiveness: float, cr: float, units: int
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | `float` | no unit | one-unit effectiveness | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `units` | `int` | count, no unit | number of equal units | integer in 1..=4294967295. |

**Result:** `float`. Effectiveness of the group, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): One-unit effectiveness reaches `1 / (1 + cr)`. Reduce it. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.series_parallel_effectiveness(0.4, 0.5, 3)
print(f"{value:.6f}")
```

Output:

```text
0.624000
```

**Method:** Uses the parallel series combination.

### series_parallel_unit_effectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Call:**

```python-signature
def series_parallel_unit_effectiveness(effectiveness: float, cr: float, units: int) -> float: ...
def series_parallel_unit_effectiveness_f32(
    effectiveness: float, cr: float, units: int
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `float` | no unit | whole-group effectiveness | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `units` | `int` | count, no unit | number of equal units | integer in 1..=4294967295. |

**Result:** `float`. Effectiveness of one unit, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Group effectiveness reaches `1 / (1 + cr)`. Reduce it. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.series_parallel_unit_effectiveness(0.5, 0.5, 3)
print(f"{value:.6f}")
```

Output:

```text
0.246693
```

**Method:** Uses the parallel series combination in reverse.

### counterflow_temperatures_at

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Call:**

```python-signature
def counterflow_temperatures_at(
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
def counterflow_temperatures_at_f32(
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in`. |
| `c_hot` | `float` | W/K | hot heat capacity rate | finite and greater than 0. |
| `c_cold` | `float` | W/K | cold heat capacity rate | finite and greater than 0. |
| `ua` | `float` | W/K | exchanger conductance | finite and at least 0. |
| `z` | `float` | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet. |

**Result:** `tuple[float, float]`. Tuple `(t_hot, t_cold)`: hot and cold temperatures at `z`, in the input temperature unit. At counterflow position 0 the cold stream is at its outlet; at position 1 it is at its inlet.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. The derived NTU must be finite. Correct UA or the capacity rates.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

first, second = hx.counterflow_temperatures_at(100.0, 20.0, 2000.0, 3000.0, 4000.0, 0.5)
print(f"{first:.6f}, {second:.6f}")
```

Output:

```text
65.521150, 36.470117
```

**Method:** Uses the rating result and the temperature profile for counterflow.

### parallel_flow_temperatures_at

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Call:**

```python-signature
def parallel_flow_temperatures_at(
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
def parallel_flow_temperatures_at_f32(
    t_hot_in: float, t_cold_in: float, c_hot: float, c_cold: float, ua: float, z: float
) -> tuple[float, float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in`. |
| `c_hot` | `float` | W/K | hot heat capacity rate | finite and greater than 0. |
| `c_cold` | `float` | W/K | cold heat capacity rate | finite and greater than 0. |
| `ua` | `float` | W/K | exchanger conductance | finite and at least 0. |
| `z` | `float` | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet. |

**Result:** `tuple[float, float]`. Tuple `(t_hot, t_cold)`: hot and cold temperatures at `z`, in the input temperature unit. Position 0 is the inlet of both streams.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. The derived NTU must be finite. Correct UA or the capacity rates.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

first, second = hx.parallel_flow_temperatures_at(100.0, 20.0, 2000.0, 3000.0, 4000.0, 0.5)
print(f"{first:.6f}, {second:.6f}")
```

Output:

```text
61.066029, 45.955981
```

**Method:** Uses the rating result and the temperature profile for parallel flow.

### log_mean_temperature_difference

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Call:**

```python-signature
def log_mean_temperature_difference(dt_a: float, dt_b: float) -> float: ...
def log_mean_temperature_difference_f32(dt_a: float, dt_b: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dt_a` | `float` | K or °C difference | first end difference | finite and greater than 0. |
| `dt_b` | `float` | same difference unit | second end difference | finite and greater than 0. |

**Result:** `float`. The log mean temperature difference, in the input difference unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.log_mean_temperature_difference(60.0, 40.0)
print(f"{value:.6f}")
```

Output:

```text
49.326069
```

**Method:** Uses a logarithmic mean with a separate form for equal differences.

### counterflow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Call:**

```python-signature
def counterflow_lmtd(
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
def counterflow_lmtd_f32(
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_hot_out` | `float` | same temperature unit | hot outlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | any finite value. |
| `t_cold_out` | `float` | same temperature unit | cold outlet temperature | any finite value. |

**Result:** `float`. LMTD in K or °C difference.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Either `t_hot_in - t_cold_out` or `t_hot_out - t_cold_in` is not finite and positive. Correct the end temperatures. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.counterflow_lmtd(100.0, 60.0, 20.0, 50.0)
print(f"{value:.6f}")
```

Output:

```text
44.814201
```

**Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### parallel_flow_lmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Call:**

```python-signature
def parallel_flow_lmtd(
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
def parallel_flow_lmtd_f32(
    t_hot_in: float, t_hot_out: float, t_cold_in: float, t_cold_out: float
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_hot_out` | `float` | same temperature unit | hot outlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | any finite value. |
| `t_cold_out` | `float` | same temperature unit | cold outlet temperature | any finite value. |

**Result:** `float`. LMTD in K or °C difference.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Either `t_hot_in - t_cold_in` or `t_hot_out - t_cold_out` is not finite and positive. Correct the end temperatures. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.parallel_flow_lmtd(100.0, 60.0, 20.0, 50.0)
print(f"{value:.6f}")
```

Output:

```text
33.662884
```

**Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### p_and_r

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Call:**

```python-signature
def p_and_r(
    t_in: float, t_out: float, t_other_in: float, t_other_out: float
) -> tuple[float, float]: ...
def p_and_r_f32(
    t_in: float, t_out: float, t_other_in: float, t_other_out: float
) -> tuple[float, float]: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_in` | `float` | °C or K | chosen stream inlet | any finite value. |
| `t_out` | `float` | same temperature unit | chosen stream outlet | any finite value. |
| `t_other_in` | `float` | same temperature unit | other stream inlet | any finite value. |
| `t_other_out` | `float` | same temperature unit | other stream outlet | any finite value. |

**Result:** `tuple[float, float]`. Tuple `(p, r)`. P and R have no unit; their meanings are defined above.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): A denominator is zero, a difference is not finite, P is outside [0, 1], or R is negative. Correct the temperatures and the reference-stream choice. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

first, second = hx.p_and_r(20.0, 50.0, 100.0, 60.0)
print(f"{first:.6f}, {second:.6f}")
```

Output:

```text
0.375000, 1.333333
```

**Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### mean_temperature_difference

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Call:**

```python-signature
def mean_temperature_difference(
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    shell_passes: int = 1,
) -> float: ...
def mean_temperature_difference_f32(
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    shell_passes: int = 1,
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Arrangement` | none | Flow direction and mixing pattern | One of the `Arrangement` values above. |
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_hot_out` | `float` | same temperature unit | hot outlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | any finite value. |
| `t_cold_out` | `float` | same temperature unit | cold outlet temperature | any finite value. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. The corrected mean temperature difference in K or °C difference.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. Both-mixed crossflow is unsupported. Choose another arrangement.
- `NoValueError` (`ArithmeticError`): Cold-stream P and R must be defined with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and positive. Correct the temperatures or choose an attainable arrangement. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.mean_temperature_difference(hx.Arrangement.COUNTERFLOW, 100.0, 60.0, 20.0, 50.0)
print(f"{value:.6f}")
```

Output:

```text
44.814201
```

**Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### ua_from_temperatures

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Call:**

```python-signature
def ua_from_temperatures(
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
def ua_from_temperatures_f32(
    a: Arrangement,
    t_hot_in: float,
    t_hot_out: float,
    t_cold_in: float,
    t_cold_out: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Arrangement` | none | Flow direction and mixing pattern | One of the `Arrangement` values above. |
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_hot_out` | `float` | same temperature unit | hot outlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | any finite value. |
| `t_cold_out` | `float` | same temperature unit | cold outlet temperature | any finite value. |
| `duty` | `float` | W | heat to move per second | finite and at least 0. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. Conductance in W/K.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. Both-mixed crossflow is unsupported. Choose another arrangement.
- `NoValueError` (`ArithmeticError`): Cold-stream P and R must be defined with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and positive. Correct the temperatures or choose an attainable arrangement. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.ua_from_temperatures(hx.Arrangement.COUNTERFLOW, 100.0, 60.0, 20.0, 50.0, 80000.0)
print(f"{value:.6f}")
```

Output:

```text
1785.148411
```

**Method:** Divides duty by the corrected mean temperature difference.

### shell_tube_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Call:**

```python-signature
def shell_tube_correction_factor(p: float, r: float, shell_passes: int) -> float: ...
def shell_tube_correction_factor_f32(p: float, r: float, shell_passes: int) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | chosen stream temperature ratio P | finite in [0, 1]. |
| `r` | `float` | no unit | ratio R of the stream temperature changes | finite and at least 0. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. Correction factor F, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): Except when P or R is zero, P and P × R must be below 1 and P must be below `shell_tube_max_p(r, shell_passes)`. Reduce P or change the shell count. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_tube_correction_factor(0.3, 0.5, 2)
print(f"{value:.6f}")
```

Output:

```text
0.996849
```

**Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### shell_tube_max_p

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Call:**

```python-signature
def shell_tube_max_p(r: float, shell_passes: int) -> float: ...
def shell_tube_max_p_f32(r: float, shell_passes: int) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `float` | no unit | ratio R of the stream temperature changes | finite and at least 0. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. The limiting P, with no unit; use a smaller P when R is positive.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_tube_max_p(0.5, 2)
print(f"{value:.6f}")
```

Output:

```text
0.921311
```

**Method:** Finds the one-shell limit and combines the equal shells.

### correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Call:**

```python-signature
def correction_factor(
    arrangement: Arrangement, p: float, r: float, shell_passes: int = 1
) -> float: ...
def correction_factor_f32(
    arrangement: Arrangement, p: float, r: float, shell_passes: int = 1
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | Flow direction and mixing pattern | One of the `Arrangement` values above. |
| `p` | `float` | no unit | chosen stream temperature ratio P | finite in [0, 1]. |
| `r` | `float` | no unit | ratio R of the stream temperature changes | finite and at least 0. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. Correction factor F, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. Both-mixed crossflow is unsupported. Choose another arrangement.
- `NoValueError` (`ArithmeticError`): The requested heat share reaches the selected inverse limit. For R above 1 the heat share is P × R; otherwise it is P. Shell-and-tube also requires P below its shell limit. Reduce P or change the arrangement. Counterflow returns 1 for valid P and R; other arrangements accept P = 0. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.correction_factor(hx.Arrangement.COUNTERFLOW, 0.3, 0.5)
print(f"{value:.6f}")
```

Output:

```text
1.000000
```

**Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### effectiveness

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Call:**

```python-signature
def effectiveness(
    arrangement: Arrangement, ntu: float, cr: float, shell_passes: int = 1
) -> float: ...
def effectiveness_f32(
    arrangement: Arrangement, ntu: float, cr: float, shell_passes: int = 1
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | Flow direction and mixing pattern | One of the `Arrangement` values above. |
| `ntu` | `float` | no unit | exchanger size as NTU | finite and at least 0. At most 1000000 for CROSSFLOW_UNMIXED. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. Effectiveness, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

value = hx.effectiveness(hx.Arrangement.COUNTERFLOW, 2.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.774600
```

**Method:** Calls the effectiveness function for the selected arrangement.

### rate

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Call:**

```python-signature
def rate(
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    ua: float,
    shell_passes: int = 1,
) -> Rating: ...
def rate_f32(
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    ua: float,
    shell_passes: int = 1,
) -> Rating: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | Flow direction and mixing pattern | One of the `Arrangement` values above. |
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in`. |
| `c_hot` | `float` | W/K | hot heat capacity rate | finite and greater than 0. |
| `c_cold` | `float` | W/K | cold heat capacity rate | finite and greater than 0. |
| `ua` | `float` | W/K | exchanger conductance | finite and at least 0. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** A frozen `Rating` object. Its fields cannot be changed.

| Field | Type | Unit | Meaning |
|---|---|---|---|
| `duty` | `float` | W | Heat moved per second. |
| `t_hot_out` | `float` | °C or K | Hot outlet temperature. |
| `t_cold_out` | `float` | Same temperature unit | Cold outlet temperature. |

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. The derived NTU must be finite and at most 1000000 for both-unmixed crossflow. Correct UA or the capacity rates.
- `NoValueError` (`ArithmeticError`): The calculated result is not finite. Use smaller magnitudes with a consistent unit set.

**Example:**

```python
import pyrmathhthx as hx

rating = hx.rate(hx.Arrangement.COUNTERFLOW, 100.0, 20.0, 2000.0, 3000.0, 4000.0)
print(f"{rating.duty:.3f} W, {rating.t_hot_out:.3f} °C, {rating.t_cold_out:.3f} °C")
```

Output:

```text
118368.050 W, 40.816 °C, 59.456 °C
```

**Method:** Computes effectiveness and applies the heat balance to both streams.

### ntu

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Call:**

```python-signature
def ntu(
    arrangement: Arrangement, effectiveness: float, cr: float, shell_passes: int = 1
) -> float: ...
def ntu_f32(
    arrangement: Arrangement, effectiveness: float, cr: float, shell_passes: int = 1
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | Flow direction and mixing pattern | One of the `Arrangement` values above. |
| `effectiveness` | `float` | no unit | requested share of the largest possible duty | finite in [0, 1]. |
| `cr` | `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1]. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. NTU, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. Both-mixed crossflow is unsupported. Choose another arrangement.
- `NoValueError` (`ArithmeticError`): The target reaches the selected inverse limit. Both-unmixed crossflow with positive Cr also has an NTU limit of 1000000. Reduce the requested heat share; see the selected inverse section. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.ntu(hx.Arrangement.COUNTERFLOW, 0.5, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.810930
```

**Method:** Calls the inverse function for the selected arrangement.

### size_ua

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**Call:**

```python-signature
def size_ua(
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
def size_ua_f32(
    arrangement: Arrangement,
    t_hot_in: float,
    t_cold_in: float,
    c_hot: float,
    c_cold: float,
    duty: float,
    shell_passes: int = 1,
) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | Flow direction and mixing pattern | One of the `Arrangement` values above. |
| `t_hot_in` | `float` | °C or K | hot inlet temperature | any finite value. |
| `t_cold_in` | `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in`. |
| `c_hot` | `float` | W/K | hot heat capacity rate | finite and greater than 0. |
| `c_cold` | `float` | W/K | cold heat capacity rate | finite and greater than 0. |
| `duty` | `float` | W | heat to move per second | finite and at least 0. |
| `shell_passes` | `int` | count | Number of equal shell casings | Integer from 1 to 4294967295 when used. |

**Result:** `float`. Conductance in W/K.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input. Both-mixed crossflow is unsupported when an inverse is needed. Choose another arrangement. The derived effectiveness must be in [0, 1]. Correct duty or the inlet conditions.
- `NoValueError` (`ArithmeticError`): Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived heat share must stay below the selected inverse limit. Reduce duty or correct the inlet conditions. A result can also exceed the number range; use a consistent unit set with smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.size_ua(hx.Arrangement.COUNTERFLOW, 100.0, 20.0, 2000.0, 3000.0, 80000.0)
print(f"{value:.6f}")
```

Output:

```text
1726.092435
```

**Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### crossflow_both_mixed_correction_factor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

**Call:**

```python-signature
def crossflow_both_mixed_correction_factor(p: float, r: float) -> float: ...
def crossflow_both_mixed_correction_factor_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | chosen stream temperature ratio P | finite in [0, 1]. |
| `r` | `float` | no unit | ratio R of the stream temperature changes | finite and at least 0. |

**Result:** `float`. Correction factor F, with no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.crossflow_both_mixed_correction_factor(0.3, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.987265
```

**Method:** The ratio of the counterflow NTU to the rising-branch both-mixed NTU at the same heat share and capacity ratio.

### shell_f_p

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Call:**

```python-signature
def shell_f_p(ntu1: float, r: float) -> float: ...
def shell_f_p_f32(ntu1: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `float` | no unit | UA / Cs, shell-side heat capacity rate | finite, at least 0. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0 (may exceed 1). |

**Result:** `float`. P, no unit, in [0, min(1, 1/r)].

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_f_p(1.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.564733
```

**Method:** Counterflow relation at ntu1 and r.

### shell_f_ntu1

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Call:**

```python-signature
def shell_f_ntu1(p: float, r: float) -> float: ...
def shell_f_ntu1_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | requested P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. ntu1, no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_f_ntu1(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.575364
```

**Method:** Inverse counterflow relation.

### shell_f_correction_factor

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Call:**

```python-signature
def shell_f_correction_factor(p: float, r: float) -> float: ...
def shell_f_correction_factor_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. F, no unit; always 1.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_f_correction_factor(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
1.000000
```

**Method:** Checks the range, then returns 1.

### shell_j_p

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Call:**

```python-signature
def shell_j_p(ntu1: float, r: float) -> float: ...
def shell_j_p_f32(ntu1: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `float` | no unit | UA / Cs | finite, at least 0. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_j_p(1.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.541854
```

**Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### shell_j_ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Call:**

```python-signature
def shell_j_ntu1(p: float, r: float) -> float: ...
def shell_j_ntu1_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | requested P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. ntu1, no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_j_ntu1(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.591247
```

**Method:** Bracketed root search on the increasing relation of shell_j_p.

### shell_j_correction_factor

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Call:**

```python-signature
def shell_j_correction_factor(p: float, r: float) -> float: ...
def shell_j_correction_factor_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. F, no unit, in (0, 1].

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_j_correction_factor(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.973136
```

**Method:** Counterflow ntu1 divided by the J ntu1.

### shell_x_p

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Call:**

```python-signature
def shell_x_p(ntu1: float, r: float) -> float: ...
def shell_x_p_f32(ntu1: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `float` | no unit | UA / Cs | finite, at least 0. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. P, no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_x_p(1.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.547490
```

**Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### shell_x_ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Call:**

```python-signature
def shell_x_ntu1(p: float, r: float) -> float: ...
def shell_x_ntu1_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | requested P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. ntu1, no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_x_ntu1(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.588626
```

**Method:** crossflow_unmixed_ntu with the same conversion.

### shell_x_correction_factor

**In plain words:** Gives the correction factor of a TEMA X shell.

**Call:**

```python-signature
def shell_x_correction_factor(p: float, r: float) -> float: ...
def shell_x_correction_factor_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. F, no unit, in (0, 1].

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_x_correction_factor(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.977470
```

**Method:** Counterflow ntu1 divided by the X ntu1.

### shell_j2_p

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Call:**

```python-signature
def shell_j2_p(ntu1: float, r: float) -> float: ...
def shell_j2_p_f32(ntu1: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `float` | no unit | UA / Cs | finite, in [0, 50], with ntu1 (1 + r) at most 60. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. P, no unit. P rises with ntu1 to a peak, then falls.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_j2_p(1.0, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.539788
```

**Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### shell_j2_ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Call:**

```python-signature
def shell_j2_ntu1(p: float, r: float) -> float: ...
def shell_j2_ntu1_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | requested P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. ntu1, no unit.

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_j2_ntu1(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.592189
```

**Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### shell_j2_correction_factor

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Call:**

```python-signature
def shell_j2_correction_factor(p: float, r: float) -> float: ...
def shell_j2_correction_factor_f32(p: float, r: float) -> float: ...
```

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `float` | no unit | P | finite in [0, 1]. |
| `r` | `float` | no unit | Cs / Ct | finite, at least 0. |

**Result:** `float`. F, no unit, in (0, 1].

**Errors:**

- `InvalidInputError` (`ValueError`): an input violates the table limits. Correct the named input.
- `NoValueError` (`ArithmeticError`): the requested value is at or above the largest value of the arrangement, or the result is not finite. Use a smaller target or smaller magnitudes.
- `NoConvergenceError` (`ArithmeticError`): a solver reaches its step limit. Try a target farther from its limit. If the problem remains, report the inputs.

**Example:**

```python
import pyrmathhthx as hx

value = hx.shell_j2_correction_factor(0.4, 0.5)
print(f"{value:.6f}")
```

Output:

```text
0.971589
```

**Method:** Counterflow ntu1 divided by the J two-pass ntu1.

## Errors

A failed calculation raises a subclass of `HtHxError` (an `Exception`).
Each function section lists its expected calculation errors.

| Exception | Built-in base | Meaning and action |
|---|---|---|
| `InvalidInputError` | `ValueError` | Correct the input named in `name`. Read `reason` for its limit. |
| `NoValueError` | `ArithmeticError` | No finite answer exists for these conditions. Change the target or the inputs. |
| `NoConvergenceError` | `ArithmeticError` | A solver reached its step limit. Move the target away from its limit or report the inputs. |
| `NullPointerError` | `Exception` | An unexpected output failure occurred. Report the call and package version. |
| `PanicError` | `Exception` | An unexpected calculation failure occurred. Report the call and package version. |
| `UnknownError` | `Exception` | An unknown failure occurred. Report the call and package version. |

A missing, extra or wrong argument raises `TypeError`.
`LibraryNotFoundError` is an `OSError` for an unavailable calculation library in a source installation.
For installation and implementation details, see the Python document linked under Install.

Read these attributes when you catch `HtHxError`:

| Attribute | Type | Meaning |
|---|---|---|
| `name` | `str` | Name of the bad input, or an empty string when no input is named. |
| `reason` | `str` | Why the call failed. |
| `kind_name` | `str` | Name of the error kind. |
| `kind` | `int` | Numeric error kind. |
| `status` | `int` | Numeric status for the call. |
| `position` | `int \| None` | Zero-based argument position in the underlying API, if supplied. Use `name` to identify the Python input. |
| `expected`, `found`, `index` | `int \| None` | Optional counts or index, when supplied. |
| `expected_value`, `found_value` | `float \| None` | Optional numeric details, when supplied. |

The optional detail fields are `None` when no value is supplied.

```python
import pyrmathhthx as hx

try:
    hx.counterflow_effectiveness(-1.0, 0.5)
except hx.HtHxError as error:
    print(error.kind_name)
    print(f"{error.name}: {error.reason}")
    print(error.status, error.kind, error.position)
    print(error.expected, error.found, error.index)
    print(error.expected_value, error.found_value)
```

Output:

```text
invalid_input
ntu: must be finite and at least 0
257 1 0
None None None
None None
```

## Number types

Arguments are Python `float` or `int` values. Counts must be integers.
A function without a suffix uses 64-bit floating point (f64).
Floating point is a number format with limited precision.
An `_f32` function rounds its inputs to 32-bit floating point (f32) and uses f32.
The result widens exactly to a Python `float`.
The approximate crossflow relation uses f64 inside the calculation at both precisions.
All numeric results are Python floats at both precisions.
Functions return a `float`, a tuple of two floats, or a `Rating`.
Rounding can put an input on a forbidden limit. Keep targets below that limit after rounding.

## Accuracy

For equal inputs, Python results have the same bits as the underlying library results.
The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has 92 entries, one for each function that has reference rows, for f64 and for f32 where the reference rows cover both. A function with no reference rows is not in it.
Reference values were calculated with mpmath at 70 decimal digits.
A second comparison used numpy and scipy 64-bit values.
The report gives the largest measured error of each entry, in units of machine epsilon times the row scale.
The largest measured error was 1.884e+04 times machine epsilon times the row scale.
Machine epsilon is the gap from 1 to the next larger number in the number format.
The scale accounts for the size of the answer and, where needed, its sensitivity to the inputs.
These checks give measured errors, not an accuracy bound for all possible inputs.
The report does not cover every function now in the package.
The approximate crossflow function is an estimate; it does not have the exact series' accuracy.

## Calls with uncertain numbers

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

The plain call takes numbers and gives a number. It does not change.
A number that has the attributes `nominal` and `std_dev` can go in the same place, under the same function name.

```python
import pyrmathhthx as hx

# plain call
print(hx.counterflow_effectiveness(2.0, 0.5))
```

```text
0.7746003264394359
```

For an uncertain call, put a number with `nominal` and `std_dev` (from your uncertainty library) in place of `ntu`: `hx.counterflow_effectiveness(ntu_u, 0.5)`.

| Plain call | Uncertain call |
|---|---|
| Takes floats. | Takes numbers with `nominal` and `std_dev`; plain and uncertain arguments can be mixed. |
| Returns a float. | Returns the same value as an object of your uncertainty library, with its standard deviation. |

Plain calls do not change.
The package does not import an uncertainty package.

## Release notes

**0.1.1 — 2026-12-11**

- Install `pyrmathhthx` from PyPI.
- Call the heat-exchanger calculations from Python.
- Use double-precision or single-precision calls.

Read the [full changelog](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

## Help

Report problems or ask questions on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).
Include the package version, your call and the result or exception.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
