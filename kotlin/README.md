# ricemath-ht-hx for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
The Kotlin package is `com.ricemath.hthx.kotlin`. It is a thin layer over the Java package of this library, and gives named arguments, default arguments and results with field names. It does no calculation of its own.
It runs on the desktop and server JVM with Java 22 or later. It does not run on Android.

## Install

Build the package from the source folders of this repository with `javac` and `kotlinc`. You need Java 22 or later and Kotlin 2 or later.

1. Build the C library:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

2. Compile the Java classes and then the Kotlin source:

```sh
mkdir -p build/java build/kotlin
javac --release 22 -d build/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp build/java -d build/kotlin kotlin/src/main/kotlin/com/ricemath/hthx/kotlin/*.kt
```

3. Put `build/kotlin`, `build/java` and `kotlin-stdlib.jar` on the class path of your program.

4. Start the program with `--enable-native-access=ALL-UNNAMED` and set the system property `ricemath.ht-hx.lib` to the full path of the C library from step 1. It is in `target/release/`. For example, use `-Dricemath.ht-hx.lib=<path>`.

The Java page, [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md), tells how the library file is found when you do not set the property.

## Example

```kotlin
import com.ricemath.hthx.kotlin.Arrangement
import com.ricemath.hthx.kotlin.HtHxException
import com.ricemath.hthx.kotlin.Hx
import com.ricemath.hthx.kotlin.Measured
import java.util.Locale

fun main() {
    val effectiveness = Hx.counterflowEffectiveness(ntu = 1.0, cr = 1.0)
    println(String.format(Locale.ROOT, "Effectiveness: %.6f", effectiveness))
    val rating = Hx.rate(
        Arrangement.COUNTERFLOW, tHotIn = 400.0, tColdIn = 300.0, cHot = 10.0, cCold = 20.0, ua = 15.0,
    )
    println(String.format(Locale.ROOT, "Duty: %.3f", rating.duty))
    println(String.format(Locale.ROOT, "Hot outlet: %.3f", rating.tHotOut))
    val measured = Hx.counterflowEffectiveness(Measured(1.0, 0.1), Measured(1.0))
    println(String.format(Locale.ROOT, "With uncertainty: %.4f +/- %.4f", measured.value(), measured.stdDev()))
    println("Warnings: " + measured.warnings())
    try {
        Hx.counterflowEffectiveness(ntu = -1.0, cr = 1.0)
    } catch (error: HtHxException) {
        println(error.message)
    }
}
```

The program prints:

```text
Effectiveness: 0.500000
Duty: 690.785
Hot outlet: 330.921
With uncertainty: 0.5000 +/- 0.0250
Warnings: []
INVALID_INPUT in input ntu (position 0): must be finite and at least 0
```

Write `400.0` and not `400` for a value with a fraction: Kotlin does not change a whole number to a `Double`.

## How to read an error

A call that the library rejects throws `HtHxException`. It is an unchecked exception.
`kind()` gives an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` or `LIBRARY_NOT_FOUND`.
`field()` is the name of the input at fault and `inputPosition()` is its place, counted from 0, or -1 when no input is named.
`reason()` is a short text. `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give more detail when the library has it.
The program goes on after an error. The error text is in the last line of the example above.

## How to read a result with a standard deviation

Give a `Measured(value, stdDev)` for each input that has a standard deviation. `Measured(x)` is a number with a standard deviation of 0.
The call then returns an `UncertainResult`, or a list of them when the function has more than one result.
`value()` is the result and `stdDev()` is its standard deviation. `gradient()` is the change of the result for a change of each input.
`warnings()` is the list of notes for the call. A note such as `near_limit` tells you that an input is close to the edge of its allowed range, so the standard deviation may be too small.
When a result cannot be given, `isAvailable()` is false, `reason()` tells why, and `value()` throws `HtHxException`.

## Functions

Each function is a function of the object `Hx`. Names are the function names in lowerCamelCase.
A call with `Double` arguments uses the 64-bit form. A call with `Float` arguments uses the 32-bit form. A call with `Measured` arguments is the form with a standard deviation.
Where a function has an arrangement, give the `Arrangement`. The number of shell passes is `shellPasses`, and it is 1 when you leave it out.
A result with several values has field names: `Rating` (`duty`, `tHotOut`, `tColdOut`), `Peak` (`ntu`, `effectiveness`), `PAndR` (`p`, `r`) and `Temperatures` (`hot`, `cold`). The 32-bit forms end in `F32`.
Use one temperature unit for all temperatures.
`Hx.version()` gives the version of the native library.
Every function of the table has a `Double` form, a `Float` form and a `Measured` form, except where the Forms column shows fewer.
The C library has no `bulk` or `batch` call at this time.

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Inputs, with units | Result, with unit | Forms |
|---|---|---|---|
| `Hx.correctionFactor` | `arrangement` no unit; `p` no unit; `r` no unit | Correction factor F, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.counterflowEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.counterflowLmtd` | `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit | LMTD in K or °C difference. | `Double`, `Float`, `Measured` |
| `Hx.counterflowNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.counterflowTemperaturesAt` | `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `ua` W/K; `z` no unit | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedCorrectionFactor` | `p` no unit; `r` no unit | Correction factor F, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedPeak` | `cr` no unit | A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowCmaxMixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowCmaxMixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.crossflowCminMixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowCminMixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.crossflowUnmixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowUnmixedEffectivenessApprox` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowUnmixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.effectiveness` | `arrangement` no unit; `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.logMeanTemperatureDifference` | `dtA` K or °C difference; `dtB` same difference unit | The log mean temperature difference, in the input difference unit. | `Double`, `Float`, `Measured` |
| `Hx.meanTemperatureDifference` | `a` no unit; `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit | The corrected mean temperature difference in K or °C difference. | `Double`, `Float`, `Measured` |
| `Hx.ntu` | `arrangement` no unit; `effectiveness` no unit; `cr` no unit | NTU, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.pAndR` | `tIn` °C or K; `tOut` same temperature unit; `tOtherIn` same temperature unit; `tOtherOut` same temperature unit | A pair `[p, r]`, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowLmtd` | `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit | LMTD in K or °C difference. | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowTemperaturesAt` | `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `ua` W/K; `z` no unit | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. | `Double`, `Float`, `Measured` |
| `Hx.phaseChangeEffectiveness` | `ntu` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.phaseChangeNtu` | `effectiveness` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.rate` | `arrangement` no unit; `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `ua` W/K | A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesCounterflowEffectiveness` | `unitEffectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of the group, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesCounterflowUnitEffectiveness` | `effectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of one unit, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesParallelEffectiveness` | `unitEffectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of the group, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesParallelUnitEffectiveness` | `effectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of one unit, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellFCorrectionFactor` | `p` no unit; `r` no unit | F, no unit | `Double`, `Float`, `Measured` |
| `Hx.shellFNtu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellFP` | `ntu1` no unit; `r` no unit | P, no unit, in [0, min(1, 1/r)]. | `Double`, `Float`, `Measured` |
| `Hx.shellJ2CorrectionFactor` | `p` no unit; `r` no unit | F, no unit, in (0, 1]. | `Double`, `Float`, `Measured` |
| `Hx.shellJ2Ntu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellJ2P` | `ntu1` no unit; `r` no unit | P, no unit. P rises with ntu1 to a peak, then falls. | `Double`, `Float`, `Measured` |
| `Hx.shellJCorrectionFactor` | `p` no unit; `r` no unit | F, no unit, in (0, 1]. | `Double`, `Float`, `Measured` |
| `Hx.shellJNtu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellJP` | `ntu1` no unit; `r` no unit | P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. | `Double`, `Float`, `Measured` |
| `Hx.shellTubeCorrectionFactor` | `p` no unit; `r` no unit; `shellPasses` count, no unit | Correction factor F, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellTubeEffectiveness` | `ntu` no unit; `cr` no unit; `shellPasses` count, no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellTubeMaxP` | `r` no unit; `shellPasses` count, no unit | The limiting P, with no unit | `Double`, `Float`, `Measured` |
| `Hx.shellTubeNtu` | `effectiveness` no unit; `cr` no unit; `shellPasses` count, no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.shellXCorrectionFactor` | `p` no unit; `r` no unit | F, no unit, in (0, 1]. | `Double`, `Float`, `Measured` |
| `Hx.shellXNtu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellXP` | `ntu1` no unit; `r` no unit | P, no unit. | `Double`, `Float`, `Measured` |
| `Hx.sizeUa` | `arrangement` no unit; `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `duty` W | Conductance in W/K. | `Double`, `Float`, `Measured` |
| `Hx.uaFromTemperatures` | `a` no unit; `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit; `duty` W | Conductance in W/K. | `Double`, `Float`, `Measured` |
| `Hx.version` | none | see the section | `Double` |

A Rust function that ends in `_u` or `_propagate` is the `Measured` form of the function with the same name in Kotlin.

Not in this language: abs, correction_factor_propagate, correction_factor_u, crossflow_both_mixed_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_peak_propagate, crossflow_both_mixed_peak_u, effectiveness_propagate, effectiveness_u, exp, exp_m1, from_f64, is_finite, is_nan, ln, ln_1p, log_mean_temperature_difference_propagate, log_mean_temperature_difference_u, max, mean_temperature_difference_propagate, mean_temperature_difference_u, min, ntu_propagate, ntu_u, p_and_r_batch, p_and_r_propagate, p_and_r_u, phase_change_effectiveness_propagate, phase_change_effectiveness_u, phase_change_ntu_propagate, phase_change_ntu_u, rate_propagate, rate_u, shell_tube_correction_factor_propagate, shell_tube_correction_factor_u, shell_tube_max_p_propagate, shell_tube_max_p_u, size_ua_propagate, size_ua_u, sqrt, to_f64, ua_from_temperatures_propagate, ua_from_temperatures_u

### correctionFactor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

### counterflowEffectiveness

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

### counterflowLmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

### counterflowNtu

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

### counterflowTemperaturesAt

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

### crossflowBothMixedCorrectionFactor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

### crossflowBothMixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

### crossflowBothMixedNtu

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

### crossflowBothMixedPeak

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

### crossflowCmaxMixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

### crossflowCmaxMixedNtu

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

### crossflowCminMixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

### crossflowCminMixedNtu

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

### crossflowUnmixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

### crossflowUnmixedEffectivenessApprox

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

### crossflowUnmixedNtu

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

### effectiveness

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

### logMeanTemperatureDifference

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

### meanTemperatureDifference

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

### ntu

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

### pAndR

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

### parallelFlowEffectiveness

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

### parallelFlowLmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

### parallelFlowNtu

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

### parallelFlowTemperaturesAt

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

### phaseChangeEffectiveness

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

### phaseChangeNtu

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

### rate

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

### seriesCounterflowEffectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

### seriesCounterflowUnitEffectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

### seriesParallelEffectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

### seriesParallelUnitEffectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

### shellFCorrectionFactor

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

### shellFNtu1

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

### shellFP

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

### shellJ2CorrectionFactor

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

### shellJ2Ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

### shellJ2P

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

### shellJCorrectionFactor

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

### shellJNtu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

### shellJP

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

### shellTubeCorrectionFactor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

### shellTubeEffectiveness

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

### shellTubeMaxP

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

### shellTubeNtu

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

### shellXCorrectionFactor

**In plain words:** Gives the correction factor of a TEMA X shell.

### shellXNtu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

### shellXP

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

### sizeUa

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

### uaFromTemperatures

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

C functions with no Kotlin call (the file `kotlin/not-in-this-package.tsv` gives the reason for each): `rm_hx_error_kind`, `rm_hx_error_kind_name`, `rm_hx_counterflow_effectiveness_ratio`, `rm_hx_counterflow_effectiveness_i64`, `rm_hx_parallel_flow_effectiveness_ratio`, `rm_hx_parallel_flow_effectiveness_i64`, `rm_hx_phase_change_effectiveness_ratio`, `rm_hx_phase_change_effectiveness_i64`, `rm_hx_counterflow_ntu_ratio`, `rm_hx_counterflow_ntu_i64`, `rm_hx_parallel_flow_ntu_ratio`, `rm_hx_parallel_flow_ntu_i64`, `rm_hx_phase_change_ntu_ratio`, `rm_hx_phase_change_ntu_i64`, `rm_hx_log_mean_temperature_difference_ratio`, `rm_hx_log_mean_temperature_difference_i64`, `rm_hx_counterflow_lmtd_ratio`, `rm_hx_counterflow_lmtd_i64`, `rm_hx_parallel_flow_lmtd_ratio`, `rm_hx_parallel_flow_lmtd_i64`, `rm_hx_crossflow_unmixed_effectiveness_ratio`, `rm_hx_crossflow_unmixed_effectiveness_i64`, `rm_hx_crossflow_cmax_mixed_effectiveness_ratio`, `rm_hx_crossflow_cmax_mixed_effectiveness_i64`, `rm_hx_crossflow_cmin_mixed_effectiveness_ratio`, `rm_hx_crossflow_cmin_mixed_effectiveness_i64`, `rm_hx_crossflow_both_mixed_effectiveness_ratio`, `rm_hx_crossflow_both_mixed_effectiveness_i64`, `rm_hx_crossflow_cmax_mixed_ntu_ratio`, `rm_hx_crossflow_cmax_mixed_ntu_i64`, `rm_hx_crossflow_cmin_mixed_ntu_ratio`, `rm_hx_crossflow_cmin_mixed_ntu_i64`, `rm_hx_crossflow_unmixed_ntu_ratio`, `rm_hx_crossflow_unmixed_ntu_i64`, `rm_hx_shell_tube_effectiveness_ratio`, `rm_hx_shell_tube_effectiveness_i64`, `rm_hx_shell_tube_ntu_ratio`, `rm_hx_shell_tube_ntu_i64`, `rm_hx_shell_tube_correction_factor_ratio`, `rm_hx_shell_tube_correction_factor_i64`, `rm_hx_shell_tube_max_p_ratio`, `rm_hx_shell_tube_max_p_i64`, `rm_hx_effectiveness_ratio`, `rm_hx_effectiveness_i64`, `rm_hx_rate_ratio`, `rm_hx_rate_i64`, `rm_hx_crossflow_both_mixed_correction_factor_ratio`, `rm_hx_crossflow_both_mixed_correction_factor_i64`, `rm_hx_shell_f_p_ratio`, `rm_hx_shell_f_p_i64`, `rm_hx_shell_f_ntu1_ratio`, `rm_hx_shell_f_ntu1_i64`, `rm_hx_shell_f_correction_factor_ratio`, `rm_hx_shell_f_correction_factor_i64`, `rm_hx_shell_j_p_ratio`, `rm_hx_shell_j_p_i64`, `rm_hx_shell_j_ntu1_ratio`, `rm_hx_shell_j_ntu1_i64`, `rm_hx_shell_j_correction_factor_ratio`, `rm_hx_shell_j_correction_factor_i64`, `rm_hx_shell_x_p_ratio`, `rm_hx_shell_x_p_i64`, `rm_hx_shell_x_ntu1_ratio`, `rm_hx_shell_x_ntu1_i64`, `rm_hx_shell_x_correction_factor_ratio`, `rm_hx_shell_x_correction_factor_i64`, `rm_hx_shell_j2_p_ratio`, `rm_hx_shell_j2_p_i64`, `rm_hx_shell_j2_ntu1_ratio`, `rm_hx_shell_j2_ntu1_i64`, `rm_hx_shell_j2_correction_factor_ratio`, `rm_hx_shell_j2_correction_factor_i64`, `rm_hx_p_and_r_ratio`, `rm_hx_p_and_r_i64`, `rm_hx_series_counterflow_effectiveness_ratio`, `rm_hx_series_counterflow_effectiveness_i64`, `rm_hx_series_counterflow_unit_effectiveness_ratio`, `rm_hx_series_counterflow_unit_effectiveness_i64`, `rm_hx_series_parallel_effectiveness_ratio`, `rm_hx_series_parallel_effectiveness_i64`, `rm_hx_series_parallel_unit_effectiveness_ratio`, `rm_hx_series_parallel_unit_effectiveness_i64`, `rm_hx_counterflow_temperatures_at_ratio`, `rm_hx_counterflow_temperatures_at_i64`, `rm_hx_parallel_flow_temperatures_at_ratio`, `rm_hx_parallel_flow_temperatures_at_i64`, `rm_hx_ntu_ratio`, `rm_hx_ntu_i64`, `rm_hx_size_ua_ratio`, `rm_hx_size_ua_i64`, `rm_hx_crossflow_both_mixed_peak_ratio`, `rm_hx_crossflow_both_mixed_peak_i64`, `rm_hx_crossflow_both_mixed_ntu_ratio`, `rm_hx_crossflow_both_mixed_ntu_i64`, `rm_hx_crossflow_unmixed_effectiveness_approx_ratio`, `rm_hx_crossflow_unmixed_effectiveness_approx_i64`, `rm_hx_correction_factor_ratio`, `rm_hx_correction_factor_i64`, `rm_ht_hx_note_text`, `rm_hx_correction_factor_propagate_f32`, `rm_hx_counterflow_effectiveness_propagate_f32`, `rm_hx_counterflow_lmtd_propagate_f32`, `rm_hx_counterflow_ntu_propagate_f32`, `rm_hx_counterflow_temperatures_at_propagate_f32`, `rm_hx_crossflow_both_mixed_correction_factor_propagate_f32`, `rm_hx_crossflow_both_mixed_effectiveness_propagate_f32`, `rm_hx_crossflow_both_mixed_ntu_propagate_f32`, `rm_hx_crossflow_both_mixed_peak_propagate_f32`, `rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32`, `rm_hx_crossflow_cmax_mixed_ntu_propagate_f32`, `rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32`, `rm_hx_crossflow_cmin_mixed_ntu_propagate_f32`, `rm_hx_crossflow_unmixed_effectiveness_propagate_f32`, `rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32`, `rm_hx_crossflow_unmixed_ntu_propagate_f32`, `rm_hx_effectiveness_propagate_f32`, `rm_hx_log_mean_temperature_difference_propagate_f32`, `rm_hx_mean_temperature_difference_propagate_f32`, `rm_hx_ntu_propagate_f32`, `rm_hx_p_and_r_propagate_f32`, `rm_hx_parallel_flow_effectiveness_propagate_f32`, `rm_hx_parallel_flow_lmtd_propagate_f32`, `rm_hx_parallel_flow_ntu_propagate_f32`, `rm_hx_parallel_flow_temperatures_at_propagate_f32`, `rm_hx_phase_change_effectiveness_propagate_f32`, `rm_hx_phase_change_ntu_propagate_f32`, `rm_hx_rate_propagate_f32`, `rm_hx_series_counterflow_effectiveness_propagate_f32`, `rm_hx_series_counterflow_unit_effectiveness_propagate_f32`, `rm_hx_series_parallel_effectiveness_propagate_f32`, `rm_hx_series_parallel_unit_effectiveness_propagate_f32`, `rm_hx_shell_f_correction_factor_propagate_f32`, `rm_hx_shell_f_ntu1_propagate_f32`, `rm_hx_shell_f_p_propagate_f32`, `rm_hx_shell_j2_correction_factor_propagate_f32`, `rm_hx_shell_j2_ntu1_propagate_f32`, `rm_hx_shell_j2_p_propagate_f32`, `rm_hx_shell_j_correction_factor_propagate_f32`, `rm_hx_shell_j_ntu1_propagate_f32`, `rm_hx_shell_j_p_propagate_f32`, `rm_hx_shell_tube_correction_factor_propagate_f32`, `rm_hx_shell_tube_effectiveness_propagate_f32`, `rm_hx_shell_tube_max_p_propagate_f32`, `rm_hx_shell_tube_ntu_propagate_f32`, `rm_hx_shell_x_correction_factor_propagate_f32`, `rm_hx_shell_x_ntu1_propagate_f32`, `rm_hx_shell_x_p_propagate_f32`, `rm_hx_size_ua_propagate_f32`, `rm_hx_ua_from_temperatures_propagate_f32`, `rm_ht_hx_correction_factor_u`, `rm_ht_hx_correction_factor_f32_u`, `rm_ht_hx_counterflow_effectiveness_u`, `rm_ht_hx_counterflow_effectiveness_f32_u`, `rm_ht_hx_counterflow_lmtd_u`, `rm_ht_hx_counterflow_lmtd_f32_u`, `rm_ht_hx_counterflow_ntu_u`, `rm_ht_hx_counterflow_ntu_f32_u`, `rm_ht_hx_counterflow_temperatures_at_u`, `rm_ht_hx_counterflow_temperatures_at_f32_u`, `rm_ht_hx_crossflow_both_mixed_correction_factor_u`, `rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u`, `rm_ht_hx_crossflow_both_mixed_effectiveness_u`, `rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_both_mixed_ntu_u`, `rm_ht_hx_crossflow_both_mixed_ntu_f32_u`, `rm_ht_hx_crossflow_both_mixed_peak_u`, `rm_ht_hx_crossflow_both_mixed_peak_f32_u`, `rm_ht_hx_crossflow_cmax_mixed_effectiveness_u`, `rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_cmax_mixed_ntu_u`, `rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u`, `rm_ht_hx_crossflow_cmin_mixed_effectiveness_u`, `rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_cmin_mixed_ntu_u`, `rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_approx_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u`, `rm_ht_hx_crossflow_unmixed_ntu_u`, `rm_ht_hx_crossflow_unmixed_ntu_f32_u`, `rm_ht_hx_effectiveness_u`, `rm_ht_hx_effectiveness_f32_u`, `rm_ht_hx_log_mean_temperature_difference_u`, `rm_ht_hx_log_mean_temperature_difference_f32_u`, `rm_ht_hx_mean_temperature_difference_u`, `rm_ht_hx_mean_temperature_difference_f32_u`, `rm_ht_hx_ntu_u`, `rm_ht_hx_ntu_f32_u`, `rm_ht_hx_p_and_r_u`, `rm_ht_hx_p_and_r_f32_u`, `rm_ht_hx_parallel_flow_effectiveness_u`, `rm_ht_hx_parallel_flow_effectiveness_f32_u`, `rm_ht_hx_parallel_flow_lmtd_u`, `rm_ht_hx_parallel_flow_lmtd_f32_u`, `rm_ht_hx_parallel_flow_ntu_u`, `rm_ht_hx_parallel_flow_ntu_f32_u`, `rm_ht_hx_parallel_flow_temperatures_at_u`, `rm_ht_hx_parallel_flow_temperatures_at_f32_u`, `rm_ht_hx_phase_change_effectiveness_u`, `rm_ht_hx_phase_change_effectiveness_f32_u`, `rm_ht_hx_phase_change_ntu_u`, `rm_ht_hx_phase_change_ntu_f32_u`, `rm_ht_hx_rate_u`, `rm_ht_hx_rate_f32_u`, `rm_ht_hx_series_counterflow_effectiveness_u`, `rm_ht_hx_series_counterflow_effectiveness_f32_u`, `rm_ht_hx_series_counterflow_unit_effectiveness_u`, `rm_ht_hx_series_counterflow_unit_effectiveness_f32_u`, `rm_ht_hx_series_parallel_effectiveness_u`, `rm_ht_hx_series_parallel_effectiveness_f32_u`, `rm_ht_hx_series_parallel_unit_effectiveness_u`, `rm_ht_hx_series_parallel_unit_effectiveness_f32_u`, `rm_ht_hx_shell_f_correction_factor_u`, `rm_ht_hx_shell_f_correction_factor_f32_u`, `rm_ht_hx_shell_f_ntu1_u`, `rm_ht_hx_shell_f_ntu1_f32_u`, `rm_ht_hx_shell_f_p_u`, `rm_ht_hx_shell_f_p_f32_u`, `rm_ht_hx_shell_j2_correction_factor_u`, `rm_ht_hx_shell_j2_correction_factor_f32_u`, `rm_ht_hx_shell_j2_ntu1_u`, `rm_ht_hx_shell_j2_ntu1_f32_u`, `rm_ht_hx_shell_j2_p_u`, `rm_ht_hx_shell_j2_p_f32_u`, `rm_ht_hx_shell_j_correction_factor_u`, `rm_ht_hx_shell_j_correction_factor_f32_u`, `rm_ht_hx_shell_j_ntu1_u`, `rm_ht_hx_shell_j_ntu1_f32_u`, `rm_ht_hx_shell_j_p_u`, `rm_ht_hx_shell_j_p_f32_u`, `rm_ht_hx_shell_tube_correction_factor_u`, `rm_ht_hx_shell_tube_correction_factor_f32_u`, `rm_ht_hx_shell_tube_effectiveness_u`, `rm_ht_hx_shell_tube_effectiveness_f32_u`, `rm_ht_hx_shell_tube_max_p_u`, `rm_ht_hx_shell_tube_max_p_f32_u`, `rm_ht_hx_shell_tube_ntu_u`, `rm_ht_hx_shell_tube_ntu_f32_u`, `rm_ht_hx_shell_x_correction_factor_u`, `rm_ht_hx_shell_x_correction_factor_f32_u`, `rm_ht_hx_shell_x_ntu1_u`, `rm_ht_hx_shell_x_ntu1_f32_u`, `rm_ht_hx_shell_x_p_u`, `rm_ht_hx_shell_x_p_f32_u`, `rm_ht_hx_size_ua_u`, `rm_ht_hx_size_ua_f32_u`, `rm_ht_hx_ua_from_temperatures_u`, `rm_ht_hx_ua_from_temperatures_f32_u`.

<!-- functions:end -->

## Release notes

Install the Kotlin package with the Gradle command shown in Install.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
