# hthx, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/ht-hx.svg)](https://pkg.go.dev/ricemath.com/ht-hx)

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

## Install

Run this command in your module:

```text
go get ricemath.com/ht-hx@latest
```

- Go version: 1.24 or newer. The package uses only the Go standard library. It needs no C compiler, no cgo and no other module.
- Platforms: the package builds for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and linux/s390x.
- Use a fixed version with `go get ricemath.com/ht-hx@v0.1.2`. The `go.mod` of your program then has no `replace` line.
- Read [INSTALL.md](INSTALL.md) for more steps, for example offline builds.
- Import line: `import hthx "ricemath.com/ht-hx"`

## Quick start

This program finds the heat moved by a counterflow device and the two outlet temperatures:

```go
package main

import (
	"fmt"
	hthx "ricemath.com/ht-hx"
)

func main() {
	hot, cold := 100.0, 20.0 // inlet temperatures, degrees C
	result, err := hthx.Rate(hthx.Counterflow(), hot, cold, 2.0, 3.0, 4.0)
	if err != nil {
		fmt.Println("error:", err)
		return
	}
	fmt.Printf("duty %.6f W, hot outlet %.6f C, cold outlet %.6f C\n", result.Duty, result.THotOut, result.TColdOut)
}
```

It prints:

```text
duty 118.368050 W, hot outlet 40.815975 C, cold outlet 59.456017 C
```

This program shows an error. Counterflow size (NTU) cannot be negative:

```go
package main

import (
	"errors"
	"fmt"
	hthx "ricemath.com/ht-hx"
)

func main() {
	_, err := hthx.CounterflowEffectiveness(-1.0, 0.5)
	fmt.Println("invalid input:", errors.Is(err, hthx.ErrInvalidInput))
	var detail *hthx.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("input %s: %s\n", detail.Name, detail.Reason)
	}
}
```

It prints:

```text
invalid input: true
input ntu: must be finite and at least 0
```

## Functions

Every function takes `float64` or `float32` values. Go finds the type from the arguments. To force single precision, write the type, for example `hthx.CounterflowEffectiveness[float32](2, 0.5)`. Counts are `uint32`. A function returns a result and an `error`. Check the error before you use the result. Use one temperature unit for all temperatures. The examples use degrees C, W/K and W.

- [`CounterflowEffectiveness`](#counterfloweffectiveness)
- [`ParallelFlowEffectiveness`](#parallelfloweffectiveness)
- [`PhaseChangeEffectiveness`](#phasechangeeffectiveness)
- [`ShellTubeEffectiveness`](#shelltubeeffectiveness)
- [`CrossflowUnmixedEffectiveness`](#crossflowunmixedeffectiveness)
- [`CrossflowUnmixedEffectivenessApprox`](#crossflowunmixedeffectivenessapprox)
- [`CrossflowCmaxMixedEffectiveness`](#crossflowcmaxmixedeffectiveness)
- [`CrossflowCminMixedEffectiveness`](#crossflowcminmixedeffectiveness)
- [`CrossflowBothMixedEffectiveness`](#crossflowbothmixedeffectiveness)
- [`CounterflowNtu`](#counterflowntu)
- [`ParallelFlowNtu`](#parallelflowntu)
- [`PhaseChangeNtu`](#phasechangentu)
- [`ShellTubeNtu`](#shelltubentu)
- [`CrossflowUnmixedNtu`](#crossflowunmixedntu)
- [`CrossflowCmaxMixedNtu`](#crossflowcmaxmixedntu)
- [`CrossflowCminMixedNtu`](#crossflowcminmixedntu)
- [`CrossflowBothMixedNtu`](#crossflowbothmixedntu)
- [`CrossflowBothMixedPeak`](#crossflowbothmixedpeak)
- [`SeriesCounterflowEffectiveness`](#seriescounterfloweffectiveness)
- [`SeriesCounterflowUnitEffectiveness`](#seriescounterflowuniteffectiveness)
- [`SeriesParallelEffectiveness`](#seriesparalleleffectiveness)
- [`SeriesParallelUnitEffectiveness`](#seriesparalleluniteffectiveness)
- [`CounterflowTemperaturesAt`](#counterflowtemperaturesat)
- [`ParallelFlowTemperaturesAt`](#parallelflowtemperaturesat)
- [`LogMeanTemperatureDifference`](#logmeantemperaturedifference)
- [`CounterflowLmtd`](#counterflowlmtd)
- [`ParallelFlowLmtd`](#parallelflowlmtd)
- [`PAndR`](#pandr)
- [`MeanTemperatureDifference`](#meantemperaturedifference)
- [`UaFromTemperatures`](#uafromtemperatures)
- [`ShellTubeCorrectionFactor`](#shelltubecorrectionfactor)
- [`ShellTubeMaxP`](#shelltubemaxp)
- [`CorrectionFactor`](#correctionfactor)
- [`CrossflowBothMixedCorrectionFactor`](#crossflowbothmixedcorrectionfactor)
- [`Effectiveness`](#effectiveness)
- [`Rate`](#rate)
- [`Ntu`](#ntu)
- [`SizeUa`](#sizeua)

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate, correction_factor_u, correction_factor_propagate, log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.
The Rust functions that work on number types are not in Go, because Go already has them.

### `CounterflowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:** `func CounterflowEffectiveness[T Float](ntu, cr T) (T, error)`. For single precision, write `hthx.CounterflowEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CounterflowEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.774600
```

- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `ParallelFlowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:** `func ParallelFlowEffectiveness[T Float](ntu, cr T) (T, error)`. For single precision, write `hthx.ParallelFlowEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ParallelFlowEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.633475
```

- **Method:** Uses the parallel-flow exponential relation.

### `PhaseChangeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:** `func PhaseChangeEffectiveness[T Float](ntu T) (T, error)`. For single precision, write `hthx.PhaseChangeEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.PhaseChangeEffectiveness(2.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.864665
```

- **Method:** Uses the zero-capacity-ratio exponential relation.

### `ShellTubeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:** `func ShellTubeEffectiveness[T Float](ntu, cr T, shellPasses uint32) (T, error)`. For single precision, write `hthx.ShellTubeEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shellPasses` | `uint32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellTubeEffectiveness(2.0, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.752227
```

- **Method:** Computes one shell and combines equal shells in counterflow series.

### `CrossflowUnmixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:** `func CrossflowUnmixedEffectiveness[T Float](ntu, cr T) (T, error)`. For single precision, write `hthx.CrossflowUnmixedEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite in [0, 1000000] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowUnmixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.732409
```

- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `CrossflowUnmixedEffectivenessApprox`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:** `func CrossflowUnmixedEffectivenessApprox[T Float](ntu, cr T) (T, error)`. For single precision, write `hthx.CrossflowUnmixedEffectivenessApprox[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowUnmixedEffectivenessApprox(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.738758
```

- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `CrossflowCmaxMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `func CrossflowCmaxMixedEffectiveness[T Float](ntu, cr T) (T, error)`. For single precision, write `hthx.CrossflowCmaxMixedEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowCmaxMixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.702013
```

- **Method:** Uses the Cmax-mixed exponential relation.

### `CrossflowCminMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `func CrossflowCminMixedEffectiveness[T Float](ntu, cr T) (T, error)`. For single precision, write `hthx.CrossflowCminMixedEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowCminMixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.717546
```

- **Method:** Uses the Cmin-mixed exponential relation.

### `CrossflowBothMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:** `func CrossflowBothMixedEffectiveness[T Float](ntu, cr T) (T, error)`. For single precision, write `hthx.CrossflowBothMixedEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowBothMixedEffectiveness(2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.690843
```

- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### `CounterflowNtu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:** `func CounterflowNtu[T Float](effectiveness, cr T) (T, error)`. For single precision, write `hthx.CounterflowNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CounterflowNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.810930
```

- **Method:** Uses the inverse counterflow relation with a logarithm.

### `ParallelFlowNtu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:** `func ParallelFlowNtu[T Float](effectiveness, cr T) (T, error)`. For single precision, write `hthx.ParallelFlowNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ParallelFlowNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.924196
```

- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `PhaseChangeNtu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:** `func PhaseChangeNtu[T Float](effectiveness T) (T, error)`. For single precision, write `hthx.PhaseChangeNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.PhaseChangeNtu(0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.693147
```

- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `ShellTubeNtu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:** `func ShellTubeNtu[T Float](effectiveness, cr T, shellPasses uint32) (T, error)`. For single precision, write `hthx.ShellTubeNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shellPasses` | `uint32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellTubeNtu(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.822347
```

- **Method:** Undoes the shell combination and then the one-shell relation.

### `CrossflowUnmixedNtu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:** `func CrossflowUnmixedNtu[T Float](effectiveness, cr T) (T, error)`. For single precision, write `hthx.CrossflowUnmixedNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowUnmixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.845913
```

- **Method:** Solves the exact forward series for NTU within its input limit.

### `CrossflowCmaxMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `func CrossflowCmaxMixedNtu[T Float](effectiveness, cr T) (T, error)`. For single precision, write `hthx.CrossflowCmaxMixedNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowCmaxMixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.856523
```

- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `CrossflowCminMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `func CrossflowCminMixedNtu[T Float](effectiveness, cr T) (T, error)`. For single precision, write `hthx.CrossflowCminMixedNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowCminMixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.851051
```

- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `CrossflowBothMixedNtu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:** `func CrossflowBothMixedNtu[T Float](effectiveness, cr T) (T, error)`. For single precision, write `hthx.CrossflowBothMixedNtu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowBothMixedNtu(0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.861161
```

- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `CrossflowBothMixedPeak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:** `func CrossflowBothMixedPeak[T Float](cr T) ([2]T, error)`. For single precision, write `hthx.CrossflowBothMixedPeak[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `[2]T`. A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowBothMixedPeak(0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
```

```text
4.102765 0.742486
```

- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `SeriesCounterflowEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

- **Call:** `func SeriesCounterflowEffectiveness[T Float](unitEffectiveness, cr T, units uint32) (T, error)`. For single precision, write `hthx.SeriesCounterflowEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unitEffectiveness` | `T` (`float64` or `float32`) | none | one-unit effectiveness | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | `uint32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `T`. Effectiveness of the group, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.SeriesCounterflowEffectiveness(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.714286
```

- **Method:** Uses the counterflow series combination.

### `SeriesCounterflowUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

- **Call:** `func SeriesCounterflowUnitEffectiveness[T Float](effectiveness, cr T, units uint32) (T, error)`. For single precision, write `hthx.SeriesCounterflowUnitEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | whole-group effectiveness | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | `uint32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `T`. Effectiveness of one unit, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.SeriesCounterflowUnitEffectiveness(0.6, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.392375
```

- **Method:** Uses the counterflow series combination in reverse.

### `SeriesParallelEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

- **Call:** `func SeriesParallelEffectiveness[T Float](unitEffectiveness, cr T, units uint32) (T, error)`. For single precision, write `hthx.SeriesParallelEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unitEffectiveness` | `T` (`float64` or `float32`) | none | one-unit effectiveness | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | `uint32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `T`. Effectiveness of the group, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.SeriesParallelEffectiveness(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.625000
```

- **Method:** Uses the parallel series combination.

### `SeriesParallelUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

- **Call:** `func SeriesParallelUnitEffectiveness[T Float](effectiveness, cr T, units uint32) (T, error)`. For single precision, write `hthx.SeriesParallelUnitEffectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | `T` (`float64` or `float32`) | none | whole-group effectiveness | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | `uint32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `T`. Effectiveness of one unit, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.SeriesParallelUnitEffectiveness(0.5, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.333333
```

- **Method:** Uses the parallel series combination in reverse.

### `CounterflowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

- **Call:** `func CounterflowTemperaturesAt[T Float](tHotIn, tColdIn, cHot, cCold, ua, z T) ([2]T, error)`. For single precision, write `hthx.CounterflowTemperaturesAt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `cHot` | `T` (`float64` or `float32`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `cCold` | `T` (`float64` or `float32`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | `T` (`float64` or `float32`) | W/K | exchanger conductance | finite and at least 0 |
| `z` | `T` (`float64` or `float32`) | none | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** `[2]T`. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CounterflowTemperaturesAt(100.0, 20.0, 2.0, 3.0, 4.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
```

```text
65.521150 36.470117
```

- **Method:** Uses the rating result and the temperature profile for counterflow.

### `ParallelFlowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

- **Call:** `func ParallelFlowTemperaturesAt[T Float](tHotIn, tColdIn, cHot, cCold, ua, z T) ([2]T, error)`. For single precision, write `hthx.ParallelFlowTemperaturesAt[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `cHot` | `T` (`float64` or `float32`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `cCold` | `T` (`float64` or `float32`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | `T` (`float64` or `float32`) | W/K | exchanger conductance | finite and at least 0 |
| `z` | `T` (`float64` or `float32`) | none | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** `[2]T`. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ParallelFlowTemperaturesAt(100.0, 20.0, 2.0, 3.0, 4.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
```

```text
61.066029 45.955981
```

- **Method:** Uses the rating result and the temperature profile for parallel flow.

### `LogMeanTemperatureDifference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:** `func LogMeanTemperatureDifference[T Float](dtA, dtB T) (T, error)`. For single precision, write `hthx.LogMeanTemperatureDifference[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dtA` | `T` (`float64` or `float32`) | K or °C difference | first end difference | finite and greater than 0 |
| `dtB` | `T` (`float64` or `float32`) | same difference unit | second end difference | finite and greater than 0 |

- **Result:** `T`. The log mean temperature difference, in the input difference unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.LogMeanTemperatureDifference(30.0, 10.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
18.204785
```

- **Method:** Uses a logarithmic mean with a separate form for equal differences.

### `CounterflowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

- **Call:** `func CounterflowLmtd[T Float](tHotIn, tHotOut, tColdIn, tColdOut T) (T, error)`. For single precision, write `hthx.CounterflowLmtd[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tHotOut` | `T` (`float64` or `float32`) | same temperature unit | hot outlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | any finite value |
| `tColdOut` | `T` (`float64` or `float32`) | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `T`. LMTD in K or °C difference.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CounterflowLmtd(100.0, 60.0, 20.0, 40.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
49.326069
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `ParallelFlowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

- **Call:** `func ParallelFlowLmtd[T Float](tHotIn, tHotOut, tColdIn, tColdOut T) (T, error)`. For single precision, write `hthx.ParallelFlowLmtd[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tHotOut` | `T` (`float64` or `float32`) | same temperature unit | hot outlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | any finite value |
| `tColdOut` | `T` (`float64` or `float32`) | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `T`. LMTD in K or °C difference.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ParallelFlowLmtd(100.0, 60.0, 20.0, 40.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
43.280851
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `PAndR`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

- **Call:** `func PAndR[T Float](tIn, tOut, tOtherIn, tOtherOut T) ([2]T, error)`. For single precision, write `hthx.PAndR[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `tIn` | `T` (`float64` or `float32`) | °C or K | chosen stream inlet | any finite value |
| `tOut` | `T` (`float64` or `float32`) | same temperature unit | chosen stream outlet | any finite value |
| `tOtherIn` | `T` (`float64` or `float32`) | same temperature unit | other stream inlet | any finite value |
| `tOtherOut` | `T` (`float64` or `float32`) | same temperature unit | other stream outlet | any finite value |

- **Result:** `[2]T`. A pair `[p, r]`, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.PAndR(20.0, 40.0, 100.0, 60.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f\n", value[0], value[1])
```

```text
0.250000 2.000000
```

- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `MeanTemperatureDifference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

- **Call:** `func MeanTemperatureDifference[T Float](arrangement Arrangement, tHotIn, tHotOut, tColdIn, tColdOut T) (T, error)`. For single precision, write `hthx.MeanTemperatureDifference[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `T` (`float64` or `float32`) | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tHotOut` | `T` (`float64` or `float32`) | same temperature unit | hot outlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | any finite value |
| `tColdOut` | `T` (`float64` or `float32`) | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `T`. The corrected mean temperature difference in K or °C difference.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.MeanTemperatureDifference(hthx.Counterflow(), 100.0, 60.0, 20.0, 40.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
49.326069
```

- **Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### `UaFromTemperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

- **Call:** `func UaFromTemperatures[T Float](arrangement Arrangement, tHotIn, tHotOut, tColdIn, tColdOut, duty T) (T, error)`. For single precision, write `hthx.UaFromTemperatures[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `T` (`float64` or `float32`) | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tHotOut` | `T` (`float64` or `float32`) | same temperature unit | hot outlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | any finite value |
| `tColdOut` | `T` (`float64` or `float32`) | same temperature unit | cold outlet temperature | any finite value |
| `duty` | `T` (`float64` or `float32`) | W | heat to move per second | finite and at least 0 |

- **Result:** `T`. Conductance in W/K.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.UaFromTemperatures(hthx.Counterflow(), 100.0, 60.0, 20.0, 40.0, 80.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
1.621860
```

- **Method:** Divides duty by the corrected mean temperature difference.

### `ShellTubeCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:** `func ShellTubeCorrectionFactor[T Float](p, r T, shellPasses uint32) (T, error)`. For single precision, write `hthx.ShellTubeCorrectionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | none | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | none | ratio R of the stream temperature changes | finite and at least 0 |
| `shellPasses` | `uint32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `T`. Correction factor F, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellTubeCorrectionFactor(0.4, 0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.993058
```

- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `ShellTubeMaxP`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:** `func ShellTubeMaxP[T Float](r T, shellPasses uint32) (T, error)`. For single precision, write `hthx.ShellTubeMaxP[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `T` (`float64` or `float32`) | none | ratio R of the stream temperature changes | finite and at least 0 |
| `shellPasses` | `uint32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `T`. The limiting P, with no unit; use a smaller P when R is positive.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellTubeMaxP(0.5, 2)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.921311
```

- **Method:** Finds the one-shell limit and combines the equal shells.

### `CorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:** `func CorrectionFactor[T Float](arrangement Arrangement, p, r T) (T, error)`. For single precision, write `hthx.CorrectionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | flow arrangement: `Counterflow()`, `ParallelFlow()`, `ShellTube(passes)`, `CrossflowUnmixed()`, `CrossflowCmaxMixed()`, `CrossflowCminMixed()` or `CrossflowBothMixed()` | build it with a constructor; the shell count is at least 1 for `ShellTube` |
| `p` | `T` (`float64` or `float32`) | none | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | none | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** `T`. Correction factor F, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CorrectionFactor(hthx.ShellTube(2), 0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.993058
```

- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### `CrossflowBothMixedCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

- **Call:** `func CrossflowBothMixedCorrectionFactor[T Float](p, r T) (T, error)`. For single precision, write `hthx.CrossflowBothMixedCorrectionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | none | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | none | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** `T`. Correction factor F, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. P times R (or P, when R is at most 1) must be below 1 and below the peak heat share of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.CrossflowBothMixedCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.971569
```

- **Method:** Divides the counterflow NTU by the both-mixed NTU at the same heat share and capacity ratio.

### `Effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:** `func Effectiveness[T Float](arrangement Arrangement, ntu, cr T) (T, error)`. For single precision, write `hthx.Effectiveness[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | flow arrangement: `Counterflow()`, `ParallelFlow()`, `ShellTube(passes)`, `CrossflowUnmixed()`, `CrossflowCmaxMixed()`, `CrossflowCminMixed()` or `CrossflowBothMixed()` | build it with a constructor; the shell count is at least 1 for `ShellTube` |
| `ntu` | `T` (`float64` or `float32`) | none | exchanger size as NTU | finite and at least 0 |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. Effectiveness, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.Effectiveness(hthx.Counterflow(), 2.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.774600
```

- **Method:** Calls the effectiveness function for the selected arrangement.

### `Rate`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

- **Call:** `func Rate[T Float](arrangement Arrangement, tHotIn, tColdIn, cHot, cCold, ua T) (Rating[T], error)`. For single precision, write `hthx.Rate[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | flow arrangement: `Counterflow()`, `ParallelFlow()`, `ShellTube(passes)`, `CrossflowUnmixed()`, `CrossflowCmaxMixed()`, `CrossflowCminMixed()` or `CrossflowBothMixed()` | build it with a constructor; the shell count is at least 1 for `ShellTube` |
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `cHot` | `T` (`float64` or `float32`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `cCold` | `T` (`float64` or `float32`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | `T` (`float64` or `float32`) | W/K | exchanger conductance | finite and at least 0 |

- **Result:** `Rating[T]` with fields `Duty`, `THotOut` and `TColdOut`. A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.Rate(hthx.Counterflow(), 100.0, 20.0, 2.0, 3.0, 4.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f %.6f %.6f\n", value.Duty, value.THotOut, value.TColdOut)
```

```text
118.368050 40.815975 59.456017
```

- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `Ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:** `func Ntu[T Float](arrangement Arrangement, effectiveness, cr T) (T, error)`. For single precision, write `hthx.Ntu[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | flow arrangement: `Counterflow()`, `ParallelFlow()`, `ShellTube(passes)`, `CrossflowUnmixed()`, `CrossflowCmaxMixed()`, `CrossflowCminMixed()` or `CrossflowBothMixed()` | build it with a constructor; the shell count is at least 1 for `ShellTube` |
| `effectiveness` | `T` (`float64` or `float32`) | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | `T` (`float64` or `float32`) | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `T`. NTU, with no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.Ntu(hthx.Counterflow(), 0.5, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.810930
```

- **Method:** Calls the inverse function for the selected arrangement.

### `SizeUa`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

- **Call:** `func SizeUa[T Float](arrangement Arrangement, tHotIn, tColdIn, cHot, cCold, duty T) (T, error)`. For single precision, write `hthx.SizeUa[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | `Arrangement` | none | flow arrangement: `Counterflow()`, `ParallelFlow()`, `ShellTube(passes)`, `CrossflowUnmixed()`, `CrossflowCmaxMixed()`, `CrossflowCminMixed()` or `CrossflowBothMixed()` | build it with a constructor; the shell count is at least 1 for `ShellTube` |
| `tHotIn` | `T` (`float64` or `float32`) | °C or K | hot inlet temperature | any finite value |
| `tColdIn` | `T` (`float64` or `float32`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `cHot` | `T` (`float64` or `float32`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `cCold` | `T` (`float64` or `float32`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `duty` | `T` (`float64` or `float32`) | W | heat to move per second | finite and at least 0 |

- **Result:** `T`. Conductance in W/K.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` or `ErrNoConvergence` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.SizeUa(hthx.Counterflow(), 100.0, 20.0, 2.0, 3.0, 60.0)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
1.093929
```

- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### `ShellFP`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

- **Call:** `func ShellFP[T Float](ntu1, r T) (T, error)`. For single precision, write `hthx.ShellFP[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `T` (`float64` or `float32`) | no unit | UA / Cs, shell-side heat capacity rate | finite, at least 0 |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 (may exceed 1) |

- **Result:** `T`. P, no unit, in [0, min(1, 1/r)].
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellFP(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.564733
```

- **Method:** Counterflow relation at ntu1 and r.

### `ShellFNtu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

- **Call:** `func ShellFNtu1[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellFNtu1[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | requested P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. ntu1, no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellFNtu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.575364
```

- **Method:** Inverse counterflow relation.

### `ShellFCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

- **Call:** `func ShellFCorrectionFactor[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellFCorrectionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. F, no unit; always 1.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellFCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
1.000000
```

- **Method:** Checks the range, then returns 1.

### `ShellJP`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

- **Call:** `func ShellJP[T Float](ntu1, r T) (T, error)`. For single precision, write `hthx.ShellJP[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `T` (`float64` or `float32`) | no unit | UA / Cs | finite, at least 0 |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellJP(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.541854
```

- **Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### `ShellJNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

- **Call:** `func ShellJNtu1[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellJNtu1[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | requested P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. ntu1, no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellJNtu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.591247
```

- **Method:** Bracketed root search on the increasing relation of shell_j_p.

### `ShellJCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

- **Call:** `func ShellJCorrectionFactor[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellJCorrectionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. F, no unit, in (0, 1].
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellJCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.973136
```

- **Method:** Counterflow ntu1 divided by the J ntu1.

### `ShellJ2P`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

- **Call:** `func ShellJ2P[T Float](ntu1, r T) (T, error)`. For single precision, write `hthx.ShellJ2P[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `T` (`float64` or `float32`) | no unit | UA / Cs | finite, in [0, 50], with ntu1 (1 + r) at most 60 |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. P, no unit. P rises with ntu1 to a peak, then falls.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellJ2P(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.539788
```

- **Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### `ShellJ2Ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

- **Call:** `func ShellJ2Ntu1[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellJ2Ntu1[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | requested P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. ntu1, no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellJ2Ntu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.592189
```

- **Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### `ShellJ2CorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

- **Call:** `func ShellJ2CorrectionFactor[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellJ2CorrectionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. F, no unit, in (0, 1].
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellJ2CorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.971589
```

- **Method:** Counterflow ntu1 divided by the J two-pass ntu1.

### `ShellXP`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

- **Call:** `func ShellXP[T Float](ntu1, r T) (T, error)`. For single precision, write `hthx.ShellXP[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | `T` (`float64` or `float32`) | no unit | UA / Cs | finite, at least 0 |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. P, no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellXP(1.0, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.547490
```

- **Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### `ShellXNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

- **Call:** `func ShellXNtu1[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellXNtu1[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | requested P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. ntu1, no unit.
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellXNtu1(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.588626
```

- **Method:** crossflow_unmixed_ntu with the same conversion.

### `ShellXCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA X shell.

- **Call:** `func ShellXCorrectionFactor[T Float](p, r T) (T, error)`. For single precision, write `hthx.ShellXCorrectionFactor[float32](...)`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` (`float64` or `float32`) | no unit | P | finite in [0, 1] |
| `r` | `T` (`float64` or `float32`) | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `T`. F, no unit, in (0, 1].
- **Errors:**
  - Returns an error that matches `ErrInvalidInput` or `ErrNoValue` with `errors.Is`.
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that the error names (`Name` of `*InvalidInputError`), or the inputs in the cause.
- **Example:**

```go
value, err := hthx.ShellXCorrectionFactor(0.4, 0.5)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", value)
```

```text
0.977470
```

- **Method:** Counterflow ntu1 divided by the X ntu1.

### `PAndRU`

**In plain words:** Same as `p_and_r`, and it also gives the uncertainty of the result.

- **Call:** `func PAndRU[T Float](tIn, tOut, tOtherIn, tOtherOut Measured[T]) ([2]Result[T], error)`.
- **Inputs:** One `Measured[T]` for each input of `PAndR`, in the same order.
- **Result:** `[2]Result[T]`: P and R, each with its StdDev and Warning.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.PAndRU(hthx.Measured[float64]{Value: 20, StdDev: 0.5}, hthx.Measured[float64]{Value: 50, StdDev: 0.5}, hthx.Measured[float64]{Value: 100, StdDev: 0.5}, hthx.Measured[float64]{Value: 60, StdDev: 0.5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r[0].StdDev)
```

```text
0.007734
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

### `PAndRPropagate`

**In plain words:** Same as `p_and_r_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

- **Call:** `func PAndRPropagate[T Float](values, stdDevs []T, corr [][]T) ([2]Result[T], error)`.
- **Inputs:** Slices of values and std_devs, and a correlation matrix (`nil` is the identity).
- **Result:** `[2]Result[T]`: P and R, each with its StdDev, Warning and Gradient.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.PAndRPropagate([]float64{20, 50, 100, 60}, []float64{0.5, 0.5, 0.5, 0.5}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r[1].Gradient[0])
```

```text
0.044444
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

### `MeanTemperatureDifferenceU`

**In plain words:** Same as `mean_temperature_difference`, and it also gives the uncertainty of the result.

- **Call:** `func MeanTemperatureDifferenceU[T Float](arrangement Arrangement, tHotIn, tHotOut, tColdIn, tColdOut Measured[T]) (Result[T], error)`.
- **Inputs:** The arrangement, and one `Measured[T]` for each temperature.
- **Result:** `Result[T]` with StdDev and Warning.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.MeanTemperatureDifferenceU(hthx.Counterflow(), hthx.Measured[float64]{Value: 100, StdDev: 0.5}, hthx.Measured[float64]{Value: 60, StdDev: 0.5}, hthx.Measured[float64]{Value: 20, StdDev: 0.5}, hthx.Measured[float64]{Value: 50, StdDev: 0.5})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.StdDev)
```

```text
0.503461
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

### `MeanTemperatureDifferencePropagate`

**In plain words:** Same as `mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

- **Call:** `func MeanTemperatureDifferencePropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error)`.
- **Inputs:** The arrangement, slices of values and std_devs, and a correlation matrix (`nil` is the identity).
- **Result:** `Result[T]` with StdDev, Warning and Gradient.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.MeanTemperatureDifferencePropagate(hthx.Counterflow(), []float64{100, 60, 20, 50}, []float64{0.5, 0.5, 0.5, 0.5}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.Gradient[0])
```

```text
0.464795
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

### `PhaseChangeNtuU`

**In plain words:** Same as `phase_change_ntu`, and it also gives the uncertainty of the result.

- **Call:** `func PhaseChangeNtuU[T Float](effectiveness Measured[T]) (Result[T], error)`.
- **Inputs:** One `Measured[T]` for `effectiveness`.
- **Result:** `Result[T]` with StdDev and Warning.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.PhaseChangeNtuU(hthx.Measured[float64]{Value: 0.5, StdDev: 0.01})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.StdDev)
```

```text
0.020000
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

### `PhaseChangeNtuPropagate`

**In plain words:** Same as `phase_change_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

- **Call:** `func PhaseChangeNtuPropagate[T Float](values, stdDevs []T, corr [][]T) (Result[T], error)`.
- **Inputs:** Slices of one value and one std_dev, and a correlation matrix (`nil` is the identity).
- **Result:** `Result[T]` with StdDev, Warning and Gradient.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.PhaseChangeNtuPropagate([]float64{0.5}, []float64{0.01}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.Gradient[0])
```

```text
2.000000
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

### `UaFromTemperaturesU`

**In plain words:** Same as `ua_from_temperatures`, and it also gives the uncertainty of the result.

- **Call:** `func UaFromTemperaturesU[T Float](arrangement Arrangement, tHotIn, tHotOut, tColdIn, tColdOut, duty Measured[T]) (Result[T], error)`.
- **Inputs:** The arrangement, and one `Measured[T]` for each temperature and for the duty.
- **Result:** `Result[T]` with StdDev and Warning.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.UaFromTemperaturesU(hthx.Counterflow(), hthx.Measured[float64]{Value: 100, StdDev: 0.5}, hthx.Measured[float64]{Value: 60, StdDev: 0.5}, hthx.Measured[float64]{Value: 20, StdDev: 0.5}, hthx.Measured[float64]{Value: 50, StdDev: 0.5}, hthx.Measured[float64]{Value: 1000, StdDev: 10})
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.StdDev)
```

```text
0.335615
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

### `UaFromTemperaturesPropagate`

**In plain words:** Same as `ua_from_temperatures_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

- **Call:** `func UaFromTemperaturesPropagate[T Float](arrangement Arrangement, values, stdDevs []T, corr [][]T) (Result[T], error)`.
- **Inputs:** The arrangement, slices of five values and std_devs, and a correlation matrix (`nil` is the identity).
- **Result:** `Result[T]` with StdDev, Warning and Gradient.
- **Errors:** A std_dev or the correlation matrix that is not valid returns an error that matches `ErrBadStdDev` or `ErrBadCorrelation` with `errors.Is`; an error of the plain call is returned as it is; a result with no finite std_dev matches `ErrUnavailable`.
- **Example:**

```go
r, err := hthx.UaFromTemperaturesPropagate(hthx.Counterflow(), []float64{100, 60, 20, 50, 1000}, []float64{0.5, 0.5, 0.5, 0.5, 10}, nil)
if err != nil {
	fmt.Println("error:", err)
	return
}
fmt.Printf("%.6f\n", r.Gradient[4])
```

```text
0.022314
```

- **Method:** Propagates the exact derivatives with the input std_dev values (the correction factor of an arrangement without a closed form uses a central difference of the plain call).

## Errors

Every calculation returns `(result, error)`. The error is `nil` when the call works. Three values name the kinds of error:

| Test with `errors.Is` | Type for `errors.As` | Meaning |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` with `Name` and `Reason` | An input is outside its allowed range. `Name` is the input. |
| `ErrNoValue` | `*NoValueError` with `Reason` | The inputs are valid, but the result is not a finite number. |
| `ErrNoConvergence` | `*NoConvergenceError` with `Reason` | An iteration reached its step limit. |

`errors.Is` also works when your code wraps the error with `fmt.Errorf("context: %w", err)`. The error text is `invalid input {name}: {reason}`, `no value: {reason}` or `no convergence: {reason}`.

## Number types

- `float64` and `float32` are both supported, also named types with those underlying types.
- Single-precision calls calculate in `float32`. The result can differ from the `float64` result in the last digits.
- Shell passes and unit counts are `uint32`.
- `Rating[T]` holds the result of `Rate`: `Duty`, `THotOut` and `TColdOut`.
- `Arrangement` names the flow type. Build it with `Counterflow()`, `ParallelFlow()`, `ShellTube(passes)`, `CrossflowUnmixed()`, `CrossflowCmaxMixed()`, `CrossflowCminMixed()` or `CrossflowBothMixed()`.

## Accuracy

The Go code follows the same steps as the Rust code. Go calculates some functions (for example `exp` and `log`) with other algorithms. A Go result can therefore differ from the Rust result in the last digits. The two are not promised to be equal bit for bit.
The Go tests compare each result with stored reference values, made with mpmath at 70 digits. Each result stays within the bound of its row, the same bound that the Rust tests use. Single and double precision are both compared.
The largest error in the shared validation report is 16.5 times the machine epsilon multiplied by the scale of the row. These numbers are checks of stored rows. They are not a bound for every input.

## Release notes

- Rust 0.1.0 and 0.1.1 (2026-12-08) set the calculations that this library holds. They are all in this page.
- A release of this module is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. The number is the version of the Rust crate.
- Version 0 makes no promise of a stable interface.
- The constant `hthx.Version` holds the version.
- The list of Go releases is in [CHANGELOG.md](CHANGELOG.md).
- The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).
The package page is https://pkg.go.dev/ricemath.com/ht-hx. The guide is https://github.com/ricemath/ricemath-ht-hx/blob/HEAD/docs/go.md. To change the code, read [CONTRIBUTING.md](CONTRIBUTING.md).
The licence is MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).

## Technical notes

**Results and bits**

The Go functions take the same calculation steps as the Rust code. Go's `math` transcendental functions use algorithms different from Rust's `libm`; Go also computes the float32 transcendental operations in float64 before rounding back. A Go result can therefore differ from Rust in the last bits: results are not promised to be bit-identical. Go tests hold every result within the tolerance of each fixture row, using the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product, preventing an architecture from fusing it into an FMA (fused multiply-add) with a different rounding result.

**Tests**

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, and the following additional tables under `tests/data/`, each with its `_f32.tsv` pair: `series_units.tsv`, `both_mixed_inverse.tsv`, `crossflow_approximation.tsv`, `mean_difference.tsv`, `sizing.tsv` and `flow_profiles.tsv`. They also check error categories, input order, inverse round trips and properties. The five examples run as Go output tests. The document tests compare the two marked snippets and their output exactly, and check all 37 function mappings.

Run the full repository gate from the root: `nice -n 10 tools/gate.sh`.

Its Go steps run these commands from `go/`, with `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`. Formatting tools must print no paths. The gate also checks that the module has no `require` and no `go.sum`. Tools that are not installed are reported as skipped by the gate.

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` uses `go/.golangci.yml`. The race detector requires a C compiler; without one the gate runs tests with `CGO_ENABLED=0` and reports the race step as skipped. Cross builds use no cgo:

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The last target checks a big-endian build. These cross builds do not execute the tests on those targets. To check just the examples and document:

```sh
go test -race -run 'Example|Docs' -v ./...
```

**cgo package**

Import `ricemath.com/ht-hx/cgo` as `hthxcgo` for Rust results through the C library. First run `cargo build --release -p ricemath-ht-hx-capi` from the repository root. This needs cgo and a C compiler; linking uses `dl`, `pthread`, and `m`. Its 22 calculations support float64 and F32 variants, with hthx arrangements, ratings, and typed errors. Pure-Go-only functions are listed in the package documentation; with `CGO_ENABLED=0` only that documentation builds. Choose pure Go `hthx` by default for its full API and cross compilation; choose `hthxcgo` to match Rust's exact floating-point results. Run `go test -run '^$' -bench . -benchtime 1x ./cgo/` from `go/`. Benchmarks use the first successful fixture row, read before timing. One run on Intel Xeon E5-2650 v4 follows; one iteration includes cold-call overhead and is not a throughput estimate.

| Benchmark | ns/op |
|---|---:|
| CounterflowEffectivenessGo | 13554 |
| CounterflowEffectivenessCgo | 13237 |
| CrossflowCmaxMixedEffectivenessGo | 1177 |
| CrossflowCmaxMixedEffectivenessCgo | 16079 |

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
