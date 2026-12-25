# ricemathhthx for R

This package calculates heat moved between two flowing streams in R.
It finds heat moved, device size and outlet temperatures.

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

## Quick start

```r
# plain call
counterflow_effectiveness(2.0, 0.5)
```

## Functions

Every function has the name below. Order is the order of `docs/pages/functions.md`.

### `counterflow_effectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Call:** `counterflow_effectiveness(ntu, cr)`. Use `counterflow_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- counterflow_effectiveness(2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.774600
```

### `parallel_flow_effectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Call:** `parallel_flow_effectiveness(ntu, cr)`. Use `parallel_flow_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- parallel_flow_effectiveness(2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.633475
```

### `phase_change_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Call:** `phase_change_effectiveness(ntu)`. Use `phase_change_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- phase_change_effectiveness(2.0)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.864665
```

### `shell_tube_effectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Call:** `shell_tube_effectiveness(ntu, cr, shell_passes)`. Use `shell_tube_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_tube_effectiveness(2.0, 0.5, 2)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.752227
```

### `crossflow_unmixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Call:** `crossflow_unmixed_effectiveness(ntu, cr)`. Use `crossflow_unmixed_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_unmixed_effectiveness(2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.732409
```

### `crossflow_unmixed_effectiveness_approx`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Call:** `crossflow_unmixed_effectiveness_approx(ntu, cr)`. Use `crossflow_unmixed_effectiveness_approx_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_unmixed_effectiveness_approx(2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.738758
```

### `crossflow_cmax_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Call:** `crossflow_cmax_mixed_effectiveness(ntu, cr)`. Use `crossflow_cmax_mixed_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_cmax_mixed_effectiveness(2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.702013
```

### `crossflow_cmin_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Call:** `crossflow_cmin_mixed_effectiveness(ntu, cr)`. Use `crossflow_cmin_mixed_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_cmin_mixed_effectiveness(2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.717546
```

### `crossflow_both_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Call:** `crossflow_both_mixed_effectiveness(ntu, cr)`. Use `crossflow_both_mixed_effectiveness_f32` for single precision.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_both_mixed_effectiveness(2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.690843
```

### `counterflow_ntu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Call:** `counterflow_ntu(effectiveness, cr)`. Use `counterflow_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- counterflow_ntu(0.5, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.810930
```

### `parallel_flow_ntu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Call:** `parallel_flow_ntu(effectiveness, cr)`. Use `parallel_flow_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- parallel_flow_ntu(0.5, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.924196
```

### `phase_change_ntu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Call:** `phase_change_ntu(effectiveness)`. Use `phase_change_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- phase_change_ntu(0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.693147
```

### `shell_tube_ntu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Call:** `shell_tube_ntu(effectiveness, cr, shell_passes)`. Use `shell_tube_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_tube_ntu(0.5, 0.5, 2)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.822347
```

### `crossflow_unmixed_ntu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Call:** `crossflow_unmixed_ntu(effectiveness, cr)`. Use `crossflow_unmixed_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_unmixed_ntu(0.5, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.845913
```

### `crossflow_cmax_mixed_ntu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Call:** `crossflow_cmax_mixed_ntu(effectiveness, cr)`. Use `crossflow_cmax_mixed_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_cmax_mixed_ntu(0.5, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.856523
```

### `crossflow_cmin_mixed_ntu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Call:** `crossflow_cmin_mixed_ntu(effectiveness, cr)`. Use `crossflow_cmin_mixed_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_cmin_mixed_ntu(0.5, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.851051
```

### `crossflow_both_mixed_ntu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Call:** `crossflow_both_mixed_ntu(effectiveness, cr)`. Use `crossflow_both_mixed_ntu_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- crossflow_both_mixed_ntu(0.5, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.861161
```

### `crossflow_both_mixed_peak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Call:** `crossflow_both_mixed_peak(cr)`. Use `crossflow_both_mixed_peak_f32` for single precision.

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

### `series_counterflow_effectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Call:** `series_counterflow_effectiveness(unit_effectiveness, cr, units)`. Use `series_counterflow_effectiveness_f32` for single precision.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

Each input is one number.

**Result:** Effectiveness of the group, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- series_counterflow_effectiveness(0.4, 0.5, 3)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.732673
```

### `series_counterflow_unit_effectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Call:** `series_counterflow_unit_effectiveness(effectiveness, cr, units)`. Use `series_counterflow_unit_effectiveness_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

Each input is one number.

**Result:** Effectiveness of one unit, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- series_counterflow_unit_effectiveness(0.5, 0.5, 3)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.224463
```

### `series_parallel_effectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Call:** `series_parallel_effectiveness(unit_effectiveness, cr, units)`. Use `series_parallel_effectiveness_f32` for single precision.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

Each input is one number.

**Result:** Effectiveness of the group, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- series_parallel_effectiveness(0.4, 0.5, 3)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.624000
```

### `series_parallel_unit_effectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Call:** `series_parallel_unit_effectiveness(effectiveness, cr, units)`. Use `series_parallel_unit_effectiveness_f32` for single precision.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

Each input is one number.

**Result:** Effectiveness of one unit, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- series_parallel_unit_effectiveness(0.5, 0.5, 3)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.246693
```

### `counterflow_temperatures_at`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Call:** `counterflow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)`. Use `counterflow_temperatures_at_f32` for single precision.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

Each input is one number.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

### `parallel_flow_temperatures_at`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Call:** `parallel_flow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)`. Use `parallel_flow_temperatures_at_f32` for single precision.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

Each input is one number.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

### `log_mean_temperature_difference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Call:** `log_mean_temperature_difference(dt_a, dt_b)`. Use `log_mean_temperature_difference_f32` for single precision.

**Inputs:**

- `dt_a`: K or °C difference; first end difference; finite and greater than 0.
- `dt_b`: same difference unit; second end difference; finite and greater than 0.

Each input is one number.

**Result:** The log mean temperature difference, in the input difference unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- log_mean_temperature_difference(60.0, 40.0)
cat(sprintf("%.6f\n", value))
```

Output:

```text
49.326069
```

### `counterflow_lmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Call:** `counterflow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)`. Use `counterflow_lmtd_f32` for single precision.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

Each input is one number.

**Result:** LMTD in K or °C difference. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- counterflow_lmtd(100.0, 60.0, 20.0, 50.0)
cat(sprintf("%.6f\n", value))
```

Output:

```text
44.814201
```

### `parallel_flow_lmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Call:** `parallel_flow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)`. Use `parallel_flow_lmtd_f32` for single precision.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

Each input is one number.

**Result:** LMTD in K or °C difference. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- parallel_flow_lmtd(100.0, 60.0, 20.0, 50.0)
cat(sprintf("%.6f\n", value))
```

Output:

```text
33.662884
```

### `p_and_r`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Call:** `p_and_r(t_in, t_out, t_other_in, t_other_out)`. Use `p_and_r_f32` for single precision.

**Inputs:**

- `t_in`: °C or K; chosen stream inlet; any finite value.
- `t_out`: same temperature unit; chosen stream outlet; any finite value.
- `t_other_in`: same temperature unit; other stream inlet; any finite value.
- `t_other_out`: same temperature unit; other stream outlet; any finite value.

Each input is one number.

**Result:** A pair `[p, r]`, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

### `mean_temperature_difference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Call:** `mean_temperature_difference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)`. Use `mean_temperature_difference_f32` for single precision.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

Each input is one number.

**Result:** The corrected mean temperature difference in K or °C difference. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- mean_temperature_difference(hx.Arrangement.COUNTERFLOW, 100.0, 60.0, 20.0, 50.0)
cat(sprintf("%.6f\n", value))
```

Output:

```text
44.814201
```

### `ua_from_temperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Call:** `ua_from_temperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)`. Use `ua_from_temperatures_f32` for single precision.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

Each input is one number.

**Result:** Conductance in W/K. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- ua_from_temperatures(hx.Arrangement.COUNTERFLOW, 100.0, 60.0, 20.0, 50.0, 80000.0)
cat(sprintf("%.6f\n", value))
```

Output:

```text
1785.148411
```

### `shell_tube_correction_factor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Call:** `shell_tube_correction_factor(p, r, shell_passes)`. Use `shell_tube_correction_factor_f32` for single precision.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

Each input is one number.

**Result:** Correction factor F, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_tube_correction_factor(0.3, 0.5, 2)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.996849
```

### `shell_tube_max_p`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Call:** `shell_tube_max_p(r, shell_passes)`. Use `shell_tube_max_p_f32` for single precision.

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

Each input is one number.

**Result:** The limiting P, with no unit; use a smaller P when R is positive. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_tube_max_p(0.5, 2)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.921311
```

### `correction_factor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Call:** `correction_factor(arrangement, shell_passes, p, r)`. Use `correction_factor_f32` for single precision.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

Each input is one number.

**Result:** Correction factor F, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- correction_factor(hx.Arrangement.COUNTERFLOW, 0.3, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
1.000000
```

### `effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Call:** `effectiveness(arrangement, shell_passes, ntu, cr)`. Use `effectiveness_f32` for single precision.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** Effectiveness, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- effectiveness(hx.Arrangement.COUNTERFLOW, 2.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.774600
```

### `rate`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Call:** `rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)`. Use `rate_f32` for single precision.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.

Each input is one number.

**Result:** A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

### `ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Call:** `ntu(arrangement, shell_passes, effectiveness, cr)`. Use `ntu_f32` for single precision.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

Each input is one number.

**Result:** NTU, with no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- ntu(hx.Arrangement.COUNTERFLOW, 0.5, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.810930
```

### `size_ua`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**Call:** `size_ua(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)`. Use `size_ua_f32` for single precision.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `duty`: W; heat to move per second; finite and at least 0.

Each input is one number.

**Result:** Conductance in W/K. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- size_ua(hx.Arrangement.COUNTERFLOW, 100.0, 20.0, 2000.0, 3000.0, 80000.0)
cat(sprintf("%.6f\n", value))
```

Output:

```text
1726.092435
```

### `shell_f_p`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Call:** `shell_f_p(ntu1, r)`. Use `shell_f_p_f32` for single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

Each input is one number.

**Result:** P, no unit, in [0, min(1, 1/r)]. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_f_p(1.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.564733
```

### `shell_f_ntu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Call:** `shell_f_ntu1(p, r)`. Use `shell_f_ntu1_f32` for single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** ntu1, no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_f_ntu1(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.575364
```

### `shell_f_correction_factor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Call:** `shell_f_correction_factor(p, r)`. Use `shell_f_correction_factor_f32` for single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** F, no unit; always 1. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_f_correction_factor(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
1.000000
```

### `shell_j_p`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Call:** `shell_j_p(ntu1, r)`. Use `shell_j_p_f32` for single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_j_p(1.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.541854
```

### `shell_j_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Call:** `shell_j_ntu1(p, r)`. Use `shell_j_ntu1_f32` for single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** ntu1, no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_j_ntu1(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.591247
```

### `shell_j_correction_factor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Call:** `shell_j_correction_factor(p, r)`. Use `shell_j_correction_factor_f32` for single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** F, no unit, in (0, 1]. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_j_correction_factor(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.973136
```

### `shell_j2_p`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Call:** `shell_j2_p(ntu1, r)`. Use `shell_j2_p_f32` for single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_j2_p(1.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.539788
```

### `shell_j2_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Call:** `shell_j2_ntu1(p, r)`. Use `shell_j2_ntu1_f32` for single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** ntu1, no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_j2_ntu1(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.592189
```

### `shell_j2_correction_factor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Call:** `shell_j2_correction_factor(p, r)`. Use `shell_j2_correction_factor_f32` for single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** F, no unit, in (0, 1]. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_j2_correction_factor(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.971589
```

### `shell_x_p`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Call:** `shell_x_p(ntu1, r)`. Use `shell_x_p_f32` for single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** P, no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_x_p(1.0, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.547490
```

### `shell_x_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Call:** `shell_x_ntu1(p, r)`. Use `shell_x_ntu1_f32` for single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** ntu1, no unit. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_x_ntu1(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.588626
```

### `shell_x_correction_factor`

**In plain words:** Gives the correction factor of a TEMA X shell.

**Call:** `shell_x_correction_factor(p, r)`. Use `shell_x_correction_factor_f32` for single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

Each input is one number.

**Result:** F, no unit, in (0, 1]. R gives a number. A function with more than one result gives a named vector.

**Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. R stops with a condition of class `ricemath_error` (for example `ricemath_invalid_input`). The condition has the fields `field` and `reason`.

**Example:**

```r
library(ricemathhthx)
value <- shell_x_correction_factor(0.4, 0.5)
cat(sprintf("%.6f\n", value))
```

Output:

```text
0.977470
```

### `phase_change_ntu_u`

**In plain words:** Same as `phase_change_ntu`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `phase_change_ntu` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_ntu`, in the same order.

**Result:** The size needed when one stream stays at a fixed temperature, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `shell_tube_max_p_u`

**In plain words:** Same as `shell_tube_max_p`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `shell_tube_max_p` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_max_p`, in the same order.

**Result:** The largest heat share a shell-and-tube device can reach, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `shell_tube_correction_factor_u`

**In plain words:** Same as `shell_tube_correction_factor`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `shell_tube_correction_factor` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for a shell-and-tube device, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `log_mean_temperature_difference_u`

**In plain words:** Same as `log_mean_temperature_difference`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `log_mean_temperature_difference` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `log_mean_temperature_difference`, in the same order.

**Result:** The log mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `mean_temperature_difference_u`

**In plain words:** Same as `mean_temperature_difference`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `mean_temperature_difference` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `mean_temperature_difference`, in the same order.

**Result:** The mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `p_and_r_u`

**In plain words:** Same as `p_and_r`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `p_and_r` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `p_and_r`, in the same order.

**Result:** P and R, each with its std_dev; an output is unavailable, with a reason, where its slope has no single value.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `ua_from_temperatures_u`

**In plain words:** Same as `ua_from_temperatures`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `ua_from_temperatures` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `ua_from_temperatures`, in the same order.

**Result:** The UA value, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `crossflow_both_mixed_correction_factor_u`

**In plain words:** Same as `crossflow_both_mixed_correction_factor`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `crossflow_both_mixed_correction_factor` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `crossflow_both_mixed_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for crossflow with both streams mixed, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `phase_change_effectiveness_u`

**In plain words:** Same as `phase_change_effectiveness`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `phase_change_effectiveness` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of an exchanger with a phase change, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `effectiveness_u`

**In plain words:** Same as `effectiveness`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `effectiveness` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `ntu_u`

**In plain words:** Same as `ntu`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `ntu` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `rate_u`

**In plain words:** Same as `rate`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `rate` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `rate`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the duty and the two outlet temperatures), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `size_ua_u`

**In plain words:** Same as `size_ua`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `size_ua` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for each real input of `size_ua`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The UA that gives a duty, with its std_dev and a near_limit warning when an input is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `correction_factor_u`

**In plain words:** Same as `correction_factor`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `correction_factor` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for p and for r, in the same order; the arrangement stays plain.

**Result:** The correction factor with its std_dev and a near_limit warning when p or r is close to its limit.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

### `crossflow_both_mixed_peak_u`

**In plain words:** Same as `crossflow_both_mixed_peak`, and it also gives the uncertainty of the result.

**Call:** R has no separate name. Call `crossflow_both_mixed_peak` with one `uncertain` object (S3 class, with `nominal()` and `std_dev()`) for each real input, in the same order. The result is an `uncertain` object.

**Inputs:** One measured number (value, std_dev) for cr.

**Result:** The NTU and the effectiveness at the peak, each with its std_dev; an output with no finite single derivative is unavailable with a reason and the other stays normal.

**Errors:** A std_dev is negative, infinite or NaN, or the plain call fails.

Not in this language: `p_and_r_batch`, `from_f64`, `to_f64`, `abs`, `min`, `max`, `sqrt`, `exp`, `exp_m1`, `ln`, `ln_1p`, `is_nan`, `is_finite`, `phase_change_ntu_propagate`, `shell_tube_max_p_propagate`, `shell_tube_correction_factor_propagate`, `log_mean_temperature_difference_propagate`, `mean_temperature_difference_propagate`, `p_and_r_propagate`, `ua_from_temperatures_propagate`, `crossflow_both_mixed_correction_factor_propagate`, `phase_change_effectiveness_propagate`, `effectiveness_propagate`, `ntu_propagate`, `rate_propagate`, `size_ua_propagate`, `correction_factor_propagate`, `crossflow_both_mixed_peak_propagate`.

## Calls with uncertain numbers

A number of S3 class `uncertain` can go in the same place, under the same function name.
The package does not import an uncertainty package. It uses the accessors `nominal()` and `std_dev()` of the class.

| Plain call | Uncertain call |
|---|---|
| `counterflow_effectiveness(2.0, 0.5)` returns a number. | `counterflow_effectiveness(ntu_u, 0.5)` returns the same value as an `uncertain` object with its standard deviation. |

Plain calls do not change.
A result near a corner or input limit carries a `near_limit` warning.

## Release notes

See `CHANGELOG.md`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
