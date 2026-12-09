# @ricemath/ht-hx

This package calculates heat exchanger effectiveness, NTU, log mean temperature difference, correction factors, rating and sizing.
Every number comes from the packaged `.wasm` file. The JavaScript wrapper computes nothing.

## Install

```sh
npm install @ricemath/ht-hx
```

Use Node 22 or later. The package is an ES module only. It has no dependencies.

## Example (Node)

```js
import { HtHxError, load } from '@ricemath/ht-hx';

const m = await load();
console.log(m.f64.counterflowEffectiveness(2, 0.5)); // 0.7746003264394359
console.log(m.f64.counterflowLmtd(150, 100, 40, 90)); // 60
try {
  m.f64.counterflowEffectiveness(-1, 0.5);
} catch (e) {
  if (!(e instanceof HtHxError)) throw e;
  console.log(e.code, e.input); // invalid_input ntu
}
```

## Example (browser)

`load()` with no argument finds the file `ht-hx.wasm` next to `ht-hx.js`. In Node it uses `readFile`. In a browser it uses `fetch`.
A bundler can move the `.wasm` file. Then you give `load` the bytes or a compiled `WebAssembly.Module`:

```js
import { load } from '@ricemath/ht-hx';

const bytes = await (await fetch('/assets/ht-hx.wasm')).arrayBuffer();
const m = await load(bytes);
```

## Functions

`load()` returns a promise of an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
Each of `f64` and `f32` has one camelCase member for each function. It also has `call(name, args)`, which calls a function by its name.
The arguments are positional numbers. An arrangement is a code from 0 to 6. Shell passes and units are whole numbers.

| Group | Members | Result |
|---|---|---|
| Crossflow mixed | `crossflowCmaxMixedEffectiveness`, `crossflowCminMixedEffectiveness`, `crossflowBothMixedEffectiveness`, `crossflowCmaxMixedNtu`, `crossflowCminMixedNtu`, `crossflowBothMixedNtu` | number |
| Crossflow mixed peak | `crossflowBothMixedPeak` | `{ntu, effectiveness}` |
| Crossflow unmixed | `crossflowUnmixedEffectiveness`, `crossflowUnmixedEffectivenessApprox`, `crossflowUnmixedNtu` | number |
| Counterflow, parallel flow, phase change | `counterflowEffectiveness`, `parallelFlowEffectiveness`, `phaseChangeEffectiveness`, `counterflowNtu`, `parallelFlowNtu`, `phaseChangeNtu` | number |
| Shell and tube | `shellTubeEffectiveness`, `shellTubeNtu`, `shellTubeCorrectionFactor`, `shellTubeMaxP` | number |
| Series units | `seriesCounterflowEffectiveness`, `seriesCounterflowUnitEffectiveness`, `seriesParallelEffectiveness`, `seriesParallelUnitEffectiveness` | number |
| Temperature difference | `logMeanTemperatureDifference`, `counterflowLmtd`, `parallelFlowLmtd`, `meanTemperatureDifference`, `uaFromTemperatures`, `correctionFactor` | number |
| P and R | `pAndR` | `{p, r}` |
| Temperatures along the exchanger | `counterflowTemperaturesAt`, `parallelFlowTemperaturesAt` | `{hot, cold}` |
| Any arrangement | `effectiveness`, `ntu`, `sizeUa` | number |
| Rating | `rate` | `{duty, t_hot_out, t_cold_out}` |

`STATUS` is a frozen object of the status codes.

## Errors

An error of the calculation throws `HtHxError`, which extends `Error`.
It has `status` (the numeric code), `code` (the status name), `input` (the name of the argument in error) and `reason` (the text).

| Status | Name |
|---|---|
| 0 | `OK` |
| 1 | `INVALID_INPUT` |
| 2 | `NO_VALUE` |
| 3 | `NO_CONVERGENCE` |
| 4 | `NULL_POINTER` |
| 5 | `PANIC` |
| 6 | `UNKNOWN_ERROR` |
| 100 | `BAD_CALL` |

An argument position adds to the code: invalid input at the first argument has status 257.
An unknown name in `call` throws status 100 and makes no call.
A panic traps as a `WebAssembly.RuntimeError`. It is not an `HtHxError`.

## Numbers and accuracy

All JavaScript numbers are f64. The members of `f32` round each float input to f32 before the call. They widen each f32 result to f64.
Integer arguments must be whole numbers in the u32 range. A call has a limit of 16,777,216 argument values.
Use one instance for each thread. Finish reading one call before you make another.
The accuracy facts and the fixture replay are in the document linked below. Fixture checks are not a universal accuracy bound.

## Documentation

The full API is in https://github.com/ricemath/ricemath-ht-hx/blob/HEAD/docs/wasm.md

## Licence

MIT OR Apache-2.0, at your option: see `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`.
