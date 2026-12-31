# ricemath-ht-hx for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
This page is for Visual Basic .NET (VB.NET) on .NET 10 or later.
Visual Basic calls the C# assembly `RiceMath.HtHx`. That assembly calls the RiceMath C library.
VBA in Office (Excel, Word and others) is not covered here. For Excel, read the page [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md).

## Install

Install the package with `dotnet add package RiceMath.HtHx`.

If the registry does not have this version, build it from the source:

1. Build the C library:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

2. In your project file, add a project reference to the C# project. Use the path of your copy of this repository:

```xml
<ItemGroup>
  <ProjectReference Include="<path of the copy>/csharp/src/RiceMath.HtHx.csproj" />
</ItemGroup>
```

3. Set the environment variable `RICEMATH_HT_HX_LIB` to the full path of the C library from step 1. The file is in `target/release/`. Its name is `libricemath_ht_hx_capi.so` on Linux, `libricemath_ht_hx_capi.dylib` on macOS and `ricemath_ht_hx_capi.dll` on Windows.

The folder `vb/example` has a complete project that you can copy.

## Example

```vb
Imports System
Imports RiceMath.HtHx

Module Example
    Sub Main()
        Dim plain As Double = Hthx.CounterflowEffectiveness(2.0, 0.5)
        Console.WriteLine(plain.ToString("R", Globalization.CultureInfo.InvariantCulture))
        Dim rating As Rating = Hthx.Rate(Arrangement.Counterflow, 1UI, 400.0, 300.0, 10.0, 20.0, 15.0)
        Console.WriteLine("Duty: " & rating.Duty.ToString("F3", Globalization.CultureInfo.InvariantCulture))
        Dim result As UncertainResult = Hthx.CounterflowEffectiveness(New Measured(2.0, 0.01), Measured.Exact(0.5))
        Console.WriteLine(result)
        Try
            Hthx.CounterflowEffectiveness(-1.0, 1.0)
        Catch ex As HtHxException
            Console.WriteLine(ex.Kind.ToString() & " " & ex.Field & " " & ex.InputPosition.ToString(Globalization.CultureInfo.InvariantCulture))
        End Try
    End Sub
End Module
```

The program prints:

```text
0.7746003264394359
Duty: 690.785
0.7746003264394359 +/- 0.001381023432008865
InvalidInput ntu 0
```

The first line is a plain call. The second line is a structure with three results: `Duty`, `THotOut` and `TColdOut`.
The third line is a result with a standard deviation. The last line is a rejected input.

Write `400.0` and not `400` for a value with a fraction. A call with only whole numbers can pick the `Single` form of a method.
Write `1UI` for a number of shell passes: it is a `UInteger`.

## How to read an error

A call that the library rejects raises `HtHxException`. Use `Try` and `Catch` to read it.
`Kind` is an `ErrorKind`: `InvalidInput`, `NoValue`, `NoConvergence`, `NullPointer`, `Panic`, `UnknownError` or `LibraryNotFound`.
`Field` is the name of the input at fault. `InputPosition` is its place, counted from 0, or -1 when no input is named.
`Reason` is a short text. `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` give more detail when the library has it; each is `Nothing` when it has not.
The program goes on after an error.

## Numbers with a standard deviation

Use this part only when your inputs are measured and you want the standard deviation of the result.
A `Measured` is a value and a standard deviation: `New Measured(2.0, 0.01)`. Use `Measured.Exact(0.5)` for an exact input.
A standard deviation that is negative, infinite or NaN raises an `HtHxException` that names `std_dev`.
Each method that you can call with numbers has a method of the same name that takes a `Measured` for each real input, in the order of the plain call.
The result is an `UncertainResult` with `Value` (the same bits as the plain call), `StdDev`, `Gradient` and `Warnings`.
A method with several outputs gives a list of `UncertainResult`, one for each output.
`Warnings` holds notes. The note `near_limit` means that an input is within 2 standard deviations of a limit or seam of the formula.
The result is still complete, and a note is not an error. `ToString` shows the notes after the result, as in the third line of the example.
An output can be unavailable. `IsAvailable` is then `False` and `Reason` says why. To read `Value`, `StdDev` or `Gradient` of that output raises an `HtHxException`.

## Functions

Each function is a `Shared` method of the class `Hthx`. Method names are the function names in PascalCase.
A method with `Double` arguments uses the 64-bit form. A method with `Single` arguments uses the 32-bit form.
Arguments are in the order of the Inputs list. Where a function has an arrangement, give the `Arrangement` and then the number of shell passes as a `UInteger`.
A result with several values is a structure: `PAndR`, `Temperatures`, `Rating` and `Peak`, and `PAndRF32`, `TemperaturesF32`, `RatingF32` and `PeakF32` for the 32-bit form.
Use one temperature unit for all temperatures.
`Hthx.Version()` gives the version of the native library.
Methods keep no memory after they return and can run from more than one thread.

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, correction_factor_u, correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate, log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The names that end in `_u` or `_propagate` in that list are the Rust names of the uncertain forms. Visual Basic has them as overloads that take `Measured`.
The batch functions are in the Rust library only.
The Rust functions that work on number types are not in Visual Basic, because .NET already has them.

| Function | What it does |
| --- | --- |
| `CounterflowEffectiveness` | Tells you what share of the possible heat a device moves when the streams travel in opposite directions. |
| `ParallelFlowEffectiveness` | Tells you what share of the possible heat a device moves when both streams travel in the same direction. |
| `PhaseChangeEffectiveness` | Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. |
| `ShellTubeEffectiveness` | Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. |
| `CrossflowUnmixedEffectiveness` | Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. |
| `CrossflowUnmixedEffectivenessApprox` | Estimates what share of the possible heat moves when both crossing streams stay in separate channels. |
| `CrossflowCmaxMixedEffectiveness` | Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. |
| `CrossflowCminMixedEffectiveness` | Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. |
| `CrossflowBothMixedEffectiveness` | Tells you what share of the possible heat moves when both crossing streams can mix across their widths. |
| `CounterflowNtu` | Finds the size needed for a requested heat share when streams travel in opposite directions. |
| `ParallelFlowNtu` | Finds the size needed for a requested heat share when both streams travel in the same direction. |
| `PhaseChangeNtu` | Finds the size needed when one stream boils or condenses at a fixed temperature. |
| `ShellTubeNtu` | Finds the total size needed across equal shell-and-tube casings. |
| `CrossflowUnmixedNtu` | Finds the size needed when both crossing streams stay in separate channels. |
| `CrossflowCmaxMixedNtu` | Finds the size needed when the crossing stream with the larger heat capacity rate can mix. |
| `CrossflowCminMixedNtu` | Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. |
| `CrossflowBothMixedNtu` | Finds the smaller size that gives a requested heat share when both crossing streams can mix. |
| `CrossflowBothMixedPeak` | Finds the size that moves the largest heat share when both crossing streams can mix. |
| `SeriesCounterflowEffectiveness` | Finds the heat share of a group from the heat share of one equal unit. |
| `SeriesCounterflowUnitEffectiveness` | Finds the heat share each equal unit must provide to reach the requested share for the whole group. |
| `SeriesParallelEffectiveness` | Finds the heat share of a group from the heat share of one equal unit. |
| `SeriesParallelUnitEffectiveness` | Finds the heat share each equal unit must provide to reach the requested share for the whole group. |
| `CounterflowTemperaturesAt` | Finds how warm both streams are at a chosen position inside the device. |
| `ParallelFlowTemperaturesAt` | Finds how warm both streams are at a chosen position inside the device. |
| `LogMeanTemperatureDifference` | Finds one mean temperature difference from the differences at the two ends. |
| `CounterflowLmtd` | Finds the mean temperature difference from the four temperatures at the ends. |
| `ParallelFlowLmtd` | Finds the mean temperature difference from the four temperatures at the ends. |
| `PAndR` | Turns four stream temperatures into the two ratios used to correct the mean temperature difference. |
| `MeanTemperatureDifference` | Finds the mean temperature difference that drives heat through the selected device. |
| `UaFromTemperatures` | Finds the conductance needed to move a known heat duty between known end temperatures. |
| `ShellTubeCorrectionFactor` | Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. |
| `ShellTubeMaxP` | Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. |
| `CorrectionFactor` | Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. |
| `Effectiveness` | Finds what share of the possible heat a device moves for the flow arrangement you select. |
| `Rate` | Finds how much heat a device moves and how warm both streams will be when they leave. |
| `Ntu` | Finds the size needed for a requested heat share with the flow arrangement you select. |
| `SizeUa` | Finds the conductance needed to move a requested heat duty. |
| `ShellFP` | Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. |
| `ShellFNtu1` | Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P. |
| `ShellFCorrectionFactor` | Gives the correction factor of a TEMA F shell with two tube passes. |
| `ShellJP` | Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle. |
| `ShellJNtu1` | Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P. |
| `ShellJCorrectionFactor` | Gives the correction factor of a TEMA J shell, one tube pass. |
| `ShellJ2P` | Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle. |
| `ShellJ2Ntu1` | Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch. |
| `ShellJ2CorrectionFactor` | Gives the correction factor of a TEMA J shell, two tube passes. |
| `ShellXP` | Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. |
| `ShellXNtu1` | Finds ntu1 = UA / Cs of a TEMA X shell for a requested P. |
| `ShellXCorrectionFactor` | Gives the correction factor of a TEMA X shell. |

### `CounterflowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `ParallelFlowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `PhaseChangeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `ShellTubeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CrossflowUnmixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CrossflowUnmixedEffectivenessApprox`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CrossflowCmaxMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CrossflowCminMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CrossflowBothMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CounterflowNtu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. Visual Basic gets an `HtHxException`.

### `ParallelFlowNtu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. Visual Basic gets an `HtHxException`.

### `PhaseChangeNtu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. Visual Basic gets an `HtHxException`.

### `ShellTubeNtu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. Visual Basic gets an `HtHxException`.

### `CrossflowUnmixedNtu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. Visual Basic gets an `HtHxException`.

### `CrossflowCmaxMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. Visual Basic gets an `HtHxException`.

### `CrossflowCminMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. Visual Basic gets an `HtHxException`.

### `CrossflowBothMixedNtu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. Visual Basic gets an `HtHxException`.

### `CrossflowBothMixedPeak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. Visual Basic gets an `HtHxException`.

### `SeriesCounterflowEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `unitEffectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. Visual Basic gets an `HtHxException`.

### `SeriesCounterflowUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. Visual Basic gets an `HtHxException`.

### `SeriesParallelEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `unitEffectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. Visual Basic gets an `HtHxException`.

### `SeriesParallelUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. Visual Basic gets an `HtHxException`.

### `CounterflowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; finite and at most `tHotIn`.
- `cHot`: W/K; hot heat capacity rate; finite and greater than 0.
- `cCold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. Visual Basic gets an `HtHxException`.

### `ParallelFlowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; finite and at most `tHotIn`.
- `cHot`: W/K; hot heat capacity rate; finite and greater than 0.
- `cCold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. Visual Basic gets an `HtHxException`.

### `LogMeanTemperatureDifference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Inputs:**

- `dtA`: K or °C difference; first end difference; finite and greater than 0.
- `dtB`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CounterflowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. Visual Basic gets an `HtHxException`.

### `ParallelFlowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. Visual Basic gets an `HtHxException`.

### `PAndR`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Inputs:**

- `tIn`: °C or K; chosen stream inlet; any finite value.
- `tOut`: same temperature unit; chosen stream outlet; any finite value.
- `tOtherIn`: same temperature unit; other stream inlet; any finite value.
- `tOtherOut`: same temperature unit; other stream outlet; any finite value.

**Result:** A pair `[p, r]`, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. Visual Basic gets an `HtHxException`.

### `MeanTemperatureDifference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. Visual Basic gets an `HtHxException`.

### `UaFromTemperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. Visual Basic gets an `HtHxException`.

### `ShellTubeCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. Visual Basic gets an `HtHxException`.

### `ShellTubeMaxP`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive.

**It fails when:** An input is outside its allowed range, or the result is not finite. Visual Basic gets an `HtHxException`.

### `CorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. Visual Basic gets an `HtHxException`.

### `Effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. Visual Basic gets an `HtHxException`.

### `Rate`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; finite and at most `tHotIn`.
- `cHot`: W/K; hot heat capacity rate; finite and greater than 0.
- `cCold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.

**Result:** A `Rating` with `duty` in W and `tHotOut` and `tColdOut` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. Visual Basic gets an `HtHxException`.

### `Ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. Visual Basic gets an `HtHxException`.

### `SizeUa`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; finite and at most `tHotIn`.
- `cHot`: W/K; hot heat capacity rate; finite and greater than 0.
- `cCold`: W/K; cold heat capacity rate; finite and greater than 0.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. Visual Basic gets an `HtHxException`.

### `ShellFP`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Call:** `public static double ShellFP(double ntu1, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellFNtu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Call:** `public static double ShellFNtu1(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellFCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Call:** `public static double ShellFCorrectionFactor(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellJP`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Call:** `public static double ShellJP(double ntu1, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellJNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Call:** `public static double ShellJNtu1(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellJCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Call:** `public static double ShellJCorrectionFactor(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellJ2P`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Call:** `public static double ShellJ2P(double ntu1, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellJ2Ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Call:** `public static double ShellJ2Ntu1(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellJ2CorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Call:** `public static double ShellJ2CorrectionFactor(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellXP`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Call:** `public static double ShellXP(double ntu1, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellXNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Call:** `public static double ShellXNtu1(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

### `ShellXCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA X shell.

**Call:** `public static double ShellXCorrectionFactor(double p, double r)`. The overload with `float` gives single precision.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. Visual Basic gets an `HtHxException`.

**Example:**

## Release notes

Install the package with `dotnet add package RiceMath.HtHx` as shown above.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
