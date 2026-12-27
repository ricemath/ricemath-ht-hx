# @ricemath/ht-hx, for JavaScript and TypeScript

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

This package runs the calculations in a WebAssembly file (`ht-hx.wasm`). WebAssembly is a compact program format that Node and browsers can run. The package has types for TypeScript.

## Install

```sh
npm install @ricemath/ht-hx
```

- Version 0.1.1, released on npm on 2026-12-12.
- Node 22 or later, or a browser that runs WebAssembly. The package works on every platform that runs these.
- The package is an ES module (it uses `import`). It has no dependencies.

Import line:

```js
import { HtHxError, load } from '@ricemath/ht-hx';
```

## Quick start

In Node, `load()` reads the `.wasm` file with `readFile`. In a browser, it uses `fetch` to find `ht-hx.wasm` next to `ht-hx.js`.
A bundler can move the `.wasm` file. Then you give `load` the bytes or a compiled `WebAssembly.Module`, as in the browser example.

Node, a program that gets a result:

```js
import { load } from '@ricemath/ht-hx';

const m = await load();
console.log(m.f64.counterflowEffectiveness(2, 0.5));
console.log(m.f64.counterflowLmtd(150, 100, 40, 90));
```

```text
0.7746003264394359
60
```

Node, a program that shows an error:

```js
import { HtHxError, load } from '@ricemath/ht-hx';

const m = await load();
try {
  m.f64.counterflowEffectiveness(-1, 0.5);
} catch (e) {
  if (!(e instanceof HtHxError)) throw e;
  console.log(e.status, e.code, e.input);
  console.log(e.reason);
}
```

```text
257 invalid_input ntu
must be finite and at least 0
```

Browser (serve the `.wasm` file at the path that you give):

```js
import { load } from '@ricemath/ht-hx';

const bytes = await (await fetch('/assets/ht-hx.wasm')).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.counterflowEffectiveness(2, 0.5));
```

```text
0.7746003264394359
```

## Functions

`load()` returns a promise of an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has one camelCase member for each function. It also has `call(name, args)`, which calls a function by its name.
The arguments are positional numbers, in the order of the Inputs table. `f64` calculates in double precision. `f32` rounds each input to single precision first (see Number types).
An arrangement is a code from 0 to 6. Shell passes and units are whole numbers.

| Function | Arguments |
|---|---|
| [`counterflowEffectiveness`](#counterfloweffectiveness) | `ntu`, `cr` |
| [`parallelFlowEffectiveness`](#parallelfloweffectiveness) | `ntu`, `cr` |
| [`phaseChangeEffectiveness`](#phasechangeeffectiveness) | `ntu` |
| [`shellTubeEffectiveness`](#shelltubeeffectiveness) | `ntu`, `cr`, `shell_passes` |
| [`crossflowUnmixedEffectiveness`](#crossflowunmixedeffectiveness) | `ntu`, `cr` |
| [`crossflowUnmixedEffectivenessApprox`](#crossflowunmixedeffectivenessapprox) | `ntu`, `cr` |
| [`crossflowCmaxMixedEffectiveness`](#crossflowcmaxmixedeffectiveness) | `ntu`, `cr` |
| [`crossflowCminMixedEffectiveness`](#crossflowcminmixedeffectiveness) | `ntu`, `cr` |
| [`crossflowBothMixedEffectiveness`](#crossflowbothmixedeffectiveness) | `ntu`, `cr` |
| [`counterflowNtu`](#counterflowntu) | `effectiveness`, `cr` |
| [`parallelFlowNtu`](#parallelflowntu) | `effectiveness`, `cr` |
| [`phaseChangeNtu`](#phasechangentu) | `effectiveness` |
| [`shellTubeNtu`](#shelltubentu) | `effectiveness`, `cr`, `shell_passes` |
| [`crossflowUnmixedNtu`](#crossflowunmixedntu) | `effectiveness`, `cr` |
| [`crossflowCmaxMixedNtu`](#crossflowcmaxmixedntu) | `effectiveness`, `cr` |
| [`crossflowCminMixedNtu`](#crossflowcminmixedntu) | `effectiveness`, `cr` |
| [`crossflowBothMixedNtu`](#crossflowbothmixedntu) | `effectiveness`, `cr` |
| [`crossflowBothMixedPeak`](#crossflowbothmixedpeak) | `cr` |
| [`seriesCounterflowEffectiveness`](#seriescounterfloweffectiveness) | `unit_effectiveness`, `cr`, `units` |
| [`seriesCounterflowUnitEffectiveness`](#seriescounterflowuniteffectiveness) | `effectiveness`, `cr`, `units` |
| [`seriesParallelEffectiveness`](#seriesparalleleffectiveness) | `unit_effectiveness`, `cr`, `units` |
| [`seriesParallelUnitEffectiveness`](#seriesparalleluniteffectiveness) | `effectiveness`, `cr`, `units` |
| [`counterflowTemperaturesAt`](#counterflowtemperaturesat) | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` |
| [`parallelFlowTemperaturesAt`](#parallelflowtemperaturesat) | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` |
| [`logMeanTemperatureDifference`](#logmeantemperaturedifference) | `dt_a`, `dt_b` |
| [`counterflowLmtd`](#counterflowlmtd) | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` |
| [`parallelFlowLmtd`](#parallelflowlmtd) | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` |
| [`pAndR`](#pandr) | `t_in`, `t_out`, `t_other_in`, `t_other_out` |
| [`meanTemperatureDifference`](#meantemperaturedifference) | `arrangement`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` |
| [`uaFromTemperatures`](#uafromtemperatures) | `arrangement`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out`, `duty` |
| [`shellTubeCorrectionFactor`](#shelltubecorrectionfactor) | `p`, `r`, `shell_passes` |
| [`shellTubeMaxP`](#shelltubemaxp) | `r`, `shell_passes` |
| [`correctionFactor`](#correctionfactor) | `arrangement`, `shell_passes`, `p`, `r` |
| [`effectiveness`](#effectiveness) | `arrangement`, `shell_passes`, `ntu`, `cr` |
| [`rate`](#rate) | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua` |
| [`ntu`](#ntu) | `arrangement`, `shell_passes`, `effectiveness`, `cr` |
| [`sizeUa`](#sizeua) | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `duty` |
| [`crossflowBothMixedCorrectionFactor`](#crossflowbothmixedcorrectionfactor) | `p`, `r` |
| [`shellFP`](#shellfp) | `ntu1`, `r` |
| [`shellFNtu1`](#shellfntu1) | `p`, `r` |
| [`shellFCorrectionFactor`](#shellfcorrectionfactor) | `p`, `r` |
| [`shellJP`](#shelljp) | `ntu1`, `r` |
| [`shellJNtu1`](#shelljntu1) | `p`, `r` |
| [`shellJCorrectionFactor`](#shelljcorrectionfactor) | `p`, `r` |
| [`shellXP`](#shellxp) | `ntu1`, `r` |
| [`shellXNtu1`](#shellxntu1) | `p`, `r` |
| [`shellXCorrectionFactor`](#shellxcorrectionfactor) | `p`, `r` |
| [`shellJ2P`](#shellj2p) | `ntu1`, `r` |
| [`shellJ2Ntu1`](#shellj2ntu1) | `p`, `r` |
| [`shellJ2CorrectionFactor`](#shellj2correctionfactor) | `p`, `r` |

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite (these are number helpers of the Rust library), phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, correction_factor_u, correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.

Arrangement codes:

| Code | Arrangement |
|---|---|
| 0 | counterflow |
| 1 | parallel flow |
| 2 | shell and tube |
| 3 | crossflow, both streams unmixed |
| 4 | crossflow, Cmax stream mixed |
| 5 | crossflow, Cmin stream mixed |
| 6 | crossflow, both streams mixed |

### `counterflowEffectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:** `m.f64.counterflowEffectiveness(ntu, cr)` (double precision) or `m.f32.counterflowEffectiveness(ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.counterflowEffectiveness(2, 0.5));
  console.log(m.f32.counterflowEffectiveness(2, 0.5));
  ```

  ```text
  0.7746003264394359
  0.7746002674102783
  ```
- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `parallelFlowEffectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:** `m.f64.parallelFlowEffectiveness(ntu, cr)` (double precision) or `m.f32.parallelFlowEffectiveness(ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.parallelFlowEffectiveness(2, 0.5));
  console.log(m.f32.parallelFlowEffectiveness(2, 0.5));
  ```

  ```text
  0.6334752877547574
  0.6334753036499023
  ```
- **Method:** Uses the parallel-flow exponential relation.

### `phaseChangeEffectiveness`

- **In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:** `m.f64.phaseChangeEffectiveness(ntu)` (double precision) or `m.f32.phaseChangeEffectiveness(ntu)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.phaseChangeEffectiveness(2));
  console.log(m.f32.phaseChangeEffectiveness(2));
  ```

  ```text
  0.8646647167633873
  0.8646647334098816
  ```
- **Method:** Uses the zero-capacity-ratio exponential relation.

### `shellTubeEffectiveness`

- **In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:** `m.f64.shellTubeEffectiveness(ntu, cr, shell_passes)` (double precision) or `m.f32.shellTubeEffectiveness(ntu, cr, shell_passes)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `shell_passes` | `number` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellTubeEffectiveness(2, 0.5, 2));
  console.log(m.f32.shellTubeEffectiveness(2, 0.5, 2));
  ```

  ```text
  0.7522272005876949
  0.7522271871566772
  ```
- **Method:** Computes one shell and combines equal shells in counterflow series.

### `crossflowUnmixedEffectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:** `m.f64.crossflowUnmixedEffectiveness(ntu, cr)` (double precision) or `m.f32.crossflowUnmixedEffectiveness(ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite in [0, 1000000] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowUnmixedEffectiveness(2, 0.5));
  console.log(m.f32.crossflowUnmixedEffectiveness(2, 0.5));
  ```

  ```text
  0.7324092524821475
  0.7324092388153076
  ```
- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `crossflowUnmixedEffectivenessApprox`

- **In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:** `m.f64.crossflowUnmixedEffectivenessApprox(ntu, cr)` (double precision) or `m.f32.crossflowUnmixedEffectivenessApprox(ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowUnmixedEffectivenessApprox(2, 0.5));
  console.log(m.f32.crossflowUnmixedEffectivenessApprox(2, 0.5));
  ```

  ```text
  0.7387584625420099
  0.7387584447860718
  ```
- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `crossflowCmaxMixedEffectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `m.f64.crossflowCmaxMixedEffectiveness(ntu, cr)` (double precision) or `m.f32.crossflowCmaxMixedEffectiveness(ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowCmaxMixedEffectiveness(2, 0.5));
  console.log(m.f32.crossflowCmaxMixedEffectiveness(2, 0.5));
  ```

  ```text
  0.7020127152802531
  0.7020127177238464
  ```
- **Method:** Uses the Cmax-mixed exponential relation.

### `crossflowCminMixedEffectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `m.f64.crossflowCminMixedEffectiveness(ntu, cr)` (double precision) or `m.f32.crossflowCminMixedEffectiveness(ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowCminMixedEffectiveness(2, 0.5));
  console.log(m.f32.crossflowCminMixedEffectiveness(2, 0.5));
  ```

  ```text
  0.7175464361494597
  0.7175464630126953
  ```
- **Method:** Uses the Cmin-mixed exponential relation.

### `crossflowBothMixedEffectiveness`

- **In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:** `m.f64.crossflowBothMixedEffectiveness(ntu, cr)` (double precision) or `m.f32.crossflowBothMixedEffectiveness(ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowBothMixedEffectiveness(2, 0.5));
  console.log(m.f32.crossflowBothMixedEffectiveness(2, 0.5));
  ```

  ```text
  0.6908434249226126
  0.6908434629440308
  ```
- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### `counterflowNtu`

- **In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:** `m.f64.counterflowNtu(effectiveness, cr)` (double precision) or `m.f32.counterflowNtu(effectiveness, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is 1.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.counterflowNtu(0.6, 0.5));
  console.log(m.f32.counterflowNtu(0.6, 0.5));
  ```

  ```text
  1.1192315758708453
  1.1192317008972168
  ```
- **Method:** Uses the inverse counterflow relation with a logarithm.

### `parallelFlowNtu`

- **In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:** `m.f64.parallelFlowNtu(effectiveness, cr)` (double precision) or `m.f32.parallelFlowNtu(effectiveness, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above `1 / (1 + cr)`.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.parallelFlowNtu(0.6, 0.5));
  console.log(m.f32.parallelFlowNtu(0.6, 0.5));
  ```

  ```text
  1.5350567286626966
  1.5350569486618042
  ```
- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `phaseChangeNtu`

- **In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:** `m.f64.phaseChangeNtu(effectiveness)` (double precision) or `m.f32.phaseChangeNtu(effectiveness)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is 1.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.phaseChangeNtu(0.6));
  console.log(m.f32.phaseChangeNtu(0.6));
  ```

  ```text
  0.916290731874155
  0.9162907600402832
  ```
- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `shellTubeNtu`

- **In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:** `m.f64.shellTubeNtu(effectiveness, cr, shell_passes)` (double precision) or `m.f32.shellTubeNtu(effectiveness, cr, shell_passes)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `shell_passes` | `number` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellTubeNtu(0.6, 0.5, 2));
  console.log(m.f32.shellTubeNtu(0.6, 0.5, 2));
  ```

  ```text
  1.1500232352796877
  1.1500234603881836
  ```
- **Method:** Undoes the shell combination and then the one-shell relation.

### `crossflowUnmixedNtu`

- **In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:** `m.f64.crossflowUnmixedNtu(effectiveness, cr)` (double precision) or `m.f32.crossflowUnmixedNtu(effectiveness, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowUnmixedNtu(0.6, 0.5));
  console.log(m.f32.crossflowUnmixedNtu(0.6, 0.5));
  ```

  ```text
  1.2048778603797647
  1.2048779726028442
  ```
- **Method:** Solves the exact forward series for NTU within its input limit.

### `crossflowCmaxMixedNtu`

- **In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `m.f64.crossflowCmaxMixedNtu(effectiveness, cr)` (double precision) or `m.f32.crossflowCmaxMixedNtu(effectiveness, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowCmaxMixedNtu(0.6, 0.5));
  console.log(m.f32.crossflowCmaxMixedNtu(0.6, 0.5));
  ```

  ```text
  1.2494929284799574
  1.24949312210083
  ```
- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `crossflowCminMixedNtu`

- **In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `m.f64.crossflowCminMixedNtu(effectiveness, cr)` (double precision) or `m.f32.crossflowCminMixedNtu(effectiveness, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowCminMixedNtu(0.6, 0.5));
  console.log(m.f32.crossflowCminMixedNtu(0.6, 0.5));
  ```

  ```text
  1.22551503270248
  1.2255151271820068
  ```
- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `crossflowBothMixedNtu`

- **In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:** `m.f64.crossflowBothMixedNtu(effectiveness, cr)` (double precision) or `m.f32.crossflowBothMixedNtu(effectiveness, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowBothMixedNtu(0.5, 0.5));
  console.log(m.f32.crossflowBothMixedNtu(0.5, 0.5));
  ```

  ```text
  0.8611614062807658
  0.861161470413208
  ```
- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `crossflowBothMixedPeak`

- **In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:** `m.f64.crossflowBothMixedPeak(cr)` (double precision) or `m.f32.crossflowBothMixedPeak(cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a frozen object with these fields:

  - `ntu` (`number`, no unit): NTU at the peak
  - `effectiveness` (`number`, no unit): effectiveness at the peak
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The capacity ratio is zero, or the solver reaches its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowBothMixedPeak(0.5));
  console.log(m.f32.crossflowBothMixedPeak(0.5));
  ```

  ```text
  { ntu: 4.1027648485384, effectiveness: 0.74248552406383 }
  { ntu: 4.102765083312988, effectiveness: 0.742485523223877 }
  ```
- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `seriesCounterflowEffectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

- **Call:** `m.f64.seriesCounterflowEffectiveness(unit_effectiveness, cr, units)` (double precision) or `m.f32.seriesCounterflowEffectiveness(unit_effectiveness, cr, units)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit_effectiveness` | `number` | no unit | one-unit effectiveness | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `number` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `number`. Effectiveness of the group, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Zero and one are accepted as limits.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.seriesCounterflowEffectiveness(0.5, 0.5, 3));
  console.log(m.f32.seriesCounterflowEffectiveness(0.5, 0.5, 3));
  ```

  ```text
  0.8260869565217391
  0.8260869383811951
  ```
- **Method:** Uses the counterflow series combination.

### `seriesCounterflowUnitEffectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

- **Call:** `m.f64.seriesCounterflowUnitEffectiveness(effectiveness, cr, units)` (double precision) or `m.f32.seriesCounterflowUnitEffectiveness(effectiveness, cr, units)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | whole-group effectiveness | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `number` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `number`. Effectiveness of one unit, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Zero and one are accepted as limits.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.seriesCounterflowUnitEffectiveness(0.8, 0.5, 3));
  console.log(m.f32.seriesCounterflowUnitEffectiveness(0.8, 0.5, 3));
  ```

  ```text
  0.4693550246598942
  0.469355046749115
  ```
- **Method:** Uses the counterflow series combination in reverse.

### `seriesParallelEffectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

- **Call:** `m.f64.seriesParallelEffectiveness(unit_effectiveness, cr, units)` (double precision) or `m.f32.seriesParallelEffectiveness(unit_effectiveness, cr, units)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit_effectiveness` | `number` | no unit | one-unit effectiveness | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `number` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `number`. Effectiveness of the group, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Effectiveness must be below `1 / (1 + cr)`.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.seriesParallelEffectiveness(0.5, 0.5, 3));
  console.log(m.f32.seriesParallelEffectiveness(0.5, 0.5, 3));
  ```

  ```text
  0.65625
  0.65625
  ```
- **Method:** Uses the parallel series combination.

### `seriesParallelUnitEffectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

- **Call:** `m.f64.seriesParallelUnitEffectiveness(effectiveness, cr, units)` (double precision) or `m.f32.seriesParallelUnitEffectiveness(effectiveness, cr, units)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `number` | no unit | whole-group effectiveness | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `number` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `number`. Effectiveness of one unit, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Effectiveness must be below `1 / (1 + cr)`.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.seriesParallelUnitEffectiveness(0.5, 0.5, 3));
  console.log(m.f32.seriesParallelUnitEffectiveness(0.5, 0.5, 3));
  ```

  ```text
  0.2466929833683756
  0.2466929703950882
  ```
- **Method:** Uses the parallel series combination in reverse.

### `counterflowTemperaturesAt`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

- **Call:** `m.f64.counterflowTemperaturesAt(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)` (double precision) or `m.f32.counterflowTemperaturesAt(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `number` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `number` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `number` | W/K | exchanger conductance | finite and at least 0 |
  | `z` | `number` | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** a frozen object with these fields:

  - `hot` (`number`, input temperature unit): hot stream temperature at the position
  - `cold` (`number`, input temperature unit): cold stream temperature at the position
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The rating calculation can also fail; all its input rules apply.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.counterflowTemperaturesAt(100, 20, 2, 3, 2, 0.5));
  console.log(m.f32.counterflowTemperaturesAt(100, 20, 2, 3, 2, 0.5));
  ```

  ```text
  { hot: 76.4863698297654, cold: 33.26923881662677 }
  { hot: 76.48637390136719, cold: 33.26923751831055 }
  ```
- **Method:** Uses the rating result and the temperature profile for counterflow.

### `parallelFlowTemperaturesAt`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

- **Call:** `m.f64.parallelFlowTemperaturesAt(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)` (double precision) or `m.f32.parallelFlowTemperaturesAt(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `number` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `number` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `number` | W/K | exchanger conductance | finite and at least 0 |
  | `z` | `number` | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** a frozen object with these fields:

  - `hot` (`number`, input temperature unit): hot stream temperature at the position
  - `cold` (`number`, input temperature unit): cold stream temperature at the position
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The rating calculation can also fail; all its input rules apply.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.parallelFlowTemperaturesAt(100, 20, 2, 3, 2, 0.5));
  console.log(m.f32.parallelFlowTemperaturesAt(100, 20, 2, 3, 2, 0.5));
  ```

  ```text
  { hot: 72.86071400833976, cold: 38.0928573277735 }
  { hot: 72.8607177734375, cold: 38.092857360839844 }
  ```
- **Method:** Uses the rating result and the temperature profile for parallel flow.

### `logMeanTemperatureDifference`

- **In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:** `m.f64.logMeanTemperatureDifference(dt_a, dt_b)` (double precision) or `m.f32.logMeanTemperatureDifference(dt_a, dt_b)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dt_a` | `number` | K or °C difference | first end difference | finite and greater than 0 |
  | `dt_b` | `number` | same difference unit | second end difference | finite and greater than 0 |

- **Result:** `number`. The log mean temperature difference, in the input difference unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.logMeanTemperatureDifference(60, 30));
  console.log(m.f32.logMeanTemperatureDifference(60, 30));
  ```

  ```text
  43.2808512266689
  43.28084945678711
  ```
- **Method:** Uses a logarithmic mean with a separate form for equal differences.

### `counterflowLmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

- **Call:** `m.f64.counterflowLmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)` (double precision) or `m.f32.counterflowLmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `number` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `number` | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `number`. LMTD in K or °C difference.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.counterflowLmtd(150, 100, 40, 90));
  console.log(m.f32.counterflowLmtd(150, 100, 40, 90));
  ```

  ```text
  60
  60
  ```
- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `parallelFlowLmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

- **Call:** `m.f64.parallelFlowLmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)` (double precision) or `m.f32.parallelFlowLmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `number` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `number` | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `number`. LMTD in K or °C difference.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.parallelFlowLmtd(150, 100, 40, 90));
  console.log(m.f32.parallelFlowLmtd(150, 100, 40, 90));
  ```

  ```text
  41.70323914242463
  41.70323944091797
  ```
- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `pAndR`

- **In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

- **Call:** `m.f64.pAndR(t_in, t_out, t_other_in, t_other_out)` (double precision) or `m.f32.pAndR(t_in, t_out, t_other_in, t_other_out)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_in` | `number` | °C or K | chosen stream inlet | any finite value |
  | `t_out` | `number` | same temperature unit | chosen stream outlet | any finite value |
  | `t_other_in` | `number` | same temperature unit | other stream inlet | any finite value |
  | `t_other_out` | `number` | same temperature unit | other stream outlet | any finite value |

- **Result:** a frozen object with these fields:

  - `p` (`number`, no unit): temperature effectiveness P
  - `r` (`number`, no unit): capacity ratio R
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.pAndR(40, 90, 150, 100));
  console.log(m.f32.pAndR(40, 90, 150, 100));
  ```

  ```text
  { p: 0.45454545454545453, r: 1 }
  { p: 0.4545454680919647, r: 1 }
  ```
- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `meanTemperatureDifference`

- **In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

- **Call:** `m.f64.meanTemperatureDifference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)` (double precision) or `m.f32.meanTemperatureDifference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `number` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `number` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `number` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `number` | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `number`. The corrected mean temperature difference in K or °C difference.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.meanTemperatureDifference(0, 0, 150, 100, 40, 90));
  console.log(m.f32.meanTemperatureDifference(0, 0, 150, 100, 40, 90));
  ```

  ```text
  60
  60
  ```
- **Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### `uaFromTemperatures`

- **In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

- **Call:** `m.f64.uaFromTemperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)` (double precision) or `m.f32.uaFromTemperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `number` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `number` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `number` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `number` | same temperature unit | cold outlet temperature | any finite value |
  | `duty` | `number` | W | heat to move per second | finite and at least 0 |

- **Result:** `number`. Conductance in W/K.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.uaFromTemperatures(0, 0, 150, 100, 40, 90, 1000));
  console.log(m.f32.uaFromTemperatures(0, 0, 150, 100, 40, 90, 1000));
  ```

  ```text
  16.666666666666668
  16.66666603088379
  ```
- **Method:** Divides duty by the corrected mean temperature difference.

### `shellTubeCorrectionFactor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:** `m.f64.shellTubeCorrectionFactor(p, r, shell_passes)` (double precision) or `m.f32.shellTubeCorrectionFactor(p, r, shell_passes)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | chosen stream temperature ratio P | finite in [0, 1] |
  | `r` | `number` | no unit | ratio R of the stream temperature changes | finite and at least 0 |
  | `shell_passes` | `number` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |

- **Result:** `number`. Correction factor F, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellTubeCorrectionFactor(0.3, 0.8, 1));
  console.log(m.f32.shellTubeCorrectionFactor(0.3, 0.8, 1));
  ```

  ```text
  0.9770266342492219
  0.9770265221595764
  ```
- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `shellTubeMaxP`

- **In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:** `m.f64.shellTubeMaxP(r, shell_passes)` (double precision) or `m.f32.shellTubeMaxP(r, shell_passes)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `number` | no unit | ratio R of the stream temperature changes | finite and at least 0 |
  | `shell_passes` | `number` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |

- **Result:** `number`. The limiting P, with no unit; use a smaller P when R is positive.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellTubeMaxP(0.8, 1));
  console.log(m.f32.shellTubeMaxP(0.8, 1));
  ```

  ```text
  0.6492189406417878
  0.6492189168930054
  ```
- **Method:** Finds the one-shell limit and combines the equal shells.

### `correctionFactor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:** `m.f64.correctionFactor(arrangement, shell_passes, p, r)` (double precision) or `m.f32.correctionFactor(arrangement, shell_passes, p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `number` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `number` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `p` | `number` | no unit | chosen stream temperature ratio P | finite in [0, 1] |
  | `r` | `number` | no unit | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** `number`. Correction factor F, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.correctionFactor(2, 1, 0.3, 0.8));
  console.log(m.f32.correctionFactor(2, 1, 0.3, 0.8));
  ```

  ```text
  0.9770266342492219
  0.9770265221595764
  ```
- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### `effectiveness`

- **In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:** `m.f64.effectiveness(arrangement, shell_passes, ntu, cr)` (double precision) or `m.f32.effectiveness(arrangement, shell_passes, ntu, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `number` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `number` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `ntu` | `number` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. Effectiveness, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-unmixed crossflow needs NTU at most 1000000.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.effectiveness(0, 0, 2, 0.5));
  console.log(m.f32.effectiveness(0, 0, 2, 0.5));
  ```

  ```text
  0.7746003264394359
  0.7746002674102783
  ```
- **Method:** Calls the effectiveness function for the selected arrangement.

### `rate`

- **In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

- **Call:** `m.f64.rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)` (double precision) or `m.f32.rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `number` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `number` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `number` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `number` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `number` | W/K | exchanger conductance | finite and at least 0 |

- **Result:** a frozen object with these fields:

  - `duty` (`number`, W (capacity rate times temperature unit)): heat moved per second
  - `t_hot_out` (`number`, input temperature unit): hot outlet temperature
  - `t_cold_out` (`number`, input temperature unit): cold outlet temperature
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.rate(0, 0, 100, 20, 2, 3, 2));
  console.log(m.f32.rate(0, 0, 100, 20, 2, 3, 2));
  ```

  ```text
  {
    duty: 86.83497679034954,
    t_hot_out: 56.58251160482523,
    t_cold_out: 48.94499226344984
  }
  {
    duty: 86.83497619628906,
    t_hot_out: 56.58251190185547,
    t_cold_out: 48.94499206542969
  }
  ```
- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `ntu`

- **In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:** `m.f64.ntu(arrangement, shell_passes, effectiveness, cr)` (double precision) or `m.f32.ntu(arrangement, shell_passes, effectiveness, cr)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `number` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `number` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `effectiveness` | `number` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `number` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `number`. NTU, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.ntu(0, 0, 0.6, 0.5));
  console.log(m.f32.ntu(0, 0, 0.6, 0.5));
  ```

  ```text
  1.1192315758708453
  1.1192317008972168
  ```
- **Method:** Calls the inverse function for the selected arrangement.

### `sizeUa`

- **In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

- **Call:** `m.f64.sizeUa(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)` (double precision) or `m.f32.sizeUa(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `number` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `number` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `number` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `number` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `number` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `number` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `duty` | `number` | W | heat to move per second | finite and at least 0 |

- **Result:** `number`. Conductance in W/K.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.sizeUa(0, 0, 100, 20, 2, 3, 100));
  console.log(m.f32.sizeUa(0, 0, 100, 20, 2, 3, 100));
  ```

  ```text
  2.6509965136742357
  2.650996446609497
  ```
- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### `crossflowBothMixedCorrectionFactor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

- **Call:** `m.f64.crossflowBothMixedCorrectionFactor(p, r)` (double precision) or `m.f32.crossflowBothMixedCorrectionFactor(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | chosen stream temperature ratio P | finite in [0, 1] |
  | `r` | `number` | no unit | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** `number`. Correction factor F, with no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: `p` or `r` is outside its range (`InvalidInput`), or the requested heat share is at or above 1 or above the peak of this arrangement (`NoValue`). P = 0 gives 1.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.crossflowBothMixedCorrectionFactor(0.3, 0.8));
  console.log(m.f32.crossflowBothMixedCorrectionFactor(0.3, 0.8));
  ```

  ```text
  0.976971375468565
  0.9769712686538696
  ```
- **Method:** The ratio of the counterflow NTU to the rising-branch both-mixed NTU at the same heat share and capacity ratio.

### `shellFP`

- **In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

- **Call:** `m.f64.shellFP(ntu1, r)` (double precision) or `m.f32.shellFP(ntu1, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `number` | no unit | UA / Cs, shell-side heat capacity rate | finite, at least 0 |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 (may exceed 1) |

- **Result:** `number`. P, no unit, in [0, min(1, 1/r)].
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellFP(0.5, 1.5));
  console.log(m.f32.shellFP(0.5, 1.5));
  ```

  ```text
  0.30671028439357795
  0.30671027302742004
  ```
- **Method:** Counterflow relation at ntu1 and r.

### `shellFNtu1`

- **In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

- **Call:** `m.f64.shellFNtu1(p, r)` (double precision) or `m.f32.shellFNtu1(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | requested P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. ntu1, no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellFNtu1(0.3, 0.8));
  console.log(m.f32.shellFNtu1(0.3, 0.8));
  ```

  ```text
  0.41119049118486045
  0.4111904799938202
  ```
- **Method:** Inverse counterflow relation.

### `shellFCorrectionFactor`

- **In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

- **Call:** `m.f64.shellFCorrectionFactor(p, r)` (double precision) or `m.f32.shellFCorrectionFactor(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. F, no unit; always 1.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellFCorrectionFactor(0.3, 0.8));
  console.log(m.f32.shellFCorrectionFactor(0.3, 0.8));
  ```

  ```text
  1
  1
  ```
- **Method:** Checks the range, then returns 1.

### `shellJP`

- **In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

- **Call:** `m.f64.shellJP(ntu1, r)` (double precision) or `m.f32.shellJP(ntu1, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `number` | no unit | UA / Cs | finite, at least 0 |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellJP(0.5, 1.5));
  console.log(m.f32.shellJP(0.5, 1.5));
  ```

  ```text
  0.29694217160182296
  0.29694217443466187
  ```
- **Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### `shellJNtu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

- **Call:** `m.f64.shellJNtu1(p, r)` (double precision) or `m.f32.shellJNtu1(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | requested P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. ntu1, no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellJNtu1(0.3, 0.8));
  console.log(m.f32.shellJNtu1(0.3, 0.8));
  ```

  ```text
  0.4202603584572408
  0.42026039958000183
  ```
- **Method:** Bracketed root search on the increasing relation of shell_j_p.

### `shellJCorrectionFactor`

- **In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

- **Call:** `m.f64.shellJCorrectionFactor(p, r)` (double precision) or `m.f32.shellJCorrectionFactor(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. F, no unit, in (0, 1].
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellJCorrectionFactor(0.3, 0.8));
  console.log(m.f32.shellJCorrectionFactor(0.3, 0.8));
  ```

  ```text
  0.9784184563453107
  0.9784183502197266
  ```
- **Method:** Counterflow ntu1 divided by the J ntu1.

### `shellXP`

- **In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

- **Call:** `m.f64.shellXP(ntu1, r)` (double precision) or `m.f32.shellXP(ntu1, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `number` | no unit | UA / Cs | finite, at least 0 |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. P, no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellXP(0.5, 1.5));
  console.log(m.f32.shellXP(0.5, 1.5));
  ```

  ```text
  0.29845460900798937
  0.298454612493515
  ```
- **Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### `shellXNtu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

- **Call:** `m.f64.shellXNtu1(p, r)` (double precision) or `m.f32.shellXNtu1(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | requested P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. ntu1, no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellXNtu1(0.3, 0.8));
  console.log(m.f32.shellXNtu1(0.3, 0.8));
  ```

  ```text
  0.4191245830920572
  0.4191246032714844
  ```
- **Method:** crossflow_unmixed_ntu with the same conversion.

### `shellXCorrectionFactor`

- **In plain words:** Gives the correction factor of a TEMA X shell.

- **Call:** `m.f64.shellXCorrectionFactor(p, r)` (double precision) or `m.f32.shellXCorrectionFactor(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. F, no unit, in (0, 1].
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellXCorrectionFactor(0.3, 0.8));
  console.log(m.f32.shellXCorrectionFactor(0.3, 0.8));
  ```

  ```text
  0.9810698483761949
  0.981069803237915
  ```
- **Method:** Counterflow ntu1 divided by the X ntu1.

### `shellJ2P`

- **In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

- **Call:** `m.f64.shellJ2P(ntu1, r)` (double precision) or `m.f32.shellJ2P(ntu1, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `number` | no unit | UA / Cs | finite, in [0, 50], with ntu1 (1 + r) at most 60 |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. P, no unit. P rises with ntu1 to a peak, then falls.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellJ2P(0.5, 1.5));
  console.log(m.f32.shellJ2P(0.5, 1.5));
  ```

  ```text
  0.29548064156143383
  0.29548072814941406
  ```
- **Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### `shellJ2Ntu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

- **Call:** `m.f64.shellJ2Ntu1(p, r)` (double precision) or `m.f32.shellJ2Ntu1(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | requested P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. ntu1, no unit.
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellJ2Ntu1(0.3, 0.8));
  console.log(m.f32.shellJ2Ntu1(0.3, 0.8));
  ```

  ```text
  0.4208778900715341
  0.42087793350219727
  ```
- **Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### `shellJ2CorrectionFactor`

- **In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

- **Call:** `m.f64.shellJ2CorrectionFactor(p, r)` (double precision) or `m.f32.shellJ2CorrectionFactor(p, r)` (single precision)
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `number` | no unit | P | finite in [0, 1] |
  | `r` | `number` | no unit | Cs / Ct | finite, at least 0 |

- **Result:** `number`. F, no unit, in (0, 1].
- **Errors:** The function throws `HtHxError`. Its `code` is one of:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `input` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
- **Example:** the first line is double precision, the second line is single precision.

  ```js
  console.log(m.f64.shellJ2CorrectionFactor(0.3, 0.8));
  console.log(m.f32.shellJ2CorrectionFactor(0.3, 0.8));
  ```

  ```text
  0.97698287528236
  0.9769827723503113
  ```
- **Method:** Counterflow ntu1 divided by the J two-pass ntu1.

## Errors

An error of the calculation throws `HtHxError`, which extends `Error`.
It has these members:

- `status`: the numeric code.
- `code`: the status name, in lower case, for example `invalid_input`.
- `input`: the name of the argument in error. It is empty when no argument is named.
- `reason`: the text of the cause.

| Status | `STATUS` name | `code` | Meaning |
|---|---|---|---|
| 0 | `OK` | `ok` | Success (never thrown) |
| 1 | `INVALID_INPUT` | `invalid_input` | An input is outside its limits |
| 2 | `NO_VALUE` | `no_value` | No finite result exists |
| 3 | `NO_CONVERGENCE` | `no_convergence` | The solver did not converge |
| 4 | `NULL_POINTER` | `null_pointer` | An output pointer is null (the wrapper does not give this) |
| 5 | `PANIC` | `panic` | An internal fault |
| 6 | `UNKNOWN_ERROR` | `unknown_error` | An error that the library does not know |
| 100 | `BAD_CALL` | `bad_call` | An unknown function name in `call`; the module is not called |

`STATUS` is a frozen object of these numbers. An argument position adds to the status: 256 times (position + 1) for a named argument. Invalid input at the first argument has status 257.
A fault inside the module traps as a `WebAssembly.RuntimeError`. It is not an `HtHxError`.

## Number types

- All JavaScript numbers are double precision (f64, 64-bit floating point). Every function result is a JavaScript `number`.
- The members of `f32` round each input to single precision (f32, 32-bit) before the call. They widen each f32 result to a `number`. The result has about 7 decimal digits.
- Whole-number arguments (arrangement, shell passes, units) must be whole numbers in the range 0 to 4,294,967,295 (u32).
- A call has a limit of 16,777,216 argument values.
- TypeScript: the file `ht-hx.d.ts` types every member. The types `Peak`, `PR`, `Temperatures` and `Rating` describe the object results. `Module` and `Precision` describe the loaded module.

## Accuracy

The package does not calculate a formula again in JavaScript. It calls the compiled Rust core, so equal inputs give the same bits as the Rust and C libraries.
The package test replays every comparison row of the test data through the package and checks each result bit for bit against the native library.
The library was compared with reference values: mpmath at 70 digits, and numpy and scipy in float64. The validation report has an entry for each function that has reference rows, for f64 and for f32 where the reference rows cover both. A function with no reference rows is not in it.
The largest error in the report is 16.5 times the machine epsilon multiplied by the row scale. This is not a relative error in percent.
These numbers come from stored comparison rows. They are not a universal accuracy bound. No comparison with printed tables or with an independent heat-exchanger package was made.
The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has the full list.

## Uncertain inputs

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

Every function above also takes a number with an uncertainty, under the same name. Write the argument as `{ value, stdDev }`. You can mix such records with plain numbers in one call. A plain number is exact.

```js
const plain = m.f64.counterflowEffectiveness(2, 0.5);
const r = m.f64.counterflowEffectiveness({ value: 2, stdDev: 0.01 }, 0.5);
console.log(plain);
console.log(r.value, r.stdDev, r.gradient.join(' '));
```

```text
0.7746003264394359
0.7746003264394359 0.001381023432008865 0.1381023432008865 -0.20322005136483545
```

The first call is the plain call. The second call has the same `value`, bit for bit, and adds `stdDev`, the `gradient` (one slope per real input, in argument order) and a `warnings` array.
A function with more than one result, such as `rate`, gives one such object for each field, and `unavailable` and `warnings` for the whole call.

Plain calls do not change: the same arguments give the same return type, the same bits and the same error messages as before.

**Independence.** The inputs count as independent. The `stdDev` of the result is the root of the sum of the squares of `gradient[i] * stdDev[i]`. If the inputs are linked, give the correlation matrix of the real inputs in argument order as a last argument, `{ correlation: [[1, 1], [1, 1]] }`:

```js
const linked = { correlation: [[1, 1], [1, 1]] };
const a = { value: 0.5, stdDev: 0.01 };
const free = m.f64.counterflowNtu(a, a);
const tied = m.f64.counterflowNtu(a, a, linked);
console.log(free.value, free.stdDev);
console.log(tied.value, tied.stdDev);
```

```text
0.8109302162163288 0.02682230228378202
0.8109302162163288 0.02955193765765991
```

You can also use the gradient yourself. For linked inputs with covariance `c[i][j]`, the variance of the result is the sum over i and j of `gradient[i] * gradient[j] * c[i][j]`. Use this when the link is a model of your own, for example one shared offset in two temperatures.

**Limits.** If an input is within 2 standard deviations of its range limit, the result is complete, `warnings` has `{ kind: 'near_limit', input }` with the name of the input, and `console.warn` is called. At a seam of a function, where the formula changes, a small step gives a corner: `stdDev` is `u + s`, the gradient is scaled by `(u + s) / u`, and the `near_limit` warning is given. A large step gives a jump: that output is `null` and `unavailable` maps its name to the reason. If no output is left, the call throws.

An input with a negative, infinite or NaN `stdDev` throws an error that names `std_dev`. An `Uncertain` object of the RiceMath uncertain library throws an error: pass `{ value, stdDev }` instead. Whole-number arguments (`arrangement`, `shell_passes`, `units`) are exact and cannot be records.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

### JavaScript and TypeScript 0.1.1, 2026-12-12

- Install `@ricemath/ht-hx` from npm.
- Call the heat-exchanger calculations from JavaScript or TypeScript through WebAssembly.
- Use double-precision or single-precision numbers for the calculations.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

## Technical notes

- Every number comes from the packaged `.wasm` file. The JavaScript wrapper (`wasm/js/ht-hx.js`) computes nothing. It has no import and no network call.
- The wrapper finds a function number by its name in `functionNames`. A table in the module gives each member, function name and argument names.
- Use one module instance for each thread. Finish reading one result before you make another call.
- To build the module from a checkout: `rustup target add wasm32-unknown-unknown`, then `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-ht-hx-wasm`. The output is `target/wasm32-unknown-unknown/release/ricemath_ht_hx_wasm.wasm`.
- The full description of the module and the wrapper is in [docs/wasm.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/wasm.md).
- Licence: MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
