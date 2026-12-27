# ricemath-ht-hx for Java

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
The Java package is `com.ricemath.hthx`. It calls the RiceMath C library.
It needs Java 22 or later and no other package.

## Install

The package is not on Maven Central yet. Build it from the source in this repository. Java 22 or later is required.

1. Build the C library:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

2. Compile the Java source and make a jar:

```sh
mkdir -p build/classes
javac --release 22 -d build/classes $(find java/src/main/java -name '*.java')
jar --create --file build/ricemath-ht-hx.jar -C build/classes .
```

3. Put `build/ricemath-ht-hx.jar` on the class path of your program.

4. Set the system property `ricemath.ht-hx.lib` to the full path of the C library from step 1 (it is in `target/release/`). For example, start Java with `-Dricemath.ht-hx.lib=<path>`.

When the package is on Maven Central, this command installs it. The jar then includes the native C library, so there is no separate native installation.

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-ht-hx</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation("com.ricemath:ricemath-ht-hx:0.1.2")
```

The jar supports Linux (glibc) and macOS on x86_64 and aarch64, and Windows on x86_64.
Windows aarch64 is not bundled.
It reads `native/<os>-<arch>/<file>` from the jar, extracts the library to a private temporary
directory for this process, and unloads and removes it at normal process exit.
An abrupt process termination can leave the temporary directory behind.

For a custom build, the loader looks in this order:

1. The system property `ricemath.ht-hx.lib`, a full file path.
2. The environment variable `RICEMATH_HT_HX_LIB`, a full file path.
3. The library packed in the jar for this platform.
4. The system library path.

If none works, the error names the platform, property and expected library file.
Start Java with `--enable-native-access=ALL-UNNAMED` to allow native access.

The Maven workflow builds and replays all five platforms on their native runners.
A manual run builds and tests only. A `v*` tag can publish from the `maven-central`
environment, after the tag matches the package version and all jar replays pass.
An existing version on Maven Central is skipped. Publishing requires environment secrets
`MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD`, `MAVEN_GPG_PRIVATE_KEY` and
`MAVEN_GPG_PASSPHRASE`. No credentials are needed for a manual build.

## Example

```java
import com.ricemath.hthx.Arrangement;
import com.ricemath.hthx.HtHxException;
import com.ricemath.hthx.Hthx;
import com.ricemath.hthx.Rating;

public final class Example {
    public static void main(String[] arguments) {
        double effectiveness = Hthx.counterflowEffectiveness(1.0, 1.0);
        System.out.printf("Effectiveness: %.6f%n", effectiveness);
        Rating rating = Hthx.rate(Arrangement.COUNTERFLOW, 1, 400.0, 300.0, 10.0, 20.0, 15.0);
        System.out.printf("Duty: %.3f%n", rating.duty());
        System.out.printf("Hot outlet: %.3f%n", rating.tHotOut());
        try {
            Hthx.counterflowEffectiveness(-1.0, 1.0);
        } catch (HtHxException error) {
            System.out.println(error.getMessage());
        }
    }
}
```

The program prints:

```text
Effectiveness: 0.500000
Duty: 690.785
Hot outlet: 330.921
INVALID_INPUT in input ntu (position 0): must be finite and at least 0
```

Write `400.0` and not `400` for a value with a fraction. A call with only whole numbers picks the `float` form of a method.

## How to read an error

A call that the library rejects throws `HtHxException`. It is an unchecked exception.
`kind()` gives an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` or `LIBRARY_NOT_FOUND`.
`field()` is the name of the input at fault and `inputPosition()` is its place, counted from 0, or -1 when no input is named.
`reason()` is a short text. `expected()`, `found()`, `index()`, `expectedValue()` and `foundValue()` give more detail when the library has it.
The program goes on after an error. The error text is in the last line of the example above.

## Functions

Each function is a static method of `Hthx`. Method names are the function names in lowerCamelCase.
A method with `double` arguments uses the 64-bit form. A method with `float` arguments uses the 32-bit form.
Arguments are in the order of the Inputs list. Where a function has an arrangement, give the `Arrangement` and then the number of shell passes.
A result with several values is a `double[]` or `float[]` (`pAndR`, `counterflowTemperaturesAt`, `parallelFlowTemperaturesAt`) or a record (`Rating`, `Peak`, and `RatingF32` and `PeakF32` for the 32-bit form).
Use one temperature unit for all temperatures.
`Hthx.version()` gives the version of the native library.
Methods keep no memory after they return and can run from more than one thread.

Every function of the C library can be called from Java.
Two helpers of the C library are not methods: `rm_hx_error_kind` and `rm_hx_error_kind_name`, because the package turns the status of a call into an `ErrorKind` for you.
The C library has no function with a callback.

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, correction_factor_u, correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.
The Rust functions that work on number types are not in Java, because Java already has them.

- [`counterflowEffectiveness`](#counterfloweffectiveness)
- [`parallelFlowEffectiveness`](#parallelfloweffectiveness)
- [`phaseChangeEffectiveness`](#phasechangeeffectiveness)
- [`shellTubeEffectiveness`](#shelltubeeffectiveness)
- [`crossflowUnmixedEffectiveness`](#crossflowunmixedeffectiveness)
- [`crossflowUnmixedEffectivenessApprox`](#crossflowunmixedeffectivenessapprox)
- [`crossflowCmaxMixedEffectiveness`](#crossflowcmaxmixedeffectiveness)
- [`crossflowCminMixedEffectiveness`](#crossflowcminmixedeffectiveness)
- [`crossflowBothMixedEffectiveness`](#crossflowbothmixedeffectiveness)
- [`counterflowNtu`](#counterflowntu)
- [`parallelFlowNtu`](#parallelflowntu)
- [`phaseChangeNtu`](#phasechangentu)
- [`shellTubeNtu`](#shelltubentu)
- [`crossflowUnmixedNtu`](#crossflowunmixedntu)
- [`crossflowCmaxMixedNtu`](#crossflowcmaxmixedntu)
- [`crossflowCminMixedNtu`](#crossflowcminmixedntu)
- [`crossflowBothMixedNtu`](#crossflowbothmixedntu)
- [`crossflowBothMixedCorrectionFactor`](#crossflowbothmixedcorrectionfactor)
- [`shellFP`](#shellfp)
- [`shellFNtu1`](#shellfntu1)
- [`shellFCorrectionFactor`](#shellfcorrectionfactor)
- [`shellJP`](#shelljp)
- [`shellJNtu1`](#shelljntu1)
- [`shellJCorrectionFactor`](#shelljcorrectionfactor)
- [`shellXP`](#shellxp)
- [`shellXNtu1`](#shellxntu1)
- [`shellXCorrectionFactor`](#shellxcorrectionfactor)
- [`shellJ2P`](#shellj2p)
- [`shellJ2Ntu1`](#shellj2ntu1)
- [`shellJ2CorrectionFactor`](#shellj2correctionfactor)
- [`crossflowBothMixedPeak`](#crossflowbothmixedpeak)
- [`seriesCounterflowEffectiveness`](#seriescounterfloweffectiveness)
- [`seriesCounterflowUnitEffectiveness`](#seriescounterflowuniteffectiveness)
- [`seriesParallelEffectiveness`](#seriesparalleleffectiveness)
- [`seriesParallelUnitEffectiveness`](#seriesparalleluniteffectiveness)
- [`counterflowTemperaturesAt`](#counterflowtemperaturesat)
- [`parallelFlowTemperaturesAt`](#parallelflowtemperaturesat)
- [`logMeanTemperatureDifference`](#logmeantemperaturedifference)
- [`counterflowLmtd`](#counterflowlmtd)
- [`parallelFlowLmtd`](#parallelflowlmtd)
- [`pAndR`](#pandr)
- [`pAndRBatch`](#pandrbatch)
- [`meanTemperatureDifference`](#meantemperaturedifference)
- [`uaFromTemperatures`](#uafromtemperatures)
- [`shellTubeCorrectionFactor`](#shelltubecorrectionfactor)
- [`shellTubeMaxP`](#shelltubemaxp)
- [`correctionFactor`](#correctionfactor)
- [`effectiveness`](#effectiveness)
- [`rate`](#rate)
- [`ntu`](#ntu)
- [`sizeUa`](#sizeua)
- [`fromF64`](#fromf64)
- [`toF64`](#tof64)
- [`abs`](#abs)
- [`min`](#min)
- [`max`](#max)
- [`sqrt`](#sqrt)
- [`exp`](#exp)
- [`expM1`](#expm1)
- [`ln`](#ln)
- [`ln1p`](#ln1p)
- [`isNan`](#isnan)
- [`isFinite`](#isfinite)

### `counterflowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `parallelFlowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `phaseChangeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `shellTubeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `crossflowUnmixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `crossflowUnmixedEffectivenessApprox`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `crossflowCmaxMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `crossflowCminMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `crossflowBothMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `counterflowNtu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. Java throws `HtHxException`.

### `parallelFlowNtu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. Java throws `HtHxException`.

### `phaseChangeNtu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. Java throws `HtHxException`.

### `shellTubeNtu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. Java throws `HtHxException`.

### `crossflowUnmixedNtu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. Java throws `HtHxException`.

### `crossflowCmaxMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. Java throws `HtHxException`.

### `crossflowCminMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. Java throws `HtHxException`.

### `crossflowBothMixedNtu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. Java throws `HtHxException`.

### `crossflowBothMixedCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.crossflowBothMixedCorrectionFactor(0.5, 0.5)`.

### `shellFP`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Inputs:**

- `ntu1`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellFP(1.0, 0.5)`.

### `shellFNtu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellFNtu1(0.5, 0.5)`.

### `shellFCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellFCorrectionFactor(0.5, 0.5)`.

### `shellJP`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellJP(1.0, 0.5)`.

### `shellJNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellJNtu1(0.5, 0.5)`.

### `shellJCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellJCorrectionFactor(0.5, 0.5)`.

### `shellXP`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Inputs:**

- `ntu1`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellXP(1.0, 0.5)`.

### `shellXNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellXNtu1(0.5, 0.5)`.

### `shellXCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA X shell.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellXCorrectionFactor(0.5, 0.5)`.

### `shellJ2P`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellJ2P(1.0, 0.5)`.

### `shellJ2Ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellJ2Ntu1(0.5, 0.5)`.

### `shellJ2CorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Inputs:**

- `p`: no unit; finite, see the Rust function of the same name for the range.
- `r`: no unit; ratio of heat capacity rates; finite and positive.

**Result:** a dimensionless number.

**It fails when:** An input is outside its allowed range, or the result is not finite, or the value lies at or above the largest reachable P. Java throws `HtHxException`.

**Example:** `Hthx.shellJ2CorrectionFactor(0.5, 0.5)`.

### `crossflowBothMixedPeak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. Java throws `HtHxException`.

### `seriesCounterflowEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `unitEffectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. Java throws `HtHxException`.

### `seriesCounterflowUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. Java throws `HtHxException`.

### `seriesParallelEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `unitEffectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. Java throws `HtHxException`.

### `seriesParallelUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. Java throws `HtHxException`.

### `counterflowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; finite and at most `tHotIn`.
- `cHot`: W/K; hot heat capacity rate; finite and greater than 0.
- `cCold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. Java throws `HtHxException`.

### `parallelFlowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; finite and at most `tHotIn`.
- `cHot`: W/K; hot heat capacity rate; finite and greater than 0.
- `cCold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. Java throws `HtHxException`.

### `logMeanTemperatureDifference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Inputs:**

- `dtA`: K or °C difference; first end difference; finite and greater than 0.
- `dtB`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `counterflowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. Java throws `HtHxException`.

### `parallelFlowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Inputs:**

- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. Java throws `HtHxException`.

### `pAndR`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Inputs:**

- `tIn`: °C or K; chosen stream inlet; any finite value.
- `tOut`: same temperature unit; chosen stream outlet; any finite value.
- `tOtherIn`: same temperature unit; other stream inlet; any finite value.
- `tOtherOut`: same temperature unit; other stream outlet; any finite value.

**Result:** A pair `[p, r]`, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. Java throws `HtHxException`.

### `pAndRBatch`

**In plain words:** Runs `p_and_r` for many sets of four temperatures in one call. Each result has the same bits as the single call. A bad set gives its own error and does not stop the others.

**Inputs:**

- `tIn`, `tOut`, `tOtherIn`, `tOtherOut`: slices of temperatures, as for `pAndR`; all must have the same length.
- `out`: a slice of results with that same length.

**Result:** Fills `out` with one `[p, r]` pair or one error for each set. A wrong slice length gives a length error and writes nothing.

**It fails when:** A slice length differs from the others. A bad set of values gives the error of `p_and_r` in its own place. Java throws `HtHxException`.

### `meanTemperatureDifference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. Java throws `HtHxException`.

### `uaFromTemperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `tHotIn`: °C or K; hot inlet temperature; any finite value.
- `tHotOut`: same temperature unit; hot outlet temperature; any finite value.
- `tColdIn`: same temperature unit; cold inlet temperature; any finite value.
- `tColdOut`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. Java throws `HtHxException`.

### `shellTubeCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. Java throws `HtHxException`.

### `shellTubeMaxP`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shellPasses`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive.

**It fails when:** An input is outside its allowed range, or the result is not finite. Java throws `HtHxException`.

### `correctionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. Java throws `HtHxException`.

### `effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. Java throws `HtHxException`.

### `rate`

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

**It fails when:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. Java throws `HtHxException`.

### `ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Inputs:**

- `arrangement`: no unit; an `Arrangement` constant, for example `Arrangement.COUNTERFLOW`.
- `shellPasses`: count, no unit; the number of shell passes for `Arrangement.SHELL_TUBE` (give 1 for the other arrangements); integer from 1.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. Java throws `HtHxException`.

### `sizeUa`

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

**It fails when:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. Java throws `HtHxException`.

### `fromF64`

**In plain words:** Converts a number to the number type used by your calculation. Use it to supply a constant to code that accepts either float type.

**Inputs:**

- `v`: any f64 value; units follow the quantity.

**Result:** The nearest value in the target type; a value too large for f32 becomes infinity.

**It fails when:** It returns no Error; NaN stays NaN. Java throws `HtHxException`.

### `toF64`

**In plain words:** Converts your number to the wider number format. Use it when you need an f64 value.

**Inputs:**

- `self`: any Float value; units follow the quantity.

**Result:** The value as f64, with no rounding loss.

**It fails when:** It returns no Error. Java throws `HtHxException`.

### `abs`

**In plain words:** Removes the minus sign from a number. Use it to compare the size of a temperature difference or an error.

**Inputs:**

- `self`: any Float value; units follow the quantity.

**Result:** The magnitude in the same unit.

**It fails when:** It returns no Error; NaN remains NaN. Java throws `HtHxException`.

### `min`

**In plain words:** Selects the smaller of two numbers. Use it to choose the smaller heat capacity rate.

**Inputs:**

- `self`: any Float value.
- `other`: any Float value in the same unit.

**Result:** The smaller value, or `other` when the comparison is false, including a NaN input.

**It fails when:** It returns no Error. Java throws `HtHxException`.

### `max`

**In plain words:** Selects the larger of two numbers. Use it to choose the larger heat capacity rate.

**Inputs:**

- `self`: any Float value.
- `other`: any Float value in the same unit.

**Result:** The larger value, or `other` when the comparison is false, including a NaN input.

**It fails when:** It returns no Error. Java throws `HtHxException`.

### `sqrt`

**In plain words:** Finds the number whose square gives your input. Use it when a relation needs a square root.

**Inputs:**

- `self`: any Float value; a real square root needs a nonnegative value.

**Result:** The square root; its unit is the square root of the input unit.

**It fails when:** It returns no Error; a negative input gives NaN. Java throws `HtHxException`.

### `exp`

**In plain words:** Finds the natural exponential of your number. Use it for changes that depend on the current temperature difference.

**Inputs:**

- `self`: any Float value, with no unit.

**Result:** The exponential, with no unit.

**It fails when:** It returns no Error; overflow gives infinity and NaN gives NaN. Java throws `HtHxException`.

### `expM1`

**In plain words:** Finds the natural exponential less one. Use it when the input is small and subtracting one would lose accuracy.

**Inputs:**

- `self`: any Float value, with no unit.

**Result:** The exponential less one, with no unit.

**It fails when:** It returns no Error; overflow gives infinity and NaN gives NaN. Java throws `HtHxException`.

### `ln`

**In plain words:** Finds the natural logarithm of a number. Use it to undo a natural exponential.

**Inputs:**

- `self`: any Float value, with no unit; a finite real result needs a value greater than 0.

**Result:** The natural logarithm, with no unit.

**It fails when:** It returns no Error; zero gives negative infinity and a negative input gives NaN. Java throws `HtHxException`.

### `ln1p`

**In plain words:** Finds the natural logarithm after adding one to your number. Use it for small changes where adding one first would lose accuracy.

**Inputs:**

- `self`: any Float value, with no unit; a finite real result needs a value greater than -1.

**Result:** The natural logarithm of one plus the input, with no unit.

**It fails when:** It returns no Error; -1 gives negative infinity and an input below -1 gives NaN. Java throws `HtHxException`.

### `isNan`

**In plain words:** Checks whether a number marks an undefined result. Use it before using a result from a direct number operation.

**Inputs:**

- `self`: any Float value; any unit.

**Result:** True for NaN and false otherwise, with no unit.

**It fails when:** It returns no Error. Java throws `HtHxException`.

### `isFinite`

**In plain words:** Checks whether a number can be used as a finite input. Use it to reject infinity and undefined results.

**Inputs:**

- `self`: any Float value; any unit.

**Result:** True when the number is neither infinity nor NaN, with no unit.

**It fails when:** It returns no Error. Java throws `HtHxException`.

## Release notes

- Rust 0.1.0 and 0.1.1 (2026-12-08) set the calculations that this library holds. They are all in this page.
- This language has no release of its own today.
- The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).
The code for Java is in [the java folder](https://github.com/ricemath/ricemath-ht-hx/tree/main/java).

## Uncertain overloads

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

Every method that `docs/uncertainty-scope.md` marks as in scope has an overload with the same name whose real inputs are all `Measured` (a value and a standard deviation), in the plain order. Inputs that are exact (the arrangement, the passes, the number of units) keep their plain types. A method with one output returns an `UncertainResult`; a method with several outputs returns a `List<UncertainResult>` in the order of the plain result. The value has the bits of the plain result. A plain call with `double` or `float` arguments needs no cast.

Plain calls do not change. A call with `double` or `float` arguments returns the same bits as before.

The plain call and the uncertain call, side by side:

```java
// Plain call: a number.
double effectiveness = Hthx.counterflowEffectiveness(1.0, 1.0);

// Uncertain call: same name, with a value and a standard deviation for each real input.
UncertainResult result = Hthx.counterflowEffectiveness(new Measured(1.0, 0.01), new Measured(1.0, 0.0));
double value = result.value();       // the same number as the plain call
double stdDev = result.stdDev();     // standard deviation of the result
double[] gradient = result.gradient();
java.util.List<String> warnings = result.warnings();
```

The uncertain call throws `HtHxException` for an input that the plain call rejects. The exception names the reason and the input or output.
Near a corner or an input limit the call gives the result with a `near_limit` warning in `warnings()`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
