# ricemath-ht-hx for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
The PHP package is `ricemath/ht-hx`. Its namespace is `RiceMath\HtHx`. It calls the RiceMath C library with the FFI extension of PHP.
It needs PHP 8.2 or later with `ext-ffi` and no other package.

## Install

The package is not in a package index yet. Build it from the source in this repository.

1. Build the C library:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

2. Copy the `php/` folder to your project, for example to `vendor-local/ht-hx`.
3. Add a Composer path repository to the `composer.json` of your project:

```json
{
    "repositories": [{ "type": "path", "url": "vendor-local/ht-hx" }],
    "require": { "ricemath/ht-hx": "*" }
}
```

4. Run `composer update ricemath/ht-hx`.

The package looks for the C library in this order:

1. The file that the environment variable `RICEMATH_HT_HX_LIB` names.
2. The folder `lib/` of the package. Copy `libricemath_ht_hx_capi.so` there.
3. The system search of the operating system.

When no place has the library, `HtHxException` names each place that it tried.

### The FFI extension

The setting `ffi.enable` has three values. The default is `preload`. With `preload` the FFI works in the command line program (`php`) and in a preloaded file only. A web server (PHP-FPM or Apache) cannot call `FFI::cdef` in a request with `preload`.
For a web server, use one of these two ways:

- Set `ffi.enable=1` in `php.ini`. Then every script can use the FFI.
- Keep `ffi.enable=preload` and set `opcache.preload` to a PHP file that loads the package. The package then loads the library one time for all requests.

For one command line run, write `php -d ffi.enable=1 program.php`.

## Example

```php
<?php

declare(strict_types=1);

require __DIR__ . '/../src/autoload.php';

use RiceMath\HtHx\Arrangement;
use RiceMath\HtHx\HtHxException;
use RiceMath\HtHx\Hthx;

$effectiveness = Hthx::counterflowEffectiveness(1.0, 1.0);
printf("Effectiveness: %.6f\n", $effectiveness);
$rating = Hthx::rate(Arrangement::Counterflow, 1, 400.0, 300.0, 10.0, 20.0, 15.0);
printf("Duty: %.3f\n", $rating->duty);
printf("Hot outlet: %.3f\n", $rating->tHotOut);
try {
    Hthx::counterflowEffectiveness(-1.0, 1.0);
} catch (HtHxException $error) {
    echo $error->getMessage(), "\n";
}
```

The program prints:

```text
Effectiveness: 0.500000
Duty: 690.785
Hot outlet: 330.921
INVALID_INPUT in input ntu (position 0): must be finite and at least 0
```

Write `400.0` and not `400` for a value with a fraction. With `declare(strict_types=1)` PHP accepts a whole number for a `float` input.

## How to read an error

A call that the library rejects throws `HtHxException`.
`$error->kind` is an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` or `LIBRARY_NOT_FOUND`.
`$error->field` is the name of the input at fault and `$error->inputPosition` is its place, counted from 0, or -1 when no input is named.
`$error->reason` is a short text. `$error->expected`, `$error->found`, `$error->index`, `$error->expectedValue` and `$error->foundValue` give more detail when the library has it, and are null when it has not.
The program goes on after an error. The error text is in the last line of the example above.

## Functions

Each function is a static method of `Hthx`. Method names are the function names in lowerCamelCase.
The method with no suffix uses the 64-bit form. The suffix `F32` marks the 32-bit form.
The suffix `U` marks the uncertain form and `Propagate` marks the form for arrays and correlated inputs.
Arguments are in the order of the Inputs list. Where a function has an arrangement, give the `Arrangement` and then the number of shell passes.
A result with several values is an `array` (`pAndR`, `counterflowTemperaturesAt`, `parallelFlowTemperaturesAt`) or a readonly object (`Rating` and `Peak`).
Use one temperature unit for all temperatures.
`Hthx::version()` gives the version of the native library. `Hthx::noteText()` gives the text of a note number.
Methods keep no memory after they return.

Every function of the C library can be called from PHP, with two exceptions.
`rm_hx_error_kind` and `rm_hx_error_kind_name` are not methods, because the package turns the status of a call into an `ErrorKind` for you.
The file `not-in-this-package.tsv` lists them.
The C library has no function with a callback and no `bulk` or `batch` call. The batch functions are in the Rust library only.

<!-- function-table:begin -->

| Function and its forms | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `version` | none | a number |
| `counterflowEffectiveness`, `counterflowEffectivenessF32`, `counterflowEffectivenessPropagate`, `counterflowEffectivenessPropagateF32`, `counterflowEffectivenessU`, `counterflowEffectivenessF32U` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `parallelFlowEffectiveness`, `parallelFlowEffectivenessF32`, `parallelFlowEffectivenessPropagate`, `parallelFlowEffectivenessPropagateF32`, `parallelFlowEffectivenessU`, `parallelFlowEffectivenessF32U` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `phaseChangeEffectiveness`, `phaseChangeEffectivenessF32`, `phaseChangeEffectivenessPropagate`, `phaseChangeEffectivenessPropagateF32`, `phaseChangeEffectivenessU`, `phaseChangeEffectivenessF32U` | `ntu` (no unit) | Effectiveness, with no unit. |
| `counterflowNtu`, `counterflowNtuF32`, `counterflowNtuPropagate`, `counterflowNtuPropagateF32`, `counterflowNtuU`, `counterflowNtuF32U` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `parallelFlowNtu`, `parallelFlowNtuF32`, `parallelFlowNtuPropagate`, `parallelFlowNtuPropagateF32`, `parallelFlowNtuU`, `parallelFlowNtuF32U` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `phaseChangeNtu`, `phaseChangeNtuF32`, `phaseChangeNtuPropagate`, `phaseChangeNtuPropagateF32`, `phaseChangeNtuU`, `phaseChangeNtuF32U` | `effectiveness` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `logMeanTemperatureDifference`, `logMeanTemperatureDifferenceF32`, `logMeanTemperatureDifferencePropagate`, `logMeanTemperatureDifferencePropagateF32`, `logMeanTemperatureDifferenceU`, `logMeanTemperatureDifferenceF32U` | `dtA` (K or °C difference), `dtB` (same difference unit) | The log mean temperature difference, in the input difference unit. |
| `counterflowLmtd`, `counterflowLmtdF32`, `counterflowLmtdPropagate`, `counterflowLmtdPropagateF32`, `counterflowLmtdU`, `counterflowLmtdF32U` | `tHotIn` (°C or K), `tHotOut` (same temperature unit), `tColdIn` (same temperature unit), `tColdOut` (same temperature unit) | LMTD in K or °C difference. |
| `parallelFlowLmtd`, `parallelFlowLmtdF32`, `parallelFlowLmtdPropagate`, `parallelFlowLmtdPropagateF32`, `parallelFlowLmtdU`, `parallelFlowLmtdF32U` | `tHotIn` (°C or K), `tHotOut` (same temperature unit), `tColdIn` (same temperature unit), `tColdOut` (same temperature unit) | LMTD in K or °C difference. |
| `crossflowUnmixedEffectiveness`, `crossflowUnmixedEffectivenessF32`, `crossflowUnmixedEffectivenessPropagate`, `crossflowUnmixedEffectivenessPropagateF32`, `crossflowUnmixedEffectivenessU`, `crossflowUnmixedEffectivenessF32U` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowCmaxMixedEffectiveness`, `crossflowCmaxMixedEffectivenessF32`, `crossflowCmaxMixedEffectivenessPropagate`, `crossflowCmaxMixedEffectivenessPropagateF32`, `crossflowCmaxMixedEffectivenessU`, `crossflowCmaxMixedEffectivenessF32U` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowCminMixedEffectiveness`, `crossflowCminMixedEffectivenessF32`, `crossflowCminMixedEffectivenessPropagate`, `crossflowCminMixedEffectivenessPropagateF32`, `crossflowCminMixedEffectivenessU`, `crossflowCminMixedEffectivenessF32U` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowBothMixedEffectiveness`, `crossflowBothMixedEffectivenessF32`, `crossflowBothMixedEffectivenessPropagate`, `crossflowBothMixedEffectivenessPropagateF32`, `crossflowBothMixedEffectivenessU`, `crossflowBothMixedEffectivenessF32U` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `crossflowCmaxMixedNtu`, `crossflowCmaxMixedNtuF32`, `crossflowCmaxMixedNtuPropagate`, `crossflowCmaxMixedNtuPropagateF32`, `crossflowCmaxMixedNtuU`, `crossflowCmaxMixedNtuF32U` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `crossflowCminMixedNtu`, `crossflowCminMixedNtuF32`, `crossflowCminMixedNtuPropagate`, `crossflowCminMixedNtuPropagateF32`, `crossflowCminMixedNtuU`, `crossflowCminMixedNtuF32U` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `crossflowUnmixedNtu`, `crossflowUnmixedNtuF32`, `crossflowUnmixedNtuPropagate`, `crossflowUnmixedNtuPropagateF32`, `crossflowUnmixedNtuU`, `crossflowUnmixedNtuF32U` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `shellTubeEffectiveness`, `shellTubeEffectivenessF32`, `shellTubeEffectivenessPropagate`, `shellTubeEffectivenessPropagateF32`, `shellTubeEffectivenessU`, `shellTubeEffectivenessF32U` | `ntu` (no unit), `cr` (no unit), `shellPasses` (count, no unit) | Effectiveness, with no unit. |
| `shellTubeNtu`, `shellTubeNtuF32`, `shellTubeNtuPropagate`, `shellTubeNtuPropagateF32`, `shellTubeNtuU`, `shellTubeNtuF32U` | `effectiveness` (no unit), `cr` (no unit), `shellPasses` (count, no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `shellTubeCorrectionFactor`, `shellTubeCorrectionFactorF32`, `shellTubeCorrectionFactorPropagate`, `shellTubeCorrectionFactorPropagateF32`, `shellTubeCorrectionFactorU`, `shellTubeCorrectionFactorF32U` | `p` (no unit), `r` (no unit), `shellPasses` (count, no unit) | Correction factor F, with no unit. |
| `shellTubeMaxP`, `shellTubeMaxPF32`, `shellTubeMaxPPropagate`, `shellTubeMaxPPropagateF32`, `shellTubeMaxPU`, `shellTubeMaxPF32U` | `r` (no unit), `shellPasses` (count, no unit) | The limiting P, with no unit; use a smaller P when R is positive. |
| `effectiveness`, `effectivenessF32`, `effectivenessPropagate`, `effectivenessPropagateF32`, `effectivenessU`, `effectivenessF32U` | `arrangement` (no unit), `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `rate`, `rateF32`, `ratePropagate`, `ratePropagateF32`, `rateU`, `rateF32U` | `arrangement` (no unit), `tHotIn` (°C or K), `tColdIn` (same temperature unit), `cHot` (W/K), `cCold` (W/K), `ua` (W/K) | A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. |
| `crossflowBothMixedCorrectionFactor`, `crossflowBothMixedCorrectionFactorF32`, `crossflowBothMixedCorrectionFactorPropagate`, `crossflowBothMixedCorrectionFactorPropagateF32`, `crossflowBothMixedCorrectionFactorU`, `crossflowBothMixedCorrectionFactorF32U` | `p` (no unit), `r` (no unit) | Correction factor F, with no unit. |
| `shellFP`, `shellFPF32`, `shellFPPropagate`, `shellFPPropagateF32`, `shellFPU`, `shellFPF32U` | `ntu1` (no unit), `r` (no unit) | P, no unit, in [0, min(1, 1/r)]. |
| `shellFNtu1`, `shellFNtu1F32`, `shellFNtu1Propagate`, `shellFNtu1PropagateF32`, `shellFNtu1U`, `shellFNtu1F32U` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellFCorrectionFactor`, `shellFCorrectionFactorF32`, `shellFCorrectionFactorPropagate`, `shellFCorrectionFactorPropagateF32`, `shellFCorrectionFactorU`, `shellFCorrectionFactorF32U` | `p` (no unit), `r` (no unit) | F, no unit; always 1. |
| `shellJP`, `shellJPF32`, `shellJPPropagate`, `shellJPPropagateF32`, `shellJPU`, `shellJPF32U` | `ntu1` (no unit), `r` (no unit) | P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. |
| `shellJNtu1`, `shellJNtu1F32`, `shellJNtu1Propagate`, `shellJNtu1PropagateF32`, `shellJNtu1U`, `shellJNtu1F32U` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellJCorrectionFactor`, `shellJCorrectionFactorF32`, `shellJCorrectionFactorPropagate`, `shellJCorrectionFactorPropagateF32`, `shellJCorrectionFactorU`, `shellJCorrectionFactorF32U` | `p` (no unit), `r` (no unit) | F, no unit, in (0, 1]. |
| `shellXP`, `shellXPF32`, `shellXPPropagate`, `shellXPPropagateF32`, `shellXPU`, `shellXPF32U` | `ntu1` (no unit), `r` (no unit) | P, no unit. |
| `shellXNtu1`, `shellXNtu1F32`, `shellXNtu1Propagate`, `shellXNtu1PropagateF32`, `shellXNtu1U`, `shellXNtu1F32U` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellXCorrectionFactor`, `shellXCorrectionFactorF32`, `shellXCorrectionFactorPropagate`, `shellXCorrectionFactorPropagateF32`, `shellXCorrectionFactorU`, `shellXCorrectionFactorF32U` | `p` (no unit), `r` (no unit) | F, no unit, in (0, 1]. |
| `shellJ2P`, `shellJ2PF32`, `shellJ2PPropagate`, `shellJ2PPropagateF32`, `shellJ2PU`, `shellJ2PF32U` | `ntu1` (no unit), `r` (no unit) | P, no unit. P rises with ntu1 to a peak, then falls. |
| `shellJ2Ntu1`, `shellJ2Ntu1F32`, `shellJ2Ntu1Propagate`, `shellJ2Ntu1PropagateF32`, `shellJ2Ntu1U`, `shellJ2Ntu1F32U` | `p` (no unit), `r` (no unit) | ntu1, no unit. |
| `shellJ2CorrectionFactor`, `shellJ2CorrectionFactorF32`, `shellJ2CorrectionFactorPropagate`, `shellJ2CorrectionFactorPropagateF32`, `shellJ2CorrectionFactorU`, `shellJ2CorrectionFactorF32U` | `p` (no unit), `r` (no unit) | F, no unit, in (0, 1]. |
| `pAndR`, `pAndRF32`, `pAndRPropagate`, `pAndRPropagateF32`, `pAndRU`, `pAndRF32U` | `tIn` (°C or K), `tOut` (same temperature unit), `tOtherIn` (same temperature unit), `tOtherOut` (same temperature unit) | A pair `[p, r]`, with no unit. |
| `meanTemperatureDifference`, `meanTemperatureDifferenceF32`, `meanTemperatureDifferencePropagate`, `meanTemperatureDifferencePropagateF32`, `meanTemperatureDifferenceU`, `meanTemperatureDifferenceF32U` | `a` (no unit), `tHotIn` (°C or K), `tHotOut` (same temperature unit), `tColdIn` (same temperature unit), `tColdOut` (same temperature unit) | The corrected mean temperature difference in K or °C difference. |
| `uaFromTemperatures`, `uaFromTemperaturesF32`, `uaFromTemperaturesPropagate`, `uaFromTemperaturesPropagateF32`, `uaFromTemperaturesU`, `uaFromTemperaturesF32U` | `a` (no unit), `tHotIn` (°C or K), `tHotOut` (same temperature unit), `tColdIn` (same temperature unit), `tColdOut` (same temperature unit), `duty` (W) | Conductance in W/K. |
| `seriesCounterflowEffectiveness`, `seriesCounterflowEffectivenessF32`, `seriesCounterflowEffectivenessPropagate`, `seriesCounterflowEffectivenessPropagateF32`, `seriesCounterflowEffectivenessU`, `seriesCounterflowEffectivenessF32U` | `unitEffectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of the group, with no unit. |
| `seriesCounterflowUnitEffectiveness`, `seriesCounterflowUnitEffectivenessF32`, `seriesCounterflowUnitEffectivenessPropagate`, `seriesCounterflowUnitEffectivenessPropagateF32`, `seriesCounterflowUnitEffectivenessU`, `seriesCounterflowUnitEffectivenessF32U` | `effectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of one unit, with no unit. |
| `seriesParallelEffectiveness`, `seriesParallelEffectivenessF32`, `seriesParallelEffectivenessPropagate`, `seriesParallelEffectivenessPropagateF32`, `seriesParallelEffectivenessU`, `seriesParallelEffectivenessF32U` | `unitEffectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of the group, with no unit. |
| `seriesParallelUnitEffectiveness`, `seriesParallelUnitEffectivenessF32`, `seriesParallelUnitEffectivenessPropagate`, `seriesParallelUnitEffectivenessPropagateF32`, `seriesParallelUnitEffectivenessU`, `seriesParallelUnitEffectivenessF32U` | `effectiveness` (no unit), `cr` (no unit), `units` (count, no unit) | Effectiveness of one unit, with no unit. |
| `counterflowTemperaturesAt`, `counterflowTemperaturesAtF32`, `counterflowTemperaturesAtPropagate`, `counterflowTemperaturesAtPropagateF32`, `counterflowTemperaturesAtU`, `counterflowTemperaturesAtF32U` | `tHotIn` (°C or K), `tColdIn` (same temperature unit), `cHot` (W/K), `cCold` (W/K), `ua` (W/K), `z` (no unit) | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. |
| `parallelFlowTemperaturesAt`, `parallelFlowTemperaturesAtF32`, `parallelFlowTemperaturesAtPropagate`, `parallelFlowTemperaturesAtPropagateF32`, `parallelFlowTemperaturesAtU`, `parallelFlowTemperaturesAtF32U` | `tHotIn` (°C or K), `tColdIn` (same temperature unit), `cHot` (W/K), `cCold` (W/K), `ua` (W/K), `z` (no unit) | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. |
| `ntu`, `ntuF32`, `ntuPropagate`, `ntuPropagateF32`, `ntuU`, `ntuF32U` | `arrangement` (no unit), `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit. |
| `sizeUa`, `sizeUaF32`, `sizeUaPropagate`, `sizeUaPropagateF32`, `sizeUaU`, `sizeUaF32U` | `arrangement` (no unit), `tHotIn` (°C or K), `tColdIn` (same temperature unit), `cHot` (W/K), `cCold` (W/K), `duty` (W) | Conductance in W/K. |
| `crossflowBothMixedPeak`, `crossflowBothMixedPeakF32`, `crossflowBothMixedPeakPropagate`, `crossflowBothMixedPeakPropagateF32`, `crossflowBothMixedPeakU`, `crossflowBothMixedPeakF32U` | `cr` (no unit) | A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. |
| `crossflowBothMixedNtu`, `crossflowBothMixedNtuF32`, `crossflowBothMixedNtuPropagate`, `crossflowBothMixedNtuPropagateF32`, `crossflowBothMixedNtuU`, `crossflowBothMixedNtuF32U` | `effectiveness` (no unit), `cr` (no unit) | NTU, with no unit; multiply by Cmin to obtain conductance. |
| `crossflowUnmixedEffectivenessApprox`, `crossflowUnmixedEffectivenessApproxF32`, `crossflowUnmixedEffectivenessApproxPropagate`, `crossflowUnmixedEffectivenessApproxPropagateF32`, `crossflowUnmixedEffectivenessApproxU`, `crossflowUnmixedEffectivenessApproxF32U` | `ntu` (no unit), `cr` (no unit) | Effectiveness, with no unit. |
| `correctionFactor`, `correctionFactorF32`, `correctionFactorPropagate`, `correctionFactorPropagateF32`, `correctionFactorU`, `correctionFactorF32U` | `arrangement` (no unit), `p` (no unit), `r` (no unit) | Correction factor F, with no unit. |
| `noteText` | `note` | a number |

<!-- function-table:end -->

<!-- function-sections:begin -->

### `counterflowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `parallelFlowEffectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `phaseChangeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `counterflowNtu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. PHP throws `HtHxException`.

### `parallelFlowNtu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. PHP throws `HtHxException`.

### `phaseChangeNtu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. PHP throws `HtHxException`.

### `logMeanTemperatureDifference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Inputs:**

- `dt_a`: K or °C difference; first end difference; finite and greater than 0.
- `dt_b`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `counterflowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. PHP throws `HtHxException`.

### `parallelFlowLmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. PHP throws `HtHxException`.

### `crossflowUnmixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `crossflowCmaxMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `crossflowCminMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `crossflowBothMixedEffectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `crossflowCmaxMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. PHP throws `HtHxException`.

### `crossflowCminMixedNtu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. PHP throws `HtHxException`.

### `crossflowUnmixedNtu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. PHP throws `HtHxException`.

### `shellTubeEffectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `shellTubeNtu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. PHP throws `HtHxException`.

### `shellTubeCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. PHP throws `HtHxException`.

### `shellTubeMaxP`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. PHP throws `HtHxException`.

### `rate`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.

**Result:** A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. PHP throws `HtHxException`.

### `crossflowBothMixedCorrectionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** `p` or `r` is outside its range (`InvalidInput`), or the requested heat share is at or above 1 or above the peak of this arrangement (`NoValue`). P = 0 gives 1. PHP throws `HtHxException`.

### `shellFP`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellFNtu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellFCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellJP`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellJNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellJCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellXP`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellXNtu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellXCorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA X shell.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellJ2P`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellJ2Ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `shellJ2CorrectionFactor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. PHP throws `HtHxException`.

### `pAndR`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Inputs:**

- `t_in`: °C or K; chosen stream inlet; any finite value.
- `t_out`: same temperature unit; chosen stream outlet; any finite value.
- `t_other_in`: same temperature unit; other stream inlet; any finite value.
- `t_other_out`: same temperature unit; other stream outlet; any finite value.

**Result:** A pair `[p, r]`, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. PHP throws `HtHxException`.

### `meanTemperatureDifference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. PHP throws `HtHxException`.

### `uaFromTemperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Inputs:**

- `a`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. PHP throws `HtHxException`.

### `seriesCounterflowEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. PHP throws `HtHxException`.

### `seriesCounterflowUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. PHP throws `HtHxException`.

### `seriesParallelEffectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. PHP throws `HtHxException`.

### `seriesParallelUnitEffectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. PHP throws `HtHxException`.

### `counterflowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. PHP throws `HtHxException`.

### `parallelFlowTemperaturesAt`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. PHP throws `HtHxException`.

### `ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. PHP throws `HtHxException`.

### `sizeUa`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. PHP throws `HtHxException`.

### `crossflowBothMixedPeak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. PHP throws `HtHxException`.

### `crossflowBothMixedNtu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. PHP throws `HtHxException`.

### `crossflowUnmixedEffectivenessApprox`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. PHP throws `HtHxException`.

### `correctionFactor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Inputs:**

- `arrangement`: no unit; one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`; shell count must be at least 1 when used.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. PHP throws `HtHxException`.

### `correctionFactorPropagate`

**In plain words:** Same as `correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `counterflowEffectivenessPropagate`

**In plain words:** Same as `counterflow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `counterflow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `counterflowTemperaturesAtPropagate`

**In plain words:** Same as `counterflow_temperatures_at_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `counterflow_temperatures_at_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `crossflowBothMixedCorrectionFactorPropagate`

**In plain words:** Same as `crossflow_both_mixed_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `crossflowBothMixedPeakPropagate`

**In plain words:** Same as `crossflow_both_mixed_peak_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_peak_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `effectivenessPropagate`

**In plain words:** Same as `effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `logMeanTemperatureDifferencePropagate`

**In plain words:** Same as `log_mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `log_mean_temperature_difference_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `meanTemperatureDifferencePropagate`

**In plain words:** Same as `mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `mean_temperature_difference_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `ntuPropagate`

**In plain words:** Same as `ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `pAndRPropagate`

**In plain words:** Same as `p_and_r_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `p_and_r_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `parallelFlowEffectivenessPropagate`

**In plain words:** Same as `parallel_flow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `parallel_flow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `parallelFlowTemperaturesAtPropagate`

**In plain words:** Same as `parallel_flow_temperatures_at_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `parallel_flow_temperatures_at_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `phaseChangeEffectivenessPropagate`

**In plain words:** Same as `phase_change_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `phaseChangeNtuPropagate`

**In plain words:** Same as `phase_change_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `ratePropagate`

**In plain words:** Same as `rate_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `rate_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `seriesCounterflowEffectivenessPropagate`

**In plain words:** Same as `series_counterflow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_counterflow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `seriesCounterflowUnitEffectivenessPropagate`

**In plain words:** Same as `series_counterflow_unit_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_counterflow_unit_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `seriesParallelEffectivenessPropagate`

**In plain words:** Same as `series_parallel_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_parallel_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `seriesParallelUnitEffectivenessPropagate`

**In plain words:** Same as `series_parallel_unit_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_parallel_unit_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `shellJ2CorrectionFactorPropagate`

**In plain words:** Same as `shell_j2_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_j2_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeCorrectionFactorPropagate`

**In plain words:** Same as `shell_tube_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeEffectivenessPropagate`

**In plain words:** Same as `shell_tube_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeMaxPPropagate`

**In plain words:** Same as `shell_tube_max_p_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_max_p_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeNtuPropagate`

**In plain words:** Same as `shell_tube_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `sizeUaPropagate`

**In plain words:** Same as `size_ua_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `size_ua_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `uaFromTemperaturesPropagate`

**In plain words:** Same as `ua_from_temperatures_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ua_from_temperatures_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails. PHP throws `HtHxException`.

### `correctionFactorU`

**In plain words:** Same as `correction_factor`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for p and for r, in the same order; the arrangement stays plain.

**Result:** The correction factor with its std_dev and a near_limit warning when p or r is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `counterflowEffectivenessU`

**In plain words:** Same as `counterflow_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `counterflow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a counterflow exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `counterflowTemperaturesAtU`

**In plain words:** Same as `counterflow_temperatures_at`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `counterflow_temperatures_at`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the two stream temperatures at a position of a counterflow exchanger), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `crossflowBothMixedCorrectionFactorU`

**In plain words:** Same as `crossflow_both_mixed_correction_factor`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `crossflow_both_mixed_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for crossflow with both streams mixed, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `crossflowBothMixedPeakU`

**In plain words:** Same as `crossflow_both_mixed_peak`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for cr.

**Result:** The NTU and the effectiveness at the peak, each with its std_dev; an output with no finite single derivative is unavailable with a reason and the other stays normal.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `effectivenessU`

**In plain words:** Same as `effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `logMeanTemperatureDifferenceU`

**In plain words:** Same as `log_mean_temperature_difference`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `log_mean_temperature_difference`, in the same order.

**Result:** The log mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `meanTemperatureDifferenceU`

**In plain words:** Same as `mean_temperature_difference`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `mean_temperature_difference`, in the same order.

**Result:** The mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `ntuU`

**In plain words:** Same as `ntu`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `pAndRU`

**In plain words:** Same as `p_and_r`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `p_and_r`, in the same order.

**Result:** P and R, each with its std_dev; an output is unavailable, with a reason, where its slope has no single value.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `parallelFlowEffectivenessU`

**In plain words:** Same as `parallel_flow_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `parallel_flow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a parallel-flow exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `parallelFlowTemperaturesAtU`

**In plain words:** Same as `parallel_flow_temperatures_at`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `parallel_flow_temperatures_at`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the two stream temperatures at a position of a parallel-flow exchanger), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `phaseChangeEffectivenessU`

**In plain words:** Same as `phase_change_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of an exchanger with a phase change, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `phaseChangeNtuU`

**In plain words:** Same as `phase_change_ntu`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_ntu`, in the same order.

**Result:** The size needed when one stream stays at a fixed temperature, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `rateU`

**In plain words:** Same as `rate`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `rate`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the duty and the two outlet temperatures), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `seriesCounterflowEffectivenessU`

**In plain words:** Same as `series_counterflow_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_counterflow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of exchanger units in counterflow series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `seriesCounterflowUnitEffectivenessU`

**In plain words:** Same as `series_counterflow_unit_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_counterflow_unit_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of one unit of a counterflow series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `seriesParallelEffectivenessU`

**In plain words:** Same as `series_parallel_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_parallel_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of exchanger units in parallel series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `seriesParallelUnitEffectivenessU`

**In plain words:** Same as `series_parallel_unit_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_parallel_unit_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of one unit of a parallel series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `shellJ2CorrectionFactorU`

**In plain words:** Same as `shell_j2_correction_factor`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_j2_correction_factor`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The correction of the temperature difference for the TEMA J shell with two shell-side passes, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeCorrectionFactorU`

**In plain words:** Same as `shell_tube_correction_factor`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for a shell-and-tube device, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeEffectivenessU`

**In plain words:** Same as `shell_tube_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a shell-and-tube exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeMaxPU`

**In plain words:** Same as `shell_tube_max_p`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_max_p`, in the same order.

**Result:** The largest heat share a shell-and-tube device can reach, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `shellTubeNtuU`

**In plain words:** Same as `shell_tube_ntu`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of a shell-and-tube exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `sizeUaU`

**In plain words:** Same as `size_ua`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `size_ua`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The UA that gives a duty, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

### `uaFromTemperaturesU`

**In plain words:** Same as `ua_from_temperatures`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `ua_from_temperatures`, in the same order.

**Result:** The UA value, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails. PHP throws `HtHxException`.

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite

<!-- function-sections:end -->

## Numbers with a standard deviation

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

A method with the suffix `U` takes a `Measured` (a value and a standard deviation) for each real input, in the plain order. Inputs that are exact (the arrangement, the passes, the number of units) keep their plain types.
A method with one output returns an `UncertainResult`. A method with several outputs returns an `array` of `UncertainResult`.
`UncertainResult` has `value`, `stdDev`, `note` and `noteText`. A `note` of 0 means nothing to report. A `note` of 1 (`near_limit`) means that an input is close to a limit. A `note` of 2 means that the value is not available: `value` and `stdDev` are NAN.
Read `note` after each call: a call that returns without an error can still have a note.

```php
$result = Hthx::counterflowEffectivenessU(new Measured(1.0, 0.01), new Measured(1.0, 0.0));
echo $result->value, " ", $result->stdDev, " ", $result->noteText, "\n";
```

A `U` call throws `HtHxException` for an input that the plain call rejects. A `Propagate` call takes arrays of values and standard deviations, and an optional correlation matrix, and gives a `Propagation` with `values`, `stdDevs`, `notes` and `gradient`.

## Release notes

- Rust 0.1.0 and 0.1.1 (2026-12-08) set the calculations that this library holds. They are all in this page.
- This language has no release of its own today.
- The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
