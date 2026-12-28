# ricemath-ht-hx for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
The Swift package is `RiceMathHtHx`. It calls the RiceMath C library.
It is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

The package is not on a package index. Build it from the source in this repository.
You need Swift 6 and a Rust toolchain.

1. Build the C library:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

2. In your `Package.swift`, add a path dependency on the `swift/` folder of this repository:

```swift
dependencies: [
    .package(path: "../ricemath-ht-hx/swift")
],
targets: [
    .executableTarget(name: "MyProgram", dependencies: [
        .product(name: "RiceMathHtHx", package: "swift")
    ])
]
```

3. Tell the linker where the C library is. Use the full path of the `target/release` folder:

```sh
swift build -Xlinker -L -Xlinker /path/to/ricemath-ht-hx/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-ht-hx/target/release
```

The package has no other dependency.

## Example

```swift
import Foundation
import RiceMathHtHx

func show(_ label: String, _ value: Double) {
    print("\(label): \(String(format: "%.6f", value))")
}

do {
    show("Effectiveness", try counterflowEffectiveness(ntu: 1.0, cr: 1.0))
    let rating = try rate(
        arrangement: .counterflow, shellPasses: 1,
        tHotIn: 400.0, tColdIn: 300.0, cHot: 10.0, cCold: 20.0, ua: 15.0)
    show("Duty", rating.duty)
    show("Hot outlet", rating.tHotOut)
    let measured = try counterflowEffectiveness(
        ntu: Measured(1.0, stdDev: 0.1), cr: Measured(1.0, stdDev: 0.0))
    show("Effectiveness (measured)", measured.value)
    show("Standard deviation", measured.stdDev)
    print("Note: \(measured.note?.text ?? "none")")
    _ = try counterflowEffectiveness(ntu: -1.0, cr: 1.0)
} catch {
    print(error)
}
```

The program prints:

```text
Effectiveness: 0.500000
Duty: 690.785408
Hot outlet: 330.921459
Effectiveness (measured): 0.500000
Standard deviation: 0.025000
Note: none
invalid_input in input ntu (position 0): must be finite and at least 0
```

Write `400.0` and not `400` for a value with a fraction. A call with a plain number uses the `Double` form.
Give a `Float` value to use the `Float` form.

## How to read an error

A call that the library rejects throws `HtHxError`.
`kind` is an `ErrorKind`: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic` or `unknownError`.
`field` is the name of the input at fault and `inputPosition` is its place, counted from 0, or `nil` when no input is named.
`reason` is a short text and `status` is the status number of the C call.
Print the error to see all of this in one line. The program goes on after an error: the last line of the example above shows the text.

## How to read a result with a standard deviation

Give a `Measured` value (a number and its standard deviation) to a function to get a `MeasuredResult`. The 32-bit forms are `MeasuredFloat` and `MeasuredResultFloat`.
`value` is the result and `stdDev` is its standard deviation.
`note` is `nil` when there is nothing to report. Read `note` after each call: a call that succeeds can still have a note.
A note has a `kind` (`nearLimit` means the result is near a limit of the formula; `unavailable` means `value` and `stdDev` are not a number), the `inputPosition` of the input that it names, and a short `text`.

## Functions

Each function is a free function of the module `RiceMathHtHx`. Names are in lowerCamelCase and every argument has its label.
A call with `Double` arguments uses the 64-bit form. A call with `Float` arguments uses the 32-bit form.
A call with `Measured` arguments gives the result with a standard deviation. The `Float` and `Measured` forms share the line of the table.
Where a function has an arrangement, give the `Arrangement` and then the number of shell passes.
A result with several values is a struct (`Rating`, `Peak`, `PAndR` and `Temperatures`; the forms with `Float`, `Measured` and `MeasuredFloat` at the end of the name are for the other argument types).
Use one temperature unit for all temperatures.
`version()` gives the version of the C library.
The functions keep no memory after they return and can run from more than one thread.
The lower-level `propagate` calls of the C library are not in the package, because the `Measured` calls do the same work. Each of them is in the file `swift/not-in-this-package.tsv` with its reason.

<!-- functions:begin -->

| Function | Inputs (with units) | Result (with unit) |
| --- | --- | --- |
| `correctionFactor(arrangement:shellPasses:p:r:)` | `arrangement` (no unit), `p` (no unit), `r` (no unit) | Correction factor F, with no unit. |
| `counterflowEffectiveness(ntu:cr:)` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `counterflowLmtd(tHotIn:tHotOut:tColdIn:tColdOut:)` | `t_hot_in` (°C or K), `t_hot_out` (same temperature unit), `t_cold_in` (same temperature unit), `t_cold_out` (same temperature unit) | LMTD in K or °C difference. |
| `counterflowNtu(effectiveness:cr:)` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `counterflowTemperaturesAt(tHotIn:tColdIn:cHot:cCold:ua:z:)` | `t_hot_in` (°C or K), `t_cold_in` (same temperature unit), `c_hot` (W/K), `c_cold` (W/K), `ua` (W/K), `z` (no unit) | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. |
| `crossflowBothMixedCorrectionFactor(p:r:)` | `p` (no unit), `r` (no unit) | Correction factor F, with no unit. |
| `crossflowBothMixedEffectiveness(ntu:cr:)` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowBothMixedNtu(effectiveness:cr:)` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `crossflowBothMixedPeak(cr:)` | `cr` (no unit) | A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. |
| `crossflowCmaxMixedEffectiveness(ntu:cr:)` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowCmaxMixedNtu(effectiveness:cr:)` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `crossflowCminMixedEffectiveness(ntu:cr:)` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowCminMixedNtu(effectiveness:cr:)` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `crossflowUnmixedEffectiveness(ntu:cr:)` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowUnmixedEffectivenessApprox(ntu:cr:)` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowUnmixedNtu(effectiveness:cr:)` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `effectiveness(arrangement:shellPasses:ntu:cr:)` | `arrangement` (no unit), `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `logMeanTemperatureDifference(dtA:dtB:)` | `dt_a` (K or °C difference), `dt_b` (same difference unit) | The log mean temperature difference, in the input difference unit. |
| `meanTemperatureDifference(arrangement:shellPasses:tHotIn:tHotOut:tColdIn:tColdOut:)` | `a` (no unit), `t_hot_in` (°C or K), `t_hot_out` (same temperature unit), `t_cold_in` (same temperature unit), `t_cold_out` (same temperature unit) | The corrected mean temperature difference in K or °C difference. |
| `ntu(arrangement:shellPasses:effectiveness:cr:)` | `arrangement` (no unit), `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit. |
| `pAndR(tIn:tOut:tOtherIn:tOtherOut:)` | `t_in` (°C or K), `t_out` (same temperature unit), `t_other_in` (same temperature unit), `t_other_out` (same temperature unit) | A pair `[p, r]`, with no unit. |
| `parallelFlowEffectiveness(ntu:cr:)` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `parallelFlowLmtd(tHotIn:tHotOut:tColdIn:tColdOut:)` | `t_hot_in` (°C or K), `t_hot_out` (same temperature unit), `t_cold_in` (same temperature unit), `t_cold_out` (same temperature unit) | LMTD in K or °C difference. |
| `parallelFlowNtu(effectiveness:cr:)` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `parallelFlowTemperaturesAt(tHotIn:tColdIn:cHot:cCold:ua:z:)` | `t_hot_in` (°C or K), `t_cold_in` (same temperature unit), `c_hot` (W/K), `c_cold` (W/K), `ua` (W/K), `z` (no unit) | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. |
| `phaseChangeEffectiveness(ntu:)` | `ntu` (no unit) | Effectiveness, with no unit. |
| `phaseChangeNtu(effectiveness:)` | `effectiveness` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `rate(arrangement:shellPasses:tHotIn:tColdIn:cHot:cCold:ua:)` | `arrangement` (no unit), `t_hot_in` (°C or K), `t_cold_in` (same temperature unit), `c_hot` (W/K), `c_cold` (W/K), `ua` (W/K) | A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. |
| `seriesCounterflowEffectiveness(unitEffectiveness:cr:units:)` | `unit_effectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of the group, with no unit. |
| `seriesCounterflowUnitEffectiveness(effectiveness:cr:units:)` | `effectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of one unit, with no unit. |
| `seriesParallelEffectiveness(unitEffectiveness:cr:units:)` | `unit_effectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of the group, with no unit. |
| `seriesParallelUnitEffectiveness(effectiveness:cr:units:)` | `effectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of one unit, with no unit. |
| `shellFCorrectionFactor(p:r:)` | `p` (no unit), `r` (no unit) | F, no unit; always 1. |
| `shellFNtu1(p:r:)` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellFP(ntu1:r:)` | `ntu1` (no unit), `r` (no unit) | P, no unit, in [0, min(1, 1/r)]. |
| `shellJ2CorrectionFactor(p:r:)` | `p` (no unit), `r` (no unit) | F, no unit, in (0, 1]. |
| `shellJ2Ntu1(p:r:)` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellJ2P(ntu1:r:)` | `ntu1` (no unit), `r` (no unit) | P, no unit. P rises with ntu1 to a peak, then falls. |
| `shellJCorrectionFactor(p:r:)` | `p` (no unit), `r` (no unit) | F, no unit, in (0, 1]. |
| `shellJNtu1(p:r:)` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellJP(ntu1:r:)` | `ntu1` (no unit), `r` (no unit) | P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. |
| `shellTubeCorrectionFactor(p:r:shellPasses:)` | `p` (no unit), `r` (no unit), `shell_passes` (count, no unit) | Correction factor F, with no unit. |
| `shellTubeEffectiveness(ntu:cr:shellPasses:)` | `ntu` (no unit), `cr` (no unit), `shell_passes` (count, no unit) | Effectiveness, with no unit. |
| `shellTubeMaxP(r:shellPasses:)` | `r` (no unit), `shell_passes` (count, no unit) | The limiting P, with no unit; use a smaller P when R is positive. |
| `shellTubeNtu(effectiveness:cr:shellPasses:)` | `effectiveness` (no unit), `cr` (no unit), `shell_passes` (count, no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `shellXCorrectionFactor(p:r:)` | `p` (no unit), `r` (no unit) | F, no unit, in (0, 1]. |
| `shellXNtu1(p:r:)` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellXP(ntu1:r:)` | `ntu1` (no unit), `r` (no unit) | P, no unit. |
| `sizeUa(arrangement:shellPasses:tHotIn:tColdIn:cHot:cCold:duty:)` | `arrangement` (no unit), `t_hot_in` (°C or K), `t_cold_in` (same temperature unit), `c_hot` (W/K), `c_cold` (W/K), `duty` (W) | Conductance in W/K. |
| `uaFromTemperatures(arrangement:shellPasses:tHotIn:tHotOut:tColdIn:tColdOut:duty:)` | `a` (no unit), `t_hot_in` (°C or K), `t_hot_out` (same temperature unit), `t_cold_in` (same temperature unit), `t_cold_out` (same temperature unit), `duty` (W) | Conductance in W/K. |

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate, correction_factor_u, correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate

### `correctionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

### `counterflowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

### `counterflowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

### `counterflowNtu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

### `counterflowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

### `crossflowBothMixedCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

### `crossflowBothMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

### `crossflowBothMixedNtu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

### `crossflowBothMixedPeak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

### `crossflowCmaxMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

### `crossflowCmaxMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

### `crossflowCminMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

### `crossflowCminMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

### `crossflowUnmixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

### `crossflowUnmixedEffectivenessApprox`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

### `crossflowUnmixedNtu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

### `effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

### `logMeanTemperatureDifference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

### `meanTemperatureDifference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

### `ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

### `pAndR`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

### `parallelFlowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

### `parallelFlowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

### `parallelFlowNtu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

### `parallelFlowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

### `phaseChangeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

### `phaseChangeNtu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

### `rate`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

### `seriesCounterflowEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

### `seriesCounterflowUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

### `seriesParallelEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

### `seriesParallelUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

### `shellFCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

### `shellFNtu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

### `shellFP`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

### `shellJ2CorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

### `shellJ2Ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

### `shellJ2P`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

### `shellJCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

### `shellJNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

### `shellJP`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

### `shellTubeCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

### `shellTubeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

### `shellTubeMaxP`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

### `shellTubeNtu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

### `shellXCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA X shell.

### `shellXNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

### `shellXP`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

### `sizeUa`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

### `uaFromTemperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

<!-- functions:end -->

## Release notes

This is the first release of the Swift package. It has all the functions of the C library, in the 64-bit, 32-bit and standard deviation forms.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
