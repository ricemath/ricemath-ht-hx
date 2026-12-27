# ricemath.hthx, for MATLAB and Octave

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

`ricemath.hthx` is the MATLAB and Octave package of the `ricemath-ht-hx` library.

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
For example, you can find how much cold water warms as hot water flows past it in separate pipes.
You supply the flow conditions and the ability of the device to pass heat.
The library gives numbers that your program can use.

The package calls the C library through one MEX file (a compiled MATLAB and Octave extension). No formulas live in MATLAB.

## Install

The package is in this repository. It is in no package registry, and there is no File Exchange upload. Build it from a checkout.

- Supported: Octave 8.0.0 or later, and MATLAB with a configured C compiler (`mex -setup C`).
- Platform: the commands below are for Linux. Other platforms need their own Rust library file name and linker flags.
- Import line: none. Call the package name in full, for example `ricemath.hthx.counterflow_effectiveness(2, 0.5)`.

Install Octave >= 8.0.0, development tools (`mkoctfile`), Rust/Cargo, a C compiler and Python 3. Run these Linux build commands from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ht-hx-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_hthx_mex.mex
```

In Octave, from the root, add the checkout paths and call a function or build a package:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
addpath('matlab/pkg');
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(pwd(), 'target', 'matlab', 'ricemath_hthx_mex.mex'));
pkg('install', '-local', archive);
rmpath('matlab/src', 'matlab/generated', 'target/matlab');
clear ricemath_hthx_mex ricemath_hthx_call;
pkg('load', 'ricemath-hthx');
ricemath.hthx.counterflow_effectiveness(2, 0.5)
```

`build_pkg` uses Python 3 for INDEX (`tools/matlab/gen_mex.py --list`). Output must be outside the checkout; staging is cleaned on success or failure. Both licences are included, with MIT also in `COPYING`. For isolation, set `pkg('prefix', install_dir, arch_dir)` and `pkg('local_list', list_file)` to temporary locations before installing. Unload with `pkg('unload', 'ricemath-hthx')`; remove with `pkg('uninstall', '-local', 'ricemath-hthx')`.

Build the release C static library and create `target/matlab` as above. Configure MATLAB's C compiler (`mex -setup C`), then run this Linux example from the repository root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_ht_hx_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_hthx_mex');
```

Add the checkout paths as above. Other platforms need their native Rust library filename and linker flags. The native build and `checkcode` are not tested with MATLAB for this library; run them yourself. MATLAB uses source directories and MEX; `pkg` installation applies only to Octave.

### What differs between MATLAB and Octave

- MATLAB uses the source folders and the MEX file on its path. Octave can also install a package with `pkg`.
- The Octave package holds a prebuilt MEX that fits one platform and one Octave version.
- The Octave build is tested. The MATLAB build is a check that you can run, because it needs a MATLAB licence.
- Both programs give the same results and the same error identifiers.

## Quick start

After setting the paths above, run `eval(fileread('matlab/examples/example.m'))` from the root. The [script](../matlab/examples/example.m) makes five typical calls across modules and handles one error; tests compare its bytes and every output line.

```matlab
% EXAMPLE Typical heat-exchanger calls; consistent temperatures and capacity rates.
% Copyright (c) 2026 Kevin J. Rice
fprintf('counterflow effectiveness: %.12g\n', ...
        ricemath.hthx.counterflow_effectiveness(2, 0.5));
fprintf('shell tube effectiveness: %.12g\n', ...
        ricemath.hthx.shell_tube_effectiveness(2, 0.5, 2));
fprintf('crossflow unmixed effectiveness: %.12g\n', ...
        ricemath.hthx.crossflow_unmixed_effectiveness(2, 0.5));
fprintf('counterflow LMTD: %.12g\n', ricemath.hthx.counterflow_lmtd(100, 80, 20, 40));
rated = ricemath.hthx.rate(0, 0, 100, 20, 2, 3, 4);
fprintf('rating: %.12g %.12g %.12g\n', rated.duty, rated.t_hot_out, rated.t_cold_out);
[result, err] = ricemath_hthx_call('counterflow_effectiveness', -1, 0.5);
assert(isempty(result));
fprintf('error: status=%d kind=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
counterflow effectiveness: 0.774600326439
shell tube effectiveness: 0.752227200588
crossflow unmixed effectiveness: 0.732409252482
counterflow LMTD: 60
rating: 118.368049644 40.815975178 59.456016548
error: status=1 kind=invalid_input field=ntu reason=must be finite and at least 0
```

## Functions

All numbers are plain numbers. Use one temperature scale in a call. Use units that fit each other: for example W for duty and W/K for conductance and heat capacity rates. The library does not convert units.

### Words to know

- **Stream:** one flow of liquid or gas through the exchanger.
- **Inlet and outlet:** the places where a stream enters and leaves the exchanger.
- **Temperature:** a measure of how hot a stream is, for example in degrees Celsius (°C).
- **Temperature difference:** the amount by which two temperatures differ, in kelvins (K) or degrees Celsius.
- **Heat duty:** heat moved per second, for example in watts (W).
- **Heat capacity rate:** heat needed per second to warm a stream by one degree, for example in W/K.
- **Cmin and Cmax:** the smaller and larger heat capacity rates of the two streams.
- **Capacity ratio (Cr):** Cmin divided by Cmax, with no unit.
- **Conductance (UA):** the ability of the whole exchanger to pass heat, for example in W/K.
- **Number of transfer units (NTU):** conductance divided by Cmin, a measure of exchanger size with no unit.
- **Effectiveness:** the actual heat duty divided by the largest possible duty for the inlet conditions.
- **Counterflow:** the two streams move in opposite directions.
- **Parallel flow:** the two streams move in the same direction.
- **Crossflow:** the two streams move across each other's direction.
- **Mixed stream:** a stream that can mix across its width inside the exchanger.
- **Unmixed stream:** a stream kept in separate channels across its width inside the exchanger.
- **Phase change:** a liquid becomes a gas, or a gas becomes a liquid, at a fixed temperature in this model.
- **Shell and tube:** one stream moves inside tubes and the other moves around them inside a casing.
- **Shell pass:** one passage through a casing; this library models equal casings in counterflow series.
- **Tube pass:** one passage through the tubes; each casing here has an even number of tube passes.
- **Series:** several exchanger units connected so each stream passes through them in turn.
- **Log mean temperature difference (LMTD):** a mean of the two end temperature differences that accounts for their change along an exchanger.
- **Correction factor (F):** a number that adjusts counterflow LMTD for another flow arrangement.
- **P:** the temperature change of a chosen stream divided by the difference between the other inlet and its inlet.
- **R:** the temperature change of the other stream divided by that of the chosen stream.
- **Arrangement:** the selected flow direction and mixing pattern.
- **Finite number:** a number that is neither infinity nor NaN, the special value for an undefined number.
- **Natural logarithm and exponential:** inverse number operations based on the mathematical constant e, about 2.718.
- **Solver:** a calculation that tries successive values until it finds the requested answer.

Not in this language: p_and_r_batch, abs, exp, exp_m1, from_f64, is_finite, is_nan, ln, ln_1p, max, min, sqrt, to_f64, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate, correction_factor_u, correction_factor_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.

| Function | Inputs in order | Result | Section |
|---|---|---|---|
| `ricemath.hthx.correction_factor` | `arrangement`, `shell_passes`, `p`, `r` | numeric array | [correction_factor](#correction_factor) |
| `ricemath.hthx.counterflow_effectiveness` | `ntu`, `cr` | numeric array | [counterflow_effectiveness](#counterflow_effectiveness) |
| `ricemath.hthx.counterflow_lmtd` | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` | numeric array | [counterflow_lmtd](#counterflow_lmtd) |
| `ricemath.hthx.counterflow_ntu` | `effectiveness`, `cr` | numeric array | [counterflow_ntu](#counterflow_ntu) |
| `ricemath.hthx.counterflow_temperatures_at` | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` | pair: hot, cold | [counterflow_temperatures_at](#counterflow_temperatures_at) |
| `ricemath.hthx.crossflow_both_mixed_effectiveness` | `ntu`, `cr` | numeric array | [crossflow_both_mixed_effectiveness](#crossflow_both_mixed_effectiveness) |
| `ricemath.hthx.crossflow_both_mixed_ntu` | `effectiveness`, `cr` | numeric array | [crossflow_both_mixed_ntu](#crossflow_both_mixed_ntu) |
| `ricemath.hthx.crossflow_both_mixed_peak` | `cr` | struct: `ntu`, `effectiveness` | [crossflow_both_mixed_peak](#crossflow_both_mixed_peak) |
| `ricemath.hthx.crossflow_cmax_mixed_effectiveness` | `ntu`, `cr` | numeric array | [crossflow_cmax_mixed_effectiveness](#crossflow_cmax_mixed_effectiveness) |
| `ricemath.hthx.crossflow_cmax_mixed_ntu` | `effectiveness`, `cr` | numeric array | [crossflow_cmax_mixed_ntu](#crossflow_cmax_mixed_ntu) |
| `ricemath.hthx.crossflow_cmin_mixed_effectiveness` | `ntu`, `cr` | numeric array | [crossflow_cmin_mixed_effectiveness](#crossflow_cmin_mixed_effectiveness) |
| `ricemath.hthx.crossflow_cmin_mixed_ntu` | `effectiveness`, `cr` | numeric array | [crossflow_cmin_mixed_ntu](#crossflow_cmin_mixed_ntu) |
| `ricemath.hthx.crossflow_unmixed_effectiveness` | `ntu`, `cr` | numeric array | [crossflow_unmixed_effectiveness](#crossflow_unmixed_effectiveness) |
| `ricemath.hthx.crossflow_unmixed_effectiveness_approx` | `ntu`, `cr` | numeric array | [crossflow_unmixed_effectiveness_approx](#crossflow_unmixed_effectiveness_approx) |
| `ricemath.hthx.crossflow_unmixed_ntu` | `effectiveness`, `cr` | numeric array | [crossflow_unmixed_ntu](#crossflow_unmixed_ntu) |
| `ricemath.hthx.effectiveness` | `arrangement`, `shell_passes`, `ntu`, `cr` | numeric array | [effectiveness](#effectiveness) |
| `ricemath.hthx.log_mean_temperature_difference` | `dt_a`, `dt_b` | numeric array | [log_mean_temperature_difference](#log_mean_temperature_difference) |
| `ricemath.hthx.mean_temperature_difference` | `arrangement`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` | numeric array | [mean_temperature_difference](#mean_temperature_difference) |
| `ricemath.hthx.ntu` | `arrangement`, `shell_passes`, `effectiveness`, `cr` | numeric array | [ntu](#ntu) |
| `ricemath.hthx.p_and_r` | `t_in`, `t_out`, `t_other_in`, `t_other_out` | pair: P, R | [p_and_r](#p_and_r) |
| `ricemath.hthx.parallel_flow_effectiveness` | `ntu`, `cr` | numeric array | [parallel_flow_effectiveness](#parallel_flow_effectiveness) |
| `ricemath.hthx.parallel_flow_lmtd` | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` | numeric array | [parallel_flow_lmtd](#parallel_flow_lmtd) |
| `ricemath.hthx.parallel_flow_ntu` | `effectiveness`, `cr` | numeric array | [parallel_flow_ntu](#parallel_flow_ntu) |
| `ricemath.hthx.parallel_flow_temperatures_at` | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` | pair: hot, cold | [parallel_flow_temperatures_at](#parallel_flow_temperatures_at) |
| `ricemath.hthx.phase_change_effectiveness` | `ntu` | numeric array | [phase_change_effectiveness](#phase_change_effectiveness) |
| `ricemath.hthx.phase_change_ntu` | `effectiveness` | numeric array | [phase_change_ntu](#phase_change_ntu) |
| `ricemath.hthx.rate` | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua` | struct: `duty`, `t_hot_out`, `t_cold_out` | [rate](#rate) |
| `ricemath.hthx.series_counterflow_effectiveness` | `unit_effectiveness`, `cr`, `units` | numeric array | [series_counterflow_effectiveness](#series_counterflow_effectiveness) |
| `ricemath.hthx.series_counterflow_unit_effectiveness` | `effectiveness`, `cr`, `units` | numeric array | [series_counterflow_unit_effectiveness](#series_counterflow_unit_effectiveness) |
| `ricemath.hthx.series_parallel_effectiveness` | `unit_effectiveness`, `cr`, `units` | numeric array | [series_parallel_effectiveness](#series_parallel_effectiveness) |
| `ricemath.hthx.series_parallel_unit_effectiveness` | `effectiveness`, `cr`, `units` | numeric array | [series_parallel_unit_effectiveness](#series_parallel_unit_effectiveness) |
| `ricemath.hthx.shell_tube_correction_factor` | `p`, `r`, `shell_passes` | numeric array | [shell_tube_correction_factor](#shell_tube_correction_factor) |
| `ricemath.hthx.shell_tube_effectiveness` | `ntu`, `cr`, `shell_passes` | numeric array | [shell_tube_effectiveness](#shell_tube_effectiveness) |
| `ricemath.hthx.shell_tube_max_p` | `r`, `shell_passes` | numeric array | [shell_tube_max_p](#shell_tube_max_p) |
| `ricemath.hthx.shell_tube_ntu` | `effectiveness`, `cr`, `shell_passes` | numeric array | [shell_tube_ntu](#shell_tube_ntu) |
| `ricemath.hthx.size_ua` | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `duty` | numeric array | [size_ua](#size_ua) |
| `ricemath.hthx.ua_from_temperatures` | `arrangement`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out`, `duty` | numeric array | [ua_from_temperatures](#ua_from_temperatures) |
| `ricemath.hthx.version` | none | version character string | [version](#version) |

Arrangement codes: 0 counterflow, 1 parallel flow, 2 shell-and-tube, 3 crossflow both unmixed, 4 crossflow Cmax mixed, 5 crossflow Cmin mixed, 6 crossflow both mixed. `shell_passes` is a whole number from 1 to 4294967295 for code 2, and 0 for the other codes.

### `correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:** `result = ricemath.hthx.correction_factor(arrangement, shell_passes, p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | whole-number array (exact codes or counts) | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | whole-number array (exact codes or counts) | none |  | see meaning |
| `p` | real numeric array (`double` or `single`) | no unit | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | ratio R of the stream temperature changes | finite and at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Correction factor F, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('correction_factor', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.correction_factor(2, 1, 0.3, 0.5));
```

Printed result:

```text
0.987281200315
```

- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### `counterflow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:** `result = ricemath.hthx.counterflow_effectiveness(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('counterflow_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.counterflow_effectiveness(2, 0.5));
```

Printed result:

```text
0.774600326439
```

- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `counterflow_lmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

- **Call:** `result = ricemath.hthx.counterflow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | real numeric array (`double` or `single`) | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | real numeric array (`double` or `single`) | same temperature unit | cold outlet temperature | any finite value |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** LMTD in K or °C difference. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('counterflow_lmtd', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.counterflow_lmtd(100, 80, 20, 40));
```

Printed result:

```text
60
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `counterflow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:** `result = ricemath.hthx.counterflow_ntu(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('counterflow_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.counterflow_ntu(0.6, 0.5));
```

Printed result:

```text
1.11923157587
```

- **Method:** Uses the inverse counterflow relation with a logarithm.

### `counterflow_temperatures_at`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

- **Call:** `out = ricemath.hthx.counterflow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | real numeric array (`double` or `single`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | real numeric array (`double` or `single`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | real numeric array (`double` or `single`) | W/K | exchanger conductance | finite and at least 0 |
| `z` | real numeric array (`double` or `single`) | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. Class: `double` (or `single`). Shape: pair: hot, cold.
- **Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('counterflow_temperatures_at', ...)`.
- **Example:**

```matlab
out = ricemath.hthx.counterflow_temperatures_at(100, 20, 2, 3, 4, 0.5);
fprintf('%.12g %.12g\n', out(1), out(2));
```

Printed result:

```text
65.5211504402 36.4701168414
```

- **Method:** Uses the rating result and the temperature profile for counterflow.

### `crossflow_both_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:** `result = ricemath.hthx.crossflow_both_mixed_effectiveness(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_both_mixed_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_both_mixed_effectiveness(2, 0.5));
```

Printed result:

```text
0.690843424923
```

- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### `crossflow_both_mixed_ntu`

- **In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:** `result = ricemath.hthx.crossflow_both_mixed_ntu(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_both_mixed_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_both_mixed_ntu(0.5, 0.5));
```

Printed result:

```text
0.861161406281
```

- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `crossflow_both_mixed_peak`

- **In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:** `out = ricemath.hthx.crossflow_both_mixed_peak(cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. Class: `double` (or `single`). Shape: struct: `ntu`, `effectiveness`.
- **Errors:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_both_mixed_peak', ...)`.
- **Example:**

```matlab
r = ricemath.hthx.crossflow_both_mixed_peak(0.5);
fprintf('%.12g %.12g\n', r.ntu, r.effectiveness);
```

Printed result:

```text
4.10276484854 0.742485524064
```

- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `crossflow_cmax_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `result = ricemath.hthx.crossflow_cmax_mixed_effectiveness(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_cmax_mixed_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_cmax_mixed_effectiveness(2, 0.5));
```

Printed result:

```text
0.70201271528
```

- **Method:** Uses the Cmax-mixed exponential relation.

### `crossflow_cmax_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `result = ricemath.hthx.crossflow_cmax_mixed_ntu(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_cmax_mixed_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_cmax_mixed_ntu(0.6, 0.5));
```

Printed result:

```text
1.24949292848
```

- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `crossflow_cmin_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `result = ricemath.hthx.crossflow_cmin_mixed_effectiveness(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_cmin_mixed_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_cmin_mixed_effectiveness(2, 0.5));
```

Printed result:

```text
0.717546436149
```

- **Method:** Uses the Cmin-mixed exponential relation.

### `crossflow_cmin_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `result = ricemath.hthx.crossflow_cmin_mixed_ntu(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_cmin_mixed_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_cmin_mixed_ntu(0.6, 0.5));
```

Printed result:

```text
1.2255150327
```

- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `crossflow_unmixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:** `result = ricemath.hthx.crossflow_unmixed_effectiveness(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite in [0, 1000000] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_unmixed_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_unmixed_effectiveness(2, 0.5));
```

Printed result:

```text
0.732409252482
```

- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `crossflow_unmixed_effectiveness_approx`

- **In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:** `result = ricemath.hthx.crossflow_unmixed_effectiveness_approx(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_unmixed_effectiveness_approx', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_unmixed_effectiveness_approx(2, 0.5));
```

Printed result:

```text
0.738758462542
```

- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `crossflow_unmixed_ntu`

- **In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:** `result = ricemath.hthx.crossflow_unmixed_ntu(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('crossflow_unmixed_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_unmixed_ntu(0.6, 0.5));
```

Printed result:

```text
1.20487786038
```

- **Method:** Solves the exact forward series for NTU within its input limit.

### `effectiveness`

- **In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:** `result = ricemath.hthx.effectiveness(arrangement, shell_passes, ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | whole-number array (exact codes or counts) | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | whole-number array (exact codes or counts) | none |  | see meaning |
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.effectiveness(0, 0, 2, 0.5));
```

Printed result:

```text
0.774600326439
```

- **Method:** Calls the effectiveness function for the selected arrangement.

### `log_mean_temperature_difference`

- **In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:** `result = ricemath.hthx.log_mean_temperature_difference(dt_a, dt_b)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dt_a` | real numeric array (`double` or `single`) | K or °C difference | first end difference | finite and greater than 0 |
| `dt_b` | real numeric array (`double` or `single`) | same difference unit | second end difference | finite and greater than 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** The log mean temperature difference, in the input difference unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('log_mean_temperature_difference', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.log_mean_temperature_difference(60, 40));
```

Printed result:

```text
49.3260692475
```

- **Method:** Uses a logarithmic mean with a separate form for equal differences.

### `mean_temperature_difference`

- **In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

- **Call:** `result = ricemath.hthx.mean_temperature_difference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | whole-number array (exact codes or counts) | none |  | see meaning |
| `shell_passes` | whole-number array (exact codes or counts) | none |  | see meaning |
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | real numeric array (`double` or `single`) | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | real numeric array (`double` or `single`) | same temperature unit | cold outlet temperature | any finite value |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** The corrected mean temperature difference in K or °C difference. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('mean_temperature_difference', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.mean_temperature_difference(0, 0, 100, 80, 20, 40));
```

Printed result:

```text
60
```

- **Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### `ntu`

- **In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:** `result = ricemath.hthx.ntu(arrangement, shell_passes, effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | whole-number array (exact codes or counts) | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | whole-number array (exact codes or counts) | none |  | see meaning |
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.ntu(0, 0, 0.6, 0.5));
```

Printed result:

```text
1.11923157587
```

- **Method:** Calls the inverse function for the selected arrangement.

### `p_and_r`

- **In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

- **Call:** `out = ricemath.hthx.p_and_r(t_in, t_out, t_other_in, t_other_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_in` | real numeric array (`double` or `single`) | °C or K | chosen stream inlet | any finite value |
| `t_out` | real numeric array (`double` or `single`) | same temperature unit | chosen stream outlet | any finite value |
| `t_other_in` | real numeric array (`double` or `single`) | same temperature unit | other stream inlet | any finite value |
| `t_other_out` | real numeric array (`double` or `single`) | same temperature unit | other stream outlet | any finite value |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** A pair `[p, r]`, with no unit. Class: `double` (or `single`). Shape: pair: P, R.
- **Errors:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('p_and_r', ...)`.
- **Example:**

```matlab
out = ricemath.hthx.p_and_r(100, 80, 20, 40);
fprintf('%.12g %.12g\n', out(1), out(2));
```

Printed result:

```text
0.25 1
```

- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `parallel_flow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:** `result = ricemath.hthx.parallel_flow_effectiveness(ntu, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('parallel_flow_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.parallel_flow_effectiveness(2, 0.5));
```

Printed result:

```text
0.633475287755
```

- **Method:** Uses the parallel-flow exponential relation.

### `parallel_flow_lmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

- **Call:** `result = ricemath.hthx.parallel_flow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | real numeric array (`double` or `single`) | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | real numeric array (`double` or `single`) | same temperature unit | cold outlet temperature | any finite value |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** LMTD in K or °C difference. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('parallel_flow_lmtd', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.parallel_flow_lmtd(100, 80, 20, 40));
```

Printed result:

```text
57.7078016356
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `parallel_flow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:** `result = ricemath.hthx.parallel_flow_ntu(effectiveness, cr)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('parallel_flow_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.parallel_flow_ntu(0.6, 0.5));
```

Printed result:

```text
1.53505672866
```

- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `parallel_flow_temperatures_at`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

- **Call:** `out = ricemath.hthx.parallel_flow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | real numeric array (`double` or `single`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | real numeric array (`double` or `single`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | real numeric array (`double` or `single`) | W/K | exchanger conductance | finite and at least 0 |
| `z` | real numeric array (`double` or `single`) | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** A pair `[hot_temperature, cold_temperature]` in the input temperature unit. Class: `double` (or `single`). Shape: pair: hot, cold.
- **Errors:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('parallel_flow_temperatures_at', ...)`.
- **Example:**

```matlab
out = ricemath.hthx.parallel_flow_temperatures_at(100, 20, 2, 3, 4, 0.5);
fprintf('%.12g %.12g\n', out(1), out(2));
```

Printed result:

```text
61.0660289362 45.9559807092
```

- **Method:** Uses the rating result and the temperature profile for parallel flow.

### `phase_change_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:** `result = ricemath.hthx.phase_change_effectiveness(ntu)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('phase_change_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.phase_change_effectiveness(2));
```

Printed result:

```text
0.864664716763
```

- **Method:** Uses the zero-capacity-ratio exponential relation.

### `phase_change_ntu`

- **In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:** `result = ricemath.hthx.phase_change_ntu(effectiveness)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('phase_change_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.phase_change_ntu(0.6));
```

Printed result:

```text
0.916290731874
```

- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `rate`

- **In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

- **Call:** `out = ricemath.hthx.rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | whole-number array (exact codes or counts) | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | whole-number array (exact codes or counts) | none |  | see meaning |
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | real numeric array (`double` or `single`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | real numeric array (`double` or `single`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | real numeric array (`double` or `single`) | W/K | exchanger conductance | finite and at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. Class: `double` (or `single`). Shape: struct: `duty`, `t_hot_out`, `t_cold_out`.
- **Errors:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('rate', ...)`.
- **Example:**

```matlab
r = ricemath.hthx.rate(0, 0, 100, 20, 2, 3, 4);
fprintf('%.12g %.12g %.12g\n', r.duty, r.t_hot_out, r.t_cold_out);
```

Printed result:

```text
118.368049644 40.815975178 59.456016548
```

- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `series_counterflow_effectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

- **Call:** `result = ricemath.hthx.series_counterflow_effectiveness(unit_effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | real numeric array (`double` or `single`) | no unit | one-unit effectiveness | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | whole-number array (exact codes or counts) | count, no unit | number of equal units | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness of the group, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('series_counterflow_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.series_counterflow_effectiveness(0.5, 0.5, 3));
```

Printed result:

```text
0.826086956522
```

- **Method:** Uses the counterflow series combination.

### `series_counterflow_unit_effectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

- **Call:** `result = ricemath.hthx.series_counterflow_unit_effectiveness(effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | whole-group effectiveness | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | whole-number array (exact codes or counts) | count, no unit | number of equal units | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness of one unit, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('series_counterflow_unit_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.series_counterflow_unit_effectiveness(0.6, 0.5, 3));
```

Printed result:

```text
0.290851692482
```

- **Method:** Uses the counterflow series combination in reverse.

### `series_parallel_effectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

- **Call:** `result = ricemath.hthx.series_parallel_effectiveness(unit_effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | real numeric array (`double` or `single`) | no unit | one-unit effectiveness | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | whole-number array (exact codes or counts) | count, no unit | number of equal units | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness of the group, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('series_parallel_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.series_parallel_effectiveness(0.5, 0.5, 3));
```

Printed result:

```text
0.65625
```

- **Method:** Uses the parallel series combination.

### `series_parallel_unit_effectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

- **Call:** `result = ricemath.hthx.series_parallel_unit_effectiveness(effectiveness, cr, units)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | whole-group effectiveness | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | whole-number array (exact codes or counts) | count, no unit | number of equal units | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness of one unit, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('series_parallel_unit_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.series_parallel_unit_effectiveness(0.6, 0.5, 3));
```

Printed result:

```text
0.357227411092
```

- **Method:** Uses the parallel series combination in reverse.

### `crossflow_both_mixed_correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

- **Call:** `result = ricemath.hthx.crossflow_both_mixed_correction_factor(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | ratio R of the stream temperature changes | finite and at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Correction factor F, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** `p` or `r` is outside its range (`InvalidInput`), or the requested heat share is at or above 1 or above the peak of this arrangement (`NoValue`). P = 0 gives 1. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.crossflow_both_mixed_correction_factor(0.36034949476521505, 1.0));
```

Printed result:

```text
0.94431581977
```

- **Method:** The ratio of the counterflow NTU to the rising-branch both-mixed NTU at the same heat share and capacity ratio.

### `shell_f_p`

- **In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

- **Call:** `result = ricemath.hthx.shell_f_p(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | real numeric array (`double` or `single`) | no unit | UA / Cs, shell-side heat capacity rate | finite, at least 0 |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 (may exceed 1) |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** P, no unit, in [0, min(1, 1/r)]. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_f_p(0.5, 1.5));
```

Printed result:

```text
0.306710284394
```

- **Method:** Counterflow relation at ntu1 and r.

### `shell_f_ntu1`

- **In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

- **Call:** `result = ricemath.hthx.shell_f_ntu1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | requested P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** ntu1, no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_f_ntu1(0.009876522887821456, 1.5));
```

Printed result:

```text
0.01
```

- **Method:** Inverse counterflow relation.

### `shell_f_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

- **Call:** `result = ricemath.hthx.shell_f_correction_factor(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** F, no unit; always 1. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_f_correction_factor(0.38730016321971794, 2));
```

Printed result:

```text
1
```

- **Method:** Checks the range, then returns 1.

### `shell_j_p`

- **In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

- **Call:** `result = ricemath.hthx.shell_j_p(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | real numeric array (`double` or `single`) | no unit | UA / Cs | finite, at least 0 |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_j_p(0.5, 1.5));
```

Printed result:

```text
0.296942171602
```

- **Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### `shell_j_ntu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

- **Call:** `result = ricemath.hthx.shell_j_ntu1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | requested P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** ntu1, no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_j_ntu1(0.009876279715915868, 1.5));
```

Printed result:

```text
0.01
```

- **Method:** Bracketed root search on the increasing relation of shell_j_p.

### `shell_j_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

- **Call:** `result = ricemath.hthx.shell_j_correction_factor(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** F, no unit, in (0, 1]. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_j_correction_factor(0.39346926287831563, 1e-06));
```

Printed result:

```text
0.999999957809
```

- **Method:** Counterflow ntu1 divided by the J ntu1.

### `shell_x_p`

- **In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

- **Call:** `result = ricemath.hthx.shell_x_p(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | real numeric array (`double` or `single`) | no unit | UA / Cs | finite, at least 0 |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** P, no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_x_p(2, 0.25));
```

Printed result:

```text
0.797422306438
```

- **Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### `shell_x_ntu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

- **Call:** `result = ricemath.hthx.shell_x_ntu1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | requested P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** ntu1, no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_x_ntu1(0.3750944292799766, 0.25));
```

Printed result:

```text
0.5
```

- **Method:** crossflow_unmixed_ntu with the same conversion.

### `shell_x_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA X shell.

- **Call:** `result = ricemath.hthx.shell_x_correction_factor(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** F, no unit, in (0, 1]. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_x_correction_factor(0.588011326379337, 0.25));
```

Printed result:

```text
0.970347160206
```

- **Method:** Counterflow ntu1 divided by the X ntu1.

### `shell_j2_p`

- **In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

- **Call:** `result = ricemath.hthx.shell_j2_p(ntu1, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | real numeric array (`double` or `single`) | no unit | UA / Cs | finite, in [0, 50], with ntu1 (1 + r) at most 60 |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** P, no unit. P rises with ntu1 to a peak, then falls. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_j2_p(1, 3));
```

Printed result:

```text
0.266309616695
```

- **Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### `shell_j2_ntu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

- **Call:** `result = ricemath.hthx.shell_j2_ntu1(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | requested P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** ntu1, no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_j2_ntu1(0.009471118286881594, 10));
```

Printed result:

```text
0.01
```

- **Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### `shell_j2_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

- **Call:** `result = ricemath.hthx.shell_j2_correction_factor(p, r)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | Cs / Ct | finite, at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** F, no unit, in (0, 1]. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_j2_correction_factor(0.09293321847466711, 0.5));
```

Printed result:

```text
0.999167343027
```

- **Method:** Counterflow ntu1 divided by the J two-pass ntu1.

### `shell_tube_correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:** `result = ricemath.hthx.shell_tube_correction_factor(p, r, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | real numeric array (`double` or `single`) | no unit | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | real numeric array (`double` or `single`) | no unit | ratio R of the stream temperature changes | finite and at least 0 |
| `shell_passes` | whole-number array (exact codes or counts) | count, no unit | number of equal casings | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Correction factor F, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('shell_tube_correction_factor', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_tube_correction_factor(0.3, 0.5, 2));
```

Printed result:

```text
0.996849195053
```

- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `shell_tube_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:** `result = ricemath.hthx.shell_tube_effectiveness(ntu, cr, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | real numeric array (`double` or `single`) | no unit | exchanger size as NTU | finite and at least 0 |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shell_passes` | whole-number array (exact codes or counts) | count, no unit | number of equal casings | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Effectiveness, with no unit. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('shell_tube_effectiveness', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_tube_effectiveness(2, 0.5, 2));
```

Printed result:

```text
0.752227200588
```

- **Method:** Computes one shell and combines equal shells in counterflow series.

### `shell_tube_max_p`

- **In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:** `result = ricemath.hthx.shell_tube_max_p(r, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | real numeric array (`double` or `single`) | no unit | ratio R of the stream temperature changes | finite and at least 0 |
| `shell_passes` | whole-number array (exact codes or counts) | count, no unit | number of equal casings | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** The limiting P, with no unit; use a smaller P when R is positive. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('shell_tube_max_p', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_tube_max_p(0.5, 1));
```

Printed result:

```text
0.7639320225
```

- **Method:** Finds the one-shell limit and combines the equal shells.

### `shell_tube_ntu`

- **In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:** `result = ricemath.hthx.shell_tube_ntu(effectiveness, cr, shell_passes)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | real numeric array (`double` or `single`) | no unit | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | real numeric array (`double` or `single`) | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shell_passes` | whole-number array (exact codes or counts) | count, no unit | number of equal casings | integer in 1..=4294967295 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** NTU, with no unit; multiply by Cmin to obtain conductance. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('shell_tube_ntu', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.shell_tube_ntu(0.6, 0.5, 2));
```

Printed result:

```text
1.15002323528
```

- **Method:** Undoes the shell combination and then the one-shell relation.

### `size_ua`

- **In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

- **Call:** `result = ricemath.hthx.size_ua(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | whole-number array (exact codes or counts) | no unit | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `shell_passes` | whole-number array (exact codes or counts) | none |  | see meaning |
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | real numeric array (`double` or `single`) | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | real numeric array (`double` or `single`) | W/K | cold heat capacity rate | finite and greater than 0 |
| `duty` | real numeric array (`double` or `single`) | W | heat to move per second | finite and at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Conductance in W/K. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('size_ua', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.size_ua(0, 0, 100, 20, 2, 3, 100));
```

Printed result:

```text
2.65099651367
```

- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### `ua_from_temperatures`

- **In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

- **Call:** `result = ricemath.hthx.ua_from_temperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty)`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | whole-number array (exact codes or counts) | none |  | see meaning |
| `shell_passes` | whole-number array (exact codes or counts) | none |  | see meaning |
| `t_hot_in` | real numeric array (`double` or `single`) | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | real numeric array (`double` or `single`) | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | real numeric array (`double` or `single`) | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | real numeric array (`double` or `single`) | same temperature unit | cold outlet temperature | any finite value |
| `duty` | real numeric array (`double` or `single`) | W | heat to move per second | finite and at least 0 |

  Inputs may be arrays of one size, or scalars (a scalar is repeated). If any input is `single`, the whole call runs in single precision and the result is `single`. Otherwise the call runs in double precision.

- **Result:** Conductance in W/K. Class: `double` (or `single`). Shape: numeric array.
- **Errors:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. MATLAB throws `ricemath:hthx:invalid_input` for an input outside its limits, or `ricemath:hthx:no_value` when no finite result exists. Correct the input that the message names. Catch it with `try ... catch err`, or use `[value, err] = ricemath_hthx_call('ua_from_temperatures', ...)`.
- **Example:**

```matlab
fprintf('%.12g\n', ricemath.hthx.ua_from_temperatures(0, 0, 100, 80, 20, 40, 100));
```

Printed result:

```text
1.66666666667
```

- **Method:** Divides duty by the corrected mean temperature difference.

### `version`

- **In plain words:** Gives the version of the library as text.

- **Call:** `ricemath.hthx.version()`
- **Inputs:** none.
- **Result:** a character vector.
- **Errors:** none.
- **Example:**

```matlab
disp(ricemath.hthx.version())
```

Printed result:

```text
0.1.2
```

- **Method:** Reads the version text of the C library.

## Errors

Generated wrappers return one result and throw on a C error. For two outputs use `[value, err] = ricemath_hthx_call(name, args...)`, as in the checked example below.

Success gives `err = []`. A C error gives `value = []` and fields `status` (kind number, not encoded argument-position status), `kind_name`, `field`, `reason`, `message`. Errors retain no previous state; any failing array element fails the whole call without partial output. Thrown identifiers: `ricemath:hthx:invalid_input` (1), `ricemath:hthx:no_value` (2), `ricemath:hthx:no_convergence` (3), `ricemath:hthx:null_pointer` (4), `ricemath:hthx:panic` (5), `ricemath:hthx:unknown_error` (6). Messages copy C field and reason. Shape, type, argument-count, integer-range and unknown-command errors still throw with two outputs.

## Number types

Inputs are full real numeric arrays with singleton broadcasting. Any `single` input selects the `_f32` C export for the whole call; otherwise inputs convert to `double` for f64. Integer arguments also select precision and must be exact, in-range codes or unsigned counts. There are no `_f32` MATLAB names. MATLAB uses the listed argument order. Numeric results and struct fields have the broadcast shape. Pairs append a size-two dimension (scalar inputs yield `1 x 1 x 2`).

## Accuracy

MATLAB and Octave do not calculate a formula again: the MEX file calls the C library, which calls the Rust core. For equal inputs and equal precision, the results have the same bits as the Rust results.

The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has an entry for each function that has reference rows, in double and single precision where the reference rows cover both. A function with no reference rows is not in it. One reference route uses mpmath at 70 digits. A second route compares with numpy and scipy double values. The report gives the largest error of each entry, in units of the machine epsilon multiplied by the row scale. These numbers come from fixed test rows. They are not a bound for all inputs.

## Uncertain inputs

Each in-scope function also takes numbers with an uncertainty, under the same name. An argument is a number or a scalar struct with the fields `value` and `std_dev`; the two can be mixed. The wrapper looks for a struct only after the plain path has found that an argument is not a number, so plain calls do not change: same signature, same error messages, same return type, same result bits.

| Plain call | Uncertain call |
|---|---|
| `ricemath.hthx.counterflow_effectiveness(2, 0.5)` gives `0.7746003264394359` | `ricemath.hthx.counterflow_effectiveness(struct('value', 2, 'std_dev', 0.01), 0.5)` gives a struct with `value`, `std_dev`, `gradient` and `unavailable`; `value` has the same bits as the plain result (`0.774600326439`), `std_dev` is `0.00138102343201` and `gradient` is `[0.138102343201 -0.203220051365]` |

The inputs count as independent: this is next to the example because it is the usual error. The `std_dev` of the result is the root of the sum of `(gradient(i) * std_dev(i))` squared. For linked inputs there are two ways. Give the correlation matrix of the real inputs, in argument order, to `ricemath.hthx.propagate(name, correlation, arg1, arg2, ...)`; a plain number is an input with `std_dev` 0. Or take `gradient` and combine it with your own covariance: the variance is `gradient * covariance * gradient'`.

- The result has `value`, `std_dev`, `gradient` (a row with one slope for each real input) and `unavailable`. A function with several results (`p_and_r`, `counterflow_temperatures_at`, `parallel_flow_temperatures_at`, `rate`, `crossflow_both_mixed_peak`) returns one such struct for each output name, and `unavailable` for the call.
- An input within 2 standard deviations of its range limit gives the full result and a call of `warning` with the identifier `ricemath:hthx:near_limit`; the message names the input.
- At a seam, a corner gives `std_dev = u + s` with the gradient scaled by `(u + s) / u` and the `near_limit` warning. A jump gives NaN for that output and a reason in `unavailable` (a struct that maps the output name to the reason); a function with no output left gives an error of kind `no_value`.
- A negative, infinite or NaN `std_dev` gives an error that names `std_dev`. An array of structs gives an error. `arrangement`, `shell_passes` and `units` are exact and cannot be structs.
- An Uncertain value from another library is a handle in a plain double. It cannot be recognized, and the call treats it as the plain number that it holds. Pass a struct with `value` and `std_dev` instead.

Plain calls do not change.

## Release notes

- MATLAB and Octave have no release in a package registry. Build the package from a checkout (see Install).
- The package follows the library version 0.1.2.
- The library has these registry releases: Rust 0.1.1 and 0.1.0 (2026-12-08), Python 0.1.1 (2026-12-11), JavaScript and TypeScript 0.1.1 (2026-12-12).

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

## Technical notes

### Bits

The gateway copies the Rust f64/f32 results through C without numerical changes; transcendental functions use `libm`. Equal precision and inputs yield native Rust result bits. Selecting f32 rounds floating inputs to C float; integer arguments remain counts and codes. Broadcasting makes independent scalar calls. Example `%.12g` formatting is for display, not an accuracy guarantee.

### Lint and tests

Run `tools/gate.sh`; success ends with `GATE GREEN`. Its MATLAB steps cover:

- Generated wrappers and gateway table: `python3 -I tools/matlab/gen_mex.py --check`.
- MISS_HIT: `mh_style --single matlab/`, `mh_lint --single matlab/`, `mh_metric --single --ci matlab/`.
- Gateway C: strict GCC warnings/analyzer, clang-tidy and cppcheck.
- MEX build, native `fixture_results`, every `test_*.m` via `matlab/tests/run_tests.m`; replay checks fixture bits, status kinds and detail fields at both precisions.
- `test_docs.m`: script equality, function coverage and output comparison, including a changed-output failure naming the line.
- `test_pkg.m`: temporary build, isolated prefix/list/configuration in a child Octave, installed-file resolution, load, call, unload, uninstall and `onCleanup`. New tests run under one minute.

Lint exceptions require a reason: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. Never hand-edit generated files.

### Status

The unpublished `ricemath.hthx` functions call the [C library](c-api.md) through one MEX gateway; no formulas live in MATLAB. Licence: MIT OR Apache-2.0. No File Exchange upload is available. The Octave tarball contains a prebuilt MEX specific to its platform and Octave ABI; build from the same checkout as the C library.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
