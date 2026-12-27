# Math::RiceMath::HtHx, for Perl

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

Install `Math::RiceMath::HtHx` with cpanm. The CPAN release is at [https://metacpan.org/pod/Math::RiceMath::HtHx](https://metacpan.org/pod/Math::RiceMath::HtHx).

- Step 1: Get the C library. Download a prebuilt `libricemath_ht_hx_capi.so` (Linux) or `libricemath_ht_hx_capi.dylib` (macOS) from [https://github.com/ricemath/ricemath-ht-hx/releases](https://github.com/ricemath/ricemath-ht-hx/releases). Or install it in a system library path.
- Step 2: Set `RICEMATH_HT_HX_LIB` to the absolute path of the library file. If the library is in a system path, you do not need this step.
- Step 3: Install the module:

```sh
cpanm Math::RiceMath::HtHx
```

- The cpanm command also installs the Perl modules that the code needs. The tests need Test2::V0.

### Build from source

Use these steps when you work from a checkout of this repository.

- Perl version: 5.20 or newer. Cargo builds the shared library. FFI::Platypus 2.00 or newer is the only module that the code needs. The tests need Test2::V0.
- Platforms: the loader finds `libricemath_ht_hx_capi.so` on Linux and `libricemath_ht_hx_capi.dylib` on macOS.
- Steps, from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ht-hx-capi
perl -I perl/lib perl/examples/example.pl
```

- To use another library path, set `RICEMATH_HT_HX_LIB` to the absolute path of the shared library.
- Import line: `use Math::RiceMath::HtHx qw(counterflow_ntu);`. Name each function that you use. The module exports nothing by default.

## Quick start

This program gets results and shows an error. It is the file `perl/examples/example.pl`. Rating inputs are in degrees C and W/K. The outputs are duty in W and the two outlet temperatures in degrees C:

```perl
#!/usr/bin/env perl
package main;
use 5.020;
use strict;
use warnings;
use Carp                 qw(croak);
use English              qw(-no_match_vars);
use Scalar::Util         qw(blessed);
use Math::RiceMath::HtHx qw(
    counterflow_effectiveness counterflow_ntu shell_tube_effectiveness
    counterflow_lmtd rate
);

printf "counterflow effectiveness: %.6f\n", counterflow_effectiveness( 2, 0.5 );
printf "counterflow NTU: %.6f\n",           counterflow_ntu( 0.5, 0.5 );
printf "shell tube effectiveness: %.6f\n",  shell_tube_effectiveness( 2, 0.5, 2 );
printf "counterflow LMTD: %.6f\n",          counterflow_lmtd( 100, 60, 20, 40 );
my $rating = rate( 0, 100, 20, 2, 3, 4 );
printf "rating: %.6f %.6f %.6f\n", @{$rating}{qw(duty t_hot_out t_cold_out)};

my $success = eval { counterflow_effectiveness( -1, 0.5 ); 1; };
if ( !$success ) {
    my $error = $EVAL_ERROR;
    croak $error if !blessed($error) || !$error->isa('Math::RiceMath::HtHx::Error::InvalidInput');
    printf "error: %s field=%s position=%d\n", $error->kind_name, $error->field, $error->position;
}
```

It prints:

<!-- expected output of perl/examples/example.pl -->
```text
counterflow effectiveness: 0.774600
counterflow NTU: 0.810930
shell tube effectiveness: 0.752227
counterflow LMTD: 49.326069
rating: 118.368050 40.815975 59.456017
error: invalid_input field=ntu position=0
```

This shorter program shows only an error. It catches the exception with `eval`:

```perl
use Math::RiceMath::HtHx qw(counterflow_effectiveness);
my $ok = eval { counterflow_effectiveness( -1, 0.5 ); 1 };
my $error = $@;
printf "error: %s field=%s position=%d\n", $error->kind_name, $error->field, $error->position if !$ok;
```

```text
error: invalid_input field=ntu position=0
```

## Functions

Every function is in the module `Math::RiceMath::HtHx`. Arguments are positional, in the order of the Inputs table. Use one temperature unit for all temperatures. The examples use degrees C, W/K and W. Each function has an `_f32` twin: it rounds the inputs to single precision, calculates in single precision and gives the result as a Perl number.

- [`counterflow_effectiveness`](#counterflow_effectiveness)
- [`parallel_flow_effectiveness`](#parallel_flow_effectiveness)
- [`phase_change_effectiveness`](#phase_change_effectiveness)
- [`shell_tube_effectiveness`](#shell_tube_effectiveness)
- [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness)
- [`crossflow_unmixed_effectiveness_approx`](#crossflow_unmixed_effectiveness_approx)
- [`crossflow_cmax_mixed_effectiveness`](#crossflow_cmax_mixed_effectiveness)
- [`crossflow_cmin_mixed_effectiveness`](#crossflow_cmin_mixed_effectiveness)
- [`crossflow_both_mixed_effectiveness`](#crossflow_both_mixed_effectiveness)
- [`counterflow_ntu`](#counterflow_ntu)
- [`parallel_flow_ntu`](#parallel_flow_ntu)
- [`phase_change_ntu`](#phase_change_ntu)
- [`shell_tube_ntu`](#shell_tube_ntu)
- [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu)
- [`crossflow_cmax_mixed_ntu`](#crossflow_cmax_mixed_ntu)
- [`crossflow_cmin_mixed_ntu`](#crossflow_cmin_mixed_ntu)
- [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu)
- [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak)
- [`series_counterflow_effectiveness`](#series_counterflow_effectiveness)
- [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness)
- [`series_parallel_effectiveness`](#series_parallel_effectiveness)
- [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness)
- [`counterflow_temperatures_at`](#counterflow_temperatures_at)
- [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at)
- [`log_mean_temperature_difference`](#log_mean_temperature_difference)
- [`counterflow_lmtd`](#counterflow_lmtd)
- [`parallel_flow_lmtd`](#parallel_flow_lmtd)
- [`p_and_r`](#p_and_r)
- [`mean_temperature_difference`](#mean_temperature_difference)
- [`ua_from_temperatures`](#ua_from_temperatures)
- [`shell_tube_correction_factor`](#shell_tube_correction_factor)
- [`shell_tube_max_p`](#shell_tube_max_p)
- [`correction_factor`](#correction_factor)
- [`effectiveness`](#effectiveness)
- [`rate`](#rate)
- [`ntu`](#ntu)
- [`size_ua`](#size_ua)
- [`crossflow_both_mixed_correction_factor`](#crossflow_both_mixed_correction_factor)
- [`shell_f_p`](#shell_f_p)
- [`shell_f_ntu1`](#shell_f_ntu1)
- [`shell_f_correction_factor`](#shell_f_correction_factor)
- [`shell_j_p`](#shell_j_p)
- [`shell_j_ntu1`](#shell_j_ntu1)
- [`shell_j_correction_factor`](#shell_j_correction_factor)
- [`shell_x_p`](#shell_x_p)
- [`shell_x_ntu1`](#shell_x_ntu1)
- [`shell_x_correction_factor`](#shell_x_correction_factor)
- [`shell_j2_p`](#shell_j2_p)
- [`shell_j2_ntu1`](#shell_j2_ntu1)
- [`shell_j2_correction_factor`](#shell_j2_correction_factor)

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, correction_factor_u, correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.
The Rust functions that work on number types are not in Perl, because Perl already has them.

### `counterflow_effectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:** `Math::RiceMath::HtHx::counterflow_effectiveness($ntu, $cr)`. For single precision, call `counterflow_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(counterflow_effectiveness);
printf "%.6f\n", counterflow_effectiveness( 2, 0.5 );
```

```text
0.774600
```

- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `parallel_flow_effectiveness`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:** `Math::RiceMath::HtHx::parallel_flow_effectiveness($ntu, $cr)`. For single precision, call `parallel_flow_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(parallel_flow_effectiveness);
printf "%.6f\n", parallel_flow_effectiveness( 2, 0.5 );
```

```text
0.633475
```

- **Method:** Uses the parallel-flow exponential relation.

### `phase_change_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:** `Math::RiceMath::HtHx::phase_change_effectiveness($ntu)`. For single precision, call `phase_change_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(phase_change_effectiveness);
printf "%.6f\n", phase_change_effectiveness( 2 );
```

```text
0.864665
```

- **Method:** Uses the zero-capacity-ratio exponential relation.

### `shell_tube_effectiveness`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:** `Math::RiceMath::HtHx::shell_tube_effectiveness($ntu, $cr, $shell_passes)`. For single precision, call `shell_tube_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shell_passes` | integer | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_tube_effectiveness);
printf "%.6f\n", shell_tube_effectiveness( 2, 0.5, 2 );
```

```text
0.752227
```

- **Method:** Computes one shell and combines equal shells in counterflow series.

### `crossflow_unmixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:** `Math::RiceMath::HtHx::crossflow_unmixed_effectiveness($ntu, $cr)`. For single precision, call `crossflow_unmixed_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite in [0, 1000000] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_unmixed_effectiveness);
printf "%.6f\n", crossflow_unmixed_effectiveness( 2, 0.5 );
```

```text
0.732409
```

- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `crossflow_unmixed_effectiveness_approx`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:** `Math::RiceMath::HtHx::crossflow_unmixed_effectiveness_approx($ntu, $cr)`. For single precision, call `crossflow_unmixed_effectiveness_approx_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_unmixed_effectiveness_approx);
printf "%.6f\n", crossflow_unmixed_effectiveness_approx( 2, 0.5 );
```

```text
0.738758
```

- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `crossflow_cmax_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `Math::RiceMath::HtHx::crossflow_cmax_mixed_effectiveness($ntu, $cr)`. For single precision, call `crossflow_cmax_mixed_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_cmax_mixed_effectiveness);
printf "%.6f\n", crossflow_cmax_mixed_effectiveness( 2, 0.5 );
```

```text
0.702013
```

- **Method:** Uses the Cmax-mixed exponential relation.

### `crossflow_cmin_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `Math::RiceMath::HtHx::crossflow_cmin_mixed_effectiveness($ntu, $cr)`. For single precision, call `crossflow_cmin_mixed_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_cmin_mixed_effectiveness);
printf "%.6f\n", crossflow_cmin_mixed_effectiveness( 2, 0.5 );
```

```text
0.717546
```

- **Method:** Uses the Cmin-mixed exponential relation.

### `crossflow_both_mixed_effectiveness`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:** `Math::RiceMath::HtHx::crossflow_both_mixed_effectiveness($ntu, $cr)`. For single precision, call `crossflow_both_mixed_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_both_mixed_effectiveness);
printf "%.6f\n", crossflow_both_mixed_effectiveness( 2, 0.5 );
```

```text
0.690843
```

- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### `counterflow_ntu`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:** `Math::RiceMath::HtHx::counterflow_ntu($effectiveness, $cr)`. For single precision, call `counterflow_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(counterflow_ntu);
printf "%.6f\n", counterflow_ntu( 0.5, 0.5 );
```

```text
0.810930
```

- **Method:** Uses the inverse counterflow relation with a logarithm.

### `parallel_flow_ntu`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:** `Math::RiceMath::HtHx::parallel_flow_ntu($effectiveness, $cr)`. For single precision, call `parallel_flow_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(parallel_flow_ntu);
printf "%.6f\n", parallel_flow_ntu( 0.5, 0.5 );
```

```text
0.924196
```

- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `phase_change_ntu`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:** `Math::RiceMath::HtHx::phase_change_ntu($effectiveness)`. For single precision, call `phase_change_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(phase_change_ntu);
printf "%.6f\n", phase_change_ntu( 0.5 );
```

```text
0.693147
```

- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `shell_tube_ntu`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:** `Math::RiceMath::HtHx::shell_tube_ntu($effectiveness, $cr, $shell_passes)`. For single precision, call `shell_tube_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `shell_passes` | integer | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_tube_ntu);
printf "%.6f\n", shell_tube_ntu( 0.5, 0.5, 2 );
```

```text
0.822347
```

- **Method:** Undoes the shell combination and then the one-shell relation.

### `crossflow_unmixed_ntu`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:** `Math::RiceMath::HtHx::crossflow_unmixed_ntu($effectiveness, $cr)`. For single precision, call `crossflow_unmixed_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_unmixed_ntu);
printf "%.6f\n", crossflow_unmixed_ntu( 0.5, 0.5 );
```

```text
0.845913
```

- **Method:** Solves the exact forward series for NTU within its input limit.

### `crossflow_cmax_mixed_ntu`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `Math::RiceMath::HtHx::crossflow_cmax_mixed_ntu($effectiveness, $cr)`. For single precision, call `crossflow_cmax_mixed_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_cmax_mixed_ntu);
printf "%.6f\n", crossflow_cmax_mixed_ntu( 0.5, 0.5 );
```

```text
0.856523
```

- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `crossflow_cmin_mixed_ntu`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `Math::RiceMath::HtHx::crossflow_cmin_mixed_ntu($effectiveness, $cr)`. For single precision, call `crossflow_cmin_mixed_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_cmin_mixed_ntu);
printf "%.6f\n", crossflow_cmin_mixed_ntu( 0.5, 0.5 );
```

```text
0.851051
```

- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `crossflow_both_mixed_ntu`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:** `Math::RiceMath::HtHx::crossflow_both_mixed_ntu($effectiveness, $cr)`. For single precision, call `crossflow_both_mixed_ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_both_mixed_ntu);
printf "%.6f\n", crossflow_both_mixed_ntu( 0.5, 0.5 );
```

```text
0.861161
```

- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `crossflow_both_mixed_peak`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:** `Math::RiceMath::HtHx::crossflow_both_mixed_peak($cr)`. For single precision, call `crossflow_both_mixed_peak_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a hash reference with two keys, `ntu` (NTU at the peak) and `effectiveness` (effectiveness at the peak). Both have no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_both_mixed_peak);
my $value = crossflow_both_mixed_peak( 0.5 );
printf "%.6f %.6f\n", $value->{ntu}, $value->{effectiveness};
```

```text
4.102765 0.742486
```

- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `series_counterflow_effectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

- **Call:** `Math::RiceMath::HtHx::series_counterflow_effectiveness($unit_effectiveness, $cr, $units)`. For single precision, call `series_counterflow_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | number | none | one-unit effectiveness | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | integer | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** a Perl number. Effectiveness of the group, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(series_counterflow_effectiveness);
printf "%.6f\n", series_counterflow_effectiveness( 0.5, 0.5, 2 );
```

```text
0.714286
```

- **Method:** Uses the counterflow series combination.

### `series_counterflow_unit_effectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

- **Call:** `Math::RiceMath::HtHx::series_counterflow_unit_effectiveness($effectiveness, $cr, $units)`. For single precision, call `series_counterflow_unit_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | whole-group effectiveness | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | integer | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** a Perl number. Effectiveness of one unit, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(series_counterflow_unit_effectiveness);
printf "%.6f\n", series_counterflow_unit_effectiveness( 0.6, 0.5, 2 );
```

```text
0.392375
```

- **Method:** Uses the counterflow series combination in reverse.

### `series_parallel_effectiveness`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

- **Call:** `Math::RiceMath::HtHx::series_parallel_effectiveness($unit_effectiveness, $cr, $units)`. For single precision, call `series_parallel_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `unit_effectiveness` | number | none | one-unit effectiveness | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | integer | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** a Perl number. Effectiveness of the group, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(series_parallel_effectiveness);
printf "%.6f\n", series_parallel_effectiveness( 0.5, 0.5, 2 );
```

```text
0.625000
```

- **Method:** Uses the parallel series combination.

### `series_parallel_unit_effectiveness`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

- **Call:** `Math::RiceMath::HtHx::series_parallel_unit_effectiveness($effectiveness, $cr, $units)`. For single precision, call `series_parallel_unit_effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `effectiveness` | number | none | whole-group effectiveness | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
| `units` | integer | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** a Perl number. Effectiveness of one unit, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(series_parallel_unit_effectiveness);
printf "%.6f\n", series_parallel_unit_effectiveness( 0.5, 0.5, 2 );
```

```text
0.333333
```

- **Method:** Uses the parallel series combination in reverse.

### `counterflow_temperatures_at`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

- **Call:** `Math::RiceMath::HtHx::counterflow_temperatures_at($t_hot_in, $t_cold_in, $c_hot, $c_cold, $ua, $z)`. For single precision, call `counterflow_temperatures_at_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | number | W/K | exchanger conductance | finite and at least 0 |
| `z` | number | none | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** an array reference. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(counterflow_temperatures_at);
my $value = counterflow_temperatures_at( 100, 20, 2, 3, 4, 0.5 );
printf "%.6f %.6f\n", @{$value};
```

```text
65.521150 36.470117
```

- **Method:** Uses the rating result and the temperature profile for counterflow.

### `parallel_flow_temperatures_at`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

- **Call:** `Math::RiceMath::HtHx::parallel_flow_temperatures_at($t_hot_in, $t_cold_in, $c_hot, $c_cold, $ua, $z)`. For single precision, call `parallel_flow_temperatures_at_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | number | W/K | exchanger conductance | finite and at least 0 |
| `z` | number | none | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** an array reference. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(parallel_flow_temperatures_at);
my $value = parallel_flow_temperatures_at( 100, 20, 2, 3, 4, 0.5 );
printf "%.6f %.6f\n", @{$value};
```

```text
61.066029 45.955981
```

- **Method:** Uses the rating result and the temperature profile for parallel flow.

### `log_mean_temperature_difference`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:** `Math::RiceMath::HtHx::log_mean_temperature_difference($dt_a, $dt_b)`. For single precision, call `log_mean_temperature_difference_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dt_a` | number | K or °C difference | first end difference | finite and greater than 0 |
| `dt_b` | number | same difference unit | second end difference | finite and greater than 0 |

- **Result:** a Perl number. The log mean temperature difference, in the input difference unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(log_mean_temperature_difference);
printf "%.6f\n", log_mean_temperature_difference( 30, 10 );
```

```text
18.204785
```

- **Method:** Uses a logarithmic mean with a separate form for equal differences.

### `counterflow_lmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

- **Call:** `Math::RiceMath::HtHx::counterflow_lmtd($t_hot_in, $t_hot_out, $t_cold_in, $t_cold_out)`. For single precision, call `counterflow_lmtd_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number | same temperature unit | cold outlet temperature | any finite value |

- **Result:** a Perl number. LMTD in K or °C difference.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(counterflow_lmtd);
printf "%.6f\n", counterflow_lmtd( 100, 60, 20, 40 );
```

```text
49.326069
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `parallel_flow_lmtd`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

- **Call:** `Math::RiceMath::HtHx::parallel_flow_lmtd($t_hot_in, $t_hot_out, $t_cold_in, $t_cold_out)`. For single precision, call `parallel_flow_lmtd_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number | same temperature unit | cold outlet temperature | any finite value |

- **Result:** a Perl number. LMTD in K or °C difference.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(parallel_flow_lmtd);
printf "%.6f\n", parallel_flow_lmtd( 100, 60, 20, 40 );
```

```text
43.280851
```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `p_and_r`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

- **Call:** `Math::RiceMath::HtHx::p_and_r($t_in, $t_out, $t_other_in, $t_other_out)`. For single precision, call `p_and_r_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t_in` | number | °C or K | chosen stream inlet | any finite value |
| `t_out` | number | same temperature unit | chosen stream outlet | any finite value |
| `t_other_in` | number | same temperature unit | other stream inlet | any finite value |
| `t_other_out` | number | same temperature unit | other stream outlet | any finite value |

- **Result:** an array reference. A pair `[p, r]`, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(p_and_r);
my $value = p_and_r( 20, 40, 100, 60 );
printf "%.6f %.6f\n", @{$value};
```

```text
0.250000 2.000000
```

- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `mean_temperature_difference`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

- **Call:** `Math::RiceMath::HtHx::mean_temperature_difference($a, $t_hot_in, $t_hot_out, $t_cold_in, $t_cold_out)`. For single precision, call `mean_temperature_difference_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number | same temperature unit | cold outlet temperature | any finite value |

- **Result:** a Perl number. The corrected mean temperature difference in K or °C difference.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(mean_temperature_difference);
printf "%.6f\n", mean_temperature_difference( 0, 100, 60, 20, 40 );
```

```text
49.326069
```

- **Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### `ua_from_temperatures`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

- **Call:** `Math::RiceMath::HtHx::ua_from_temperatures($a, $t_hot_in, $t_hot_out, $t_cold_in, $t_cold_out, $duty)`. For single precision, call `ua_from_temperatures_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | number | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_hot_out` | number | same temperature unit | hot outlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | any finite value |
| `t_cold_out` | number | same temperature unit | cold outlet temperature | any finite value |
| `duty` | number | W | heat to move per second | finite and at least 0 |

- **Result:** a Perl number. Conductance in W/K.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(ua_from_temperatures);
printf "%.6f\n", ua_from_temperatures( 0, 100, 60, 20, 40, 80 );
```

```text
1.621860
```

- **Method:** Divides duty by the corrected mean temperature difference.

### `shell_tube_correction_factor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:** `Math::RiceMath::HtHx::shell_tube_correction_factor($p, $r, $shell_passes)`. For single precision, call `shell_tube_correction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | number | none | ratio R of the stream temperature changes | finite and at least 0 |
| `shell_passes` | integer | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** a Perl number. Correction factor F, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_tube_correction_factor);
printf "%.6f\n", shell_tube_correction_factor( 0.4, 0.5, 2 );
```

```text
0.993058
```

- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `shell_tube_max_p`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:** `Math::RiceMath::HtHx::shell_tube_max_p($r, $shell_passes)`. For single precision, call `shell_tube_max_p_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | number | none | ratio R of the stream temperature changes | finite and at least 0 |
| `shell_passes` | integer | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** a Perl number. The limiting P, with no unit; use a smaller P when R is positive.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_tube_max_p);
printf "%.6f\n", shell_tube_max_p( 0.5, 2 );
```

```text
0.921311
```

- **Method:** Finds the one-shell limit and combines the equal shells.

### `correction_factor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:** `Math::RiceMath::HtHx::correction_factor($arrangement, $p, $r)`. For single precision, call `correction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | integer or arrayref | none | flow arrangement code: 0 counterflow, 1 parallel flow, 2 shell and tube, 3 crossflow unmixed, 4 crossflow Cmax mixed, 5 crossflow Cmin mixed, 6 crossflow both mixed | 0 to 6; for shell and tube write `[2, shell_passes]` with at least 1 pass |
| `p` | number | none | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | number | none | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** a Perl number. Correction factor F, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(correction_factor);
printf "%.6f\n", correction_factor( [2, 2], 0.4, 0.5 );
```

```text
0.993058
```

- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### `effectiveness`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:** `Math::RiceMath::HtHx::effectiveness($arrangement, $ntu, $cr)`. For single precision, call `effectiveness_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | integer or arrayref | none | flow arrangement code: 0 counterflow, 1 parallel flow, 2 shell and tube, 3 crossflow unmixed, 4 crossflow Cmax mixed, 5 crossflow Cmin mixed, 6 crossflow both mixed | 0 to 6; for shell and tube write `[2, shell_passes]` with at least 1 pass |
| `ntu` | number | none | exchanger size as NTU | finite and at least 0 |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. Effectiveness, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(effectiveness);
printf "%.6f\n", effectiveness( 0, 2, 0.5 );
```

```text
0.774600
```

- **Method:** Calls the effectiveness function for the selected arrangement.

### `rate`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

- **Call:** `Math::RiceMath::HtHx::rate($arrangement, $t_hot_in, $t_cold_in, $c_hot, $c_cold, $ua)`. For single precision, call `rate_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | integer or arrayref | none | flow arrangement code: 0 counterflow, 1 parallel flow, 2 shell and tube, 3 crossflow unmixed, 4 crossflow Cmax mixed, 5 crossflow Cmin mixed, 6 crossflow both mixed | 0 to 6; for shell and tube write `[2, shell_passes]` with at least 1 pass |
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number | W/K | cold heat capacity rate | finite and greater than 0 |
| `ua` | number | W/K | exchanger conductance | finite and at least 0 |

- **Result:** a hash reference with keys `duty`, `t_hot_out` and `t_cold_out`. A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(rate);
my $value = rate( 0, 100, 20, 2, 3, 4 );
printf "%.6f %.6f %.6f\n", @{$value}{qw(duty t_hot_out t_cold_out)};
```

```text
118.368050 40.815975 59.456017
```

- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `ntu`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:** `Math::RiceMath::HtHx::ntu($arrangement, $effectiveness, $cr)`. For single precision, call `ntu_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | integer or arrayref | none | flow arrangement code: 0 counterflow, 1 parallel flow, 2 shell and tube, 3 crossflow unmixed, 4 crossflow Cmax mixed, 5 crossflow Cmin mixed, 6 crossflow both mixed | 0 to 6; for shell and tube write `[2, shell_passes]` with at least 1 pass |
| `effectiveness` | number | none | requested share of the largest possible duty | finite in [0, 1] |
| `cr` | number | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** a Perl number. NTU, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(ntu);
printf "%.6f\n", ntu( 0, 0.5, 0.5 );
```

```text
0.810930
```

- **Method:** Calls the inverse function for the selected arrangement.

### `size_ua`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

- **Call:** `Math::RiceMath::HtHx::size_ua($arrangement, $t_hot_in, $t_cold_in, $c_hot, $c_cold, $duty)`. For single precision, call `size_ua_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `arrangement` | integer or arrayref | none | flow arrangement code: 0 counterflow, 1 parallel flow, 2 shell and tube, 3 crossflow unmixed, 4 crossflow Cmax mixed, 5 crossflow Cmin mixed, 6 crossflow both mixed | 0 to 6; for shell and tube write `[2, shell_passes]` with at least 1 pass |
| `t_hot_in` | number | °C or K | hot inlet temperature | any finite value |
| `t_cold_in` | number | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
| `c_hot` | number | W/K | hot heat capacity rate | finite and greater than 0 |
| `c_cold` | number | W/K | cold heat capacity rate | finite and greater than 0 |
| `duty` | number | W | heat to move per second | finite and at least 0 |

- **Result:** a Perl number. Conductance in W/K.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(size_ua);
printf "%.6f\n", size_ua( 0, 100, 20, 2, 3, 60 );
```

```text
1.093929
```

- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### `crossflow_both_mixed_correction_factor`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

- **Call:** `Math::RiceMath::HtHx::crossflow_both_mixed_correction_factor($p, $r)`. For single precision, call `crossflow_both_mixed_correction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | chosen stream temperature ratio P | finite in [0, 1] |
| `r` | number | none | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** a Perl number. Correction factor F, with no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: `p` or `r` is outside its range (`InvalidInput`), or the requested heat share is at or above 1 or above the peak of this arrangement (`NoValue`). P = 0 gives 1.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(crossflow_both_mixed_correction_factor);
printf "%.6f\n", crossflow_both_mixed_correction_factor( 0.3, 0.5 );
```

```text
0.987265
```

- **Method:** The ratio of the counterflow NTU to the rising-branch both-mixed NTU at the same heat share and capacity ratio.

### `shell_f_p`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

- **Call:** `Math::RiceMath::HtHx::shell_f_p($ntu1, $r)`. For single precision, call `shell_f_p_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number | none | UA / Cs, shell-side heat capacity rate | finite, at least 0 |
| `r` | number | none | Cs / Ct | finite, at least 0 (may exceed 1) |

- **Result:** a Perl number. P, no unit, in [0, min(1, 1/r)].
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_f_p);
printf "%.6f\n", shell_f_p( 1.0, 0.5 );
```

```text
0.564733
```

- **Method:** Counterflow relation at ntu1 and r.

### `shell_f_ntu1`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

- **Call:** `Math::RiceMath::HtHx::shell_f_ntu1($p, $r)`. For single precision, call `shell_f_ntu1_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | requested P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. ntu1, no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_f_ntu1);
printf "%.6f\n", shell_f_ntu1( 0.4, 0.5 );
```

```text
0.575364
```

- **Method:** Inverse counterflow relation.

### `shell_f_correction_factor`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

- **Call:** `Math::RiceMath::HtHx::shell_f_correction_factor($p, $r)`. For single precision, call `shell_f_correction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. F, no unit; always 1.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_f_correction_factor);
printf "%.6f\n", shell_f_correction_factor( 0.4, 0.5 );
```

```text
1.000000
```

- **Method:** Checks the range, then returns 1.

### `shell_j_p`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

- **Call:** `Math::RiceMath::HtHx::shell_j_p($ntu1, $r)`. For single precision, call `shell_j_p_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number | none | UA / Cs | finite, at least 0 |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_j_p);
printf "%.6f\n", shell_j_p( 1.0, 0.5 );
```

```text
0.541854
```

- **Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### `shell_j_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

- **Call:** `Math::RiceMath::HtHx::shell_j_ntu1($p, $r)`. For single precision, call `shell_j_ntu1_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | requested P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. ntu1, no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_j_ntu1);
printf "%.6f\n", shell_j_ntu1( 0.4, 0.5 );
```

```text
0.591247
```

- **Method:** Bracketed root search on the increasing relation of shell_j_p.

### `shell_j_correction_factor`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

- **Call:** `Math::RiceMath::HtHx::shell_j_correction_factor($p, $r)`. For single precision, call `shell_j_correction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. F, no unit, in (0, 1].
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_j_correction_factor);
printf "%.6f\n", shell_j_correction_factor( 0.4, 0.5 );
```

```text
0.973136
```

- **Method:** Counterflow ntu1 divided by the J ntu1.

### `shell_x_p`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

- **Call:** `Math::RiceMath::HtHx::shell_x_p($ntu1, $r)`. For single precision, call `shell_x_p_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number | none | UA / Cs | finite, at least 0 |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. P, no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_x_p);
printf "%.6f\n", shell_x_p( 1.0, 0.5 );
```

```text
0.547490
```

- **Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### `shell_x_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

- **Call:** `Math::RiceMath::HtHx::shell_x_ntu1($p, $r)`. For single precision, call `shell_x_ntu1_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | requested P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. ntu1, no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_x_ntu1);
printf "%.6f\n", shell_x_ntu1( 0.4, 0.5 );
```

```text
0.588626
```

- **Method:** crossflow_unmixed_ntu with the same conversion.

### `shell_x_correction_factor`

**In plain words:** Gives the correction factor of a TEMA X shell.

- **Call:** `Math::RiceMath::HtHx::shell_x_correction_factor($p, $r)`. For single precision, call `shell_x_correction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. F, no unit, in (0, 1].
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_x_correction_factor);
printf "%.6f\n", shell_x_correction_factor( 0.4, 0.5 );
```

```text
0.977470
```

- **Method:** Counterflow ntu1 divided by the X ntu1.

### `shell_j2_p`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

- **Call:** `Math::RiceMath::HtHx::shell_j2_p($ntu1, $r)`. For single precision, call `shell_j2_p_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `ntu1` | number | none | UA / Cs | finite, in [0, 50], with ntu1 (1 + r) at most 60 |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. P, no unit. P rises with ntu1 to a peak, then falls.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_j2_p);
printf "%.6f\n", shell_j2_p( 1.0, 0.5 );
```

```text
0.539788
```

- **Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### `shell_j2_ntu1`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

- **Call:** `Math::RiceMath::HtHx::shell_j2_ntu1($p, $r)`. For single precision, call `shell_j2_ntu1_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | requested P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. ntu1, no unit.
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_j2_ntu1);
printf "%.6f\n", shell_j2_ntu1( 0.4, 0.5 );
```

```text
0.592189
```

- **Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### `shell_j2_correction_factor`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

- **Call:** `Math::RiceMath::HtHx::shell_j2_correction_factor($p, $r)`. For single precision, call `shell_j2_correction_factor_f32` with the same arguments.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | P | finite in [0, 1] |
| `r` | number | none | Cs / Ct | finite, at least 0 |

- **Result:** a Perl number. F, no unit, in (0, 1].
- **Errors:**
  - Dies with an object that derives from `Math::RiceMath::HtHx::Error` (usually `InvalidInput`; also `NoValue` or `NoConvergence`).
  - Cause: An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.
  - Correct: the input that `$error->position` and `$error->field` name.
- **Example:**

```perl
use Math::RiceMath::HtHx qw(shell_j2_correction_factor);
printf "%.6f\n", shell_j2_correction_factor( 0.4, 0.5 );
```

```text
0.971589
```

- **Method:** Counterflow ntu1 divided by the J two-pass ntu1.

## Errors

A failed call throws an object that derives from `Math::RiceMath::HtHx::Error`. Catch it with `eval`, copy `$@` at once, and test the kind with `->isa`.

A failed C call throws an object derived from `Math::RiceMath::HtHx::Error`.
Catch it with `eval`, save `$@` immediately, and use `->isa` to distinguish
these subclasses (with the prefix `Math::RiceMath::HtHx::Error::`):

| Subclass | Meaning |
|---|---|
| `InvalidInput` | Input outside its domain |
| `NoValue` | No finite result for the valid inputs |
| `NoConvergence` | Iteration limit reached |
| `NullPointer` | Null C output pointer |
| `Panic` | C boundary caught a Rust panic |
| `UnknownError` | Unrecognized core error |
| `LibraryNotFound` | Shared library missing; message gives the override and repository paths |

C errors expose `status`, `kind`, `kind_name`, `position`, `field` and `reason`
as methods. `position` is the zero-based **C** argument position, including
the separate shell-count argument for arrangement dispatchers; it is undefined
for unnamed errors. Exceptions stringify to a message. `LibraryNotFound` is a
loader exception and has no C detail fields.

`expected`, `found`, `index`, `expected_value` and `found_value` are defined
only when their C detail bits are set. Heat exchanger errors currently set
none of those bits. Each call owns its error detail; no error state is retained
between calls. An incorrect argument count raises a plain Perl exception,
so rethrow exceptions that are not the typed error you intend to handle.

## Number types

- Perl numbers are the input. The `_f32` calls round them to single precision first.
- Shell passes and unit counts are positive integers that fit in 32 bits.
- A result is a Perl number, an array reference or a hash reference. All numbers are Perl floating-point numbers, also for `_f32` calls.
- An arrangement argument is the code 0 to 6, or `[2, shell_passes]` for shell and tube.

## Accuracy

The Perl module does not calculate the formulas. It calls the C library, which calls the Rust core. For the same inputs and precision, the results have the same bits as the C library and the Rust core.
The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has an entry for each function that has reference rows, in double and single precision where the reference rows cover both. The Rust tests compared each with mpmath at 70 digits and with numpy and scipy.
The largest error in the report is 16.5 times the machine epsilon multiplied by the scale of the row. These numbers are checks of stored rows. They are not a bound for every input.

## Uncertain inputs

Each in-scope function also takes numbers with an uncertainty, under the same name. An argument is a number or a hash
reference `{ value => ..., std_dev => ... }`; the two can be mixed. The wrapper looks for a record only after the plain
path has found that an argument is not a number, so plain calls do not change: same signature, same error messages, same
return type, same result bits.

| Plain call | Uncertain call |
|---|---|
| `counterflow_effectiveness( 2, 0.5 )` gives `0.7746003264394359` | `counterflow_effectiveness( { value => 2, std_dev => 0.01 }, 0.5 )` gives `{ value, std_dev, gradient, warnings, unavailable }` with the same `value` bits |

The inputs count as independent: this is next to the example because it is the usual error. The `std_dev` of the result
is the root of the sum of `( gradient[i] * std_dev[i] )` squared. For linked inputs there are two ways. Give the
correlation matrix of the real inputs, in argument order, as a last argument: `{ correlation => [ [1, 1], [1, 1] ] }`.
Or take `gradient` and combine it with your own covariance: the variance is the sum over i and j of
`gradient[i] * gradient[j] * covariance[i][j]`.

- The result has `value`, `std_dev`, `gradient` (an array reference with one slope for each real input) and `warnings`.
  A function with several results (`p_and_r`, `counterflow_temperatures_at`, `parallel_flow_temperatures_at`, `rate`,
  `crossflow_both_mixed_peak`) returns a hash reference with one such record for each output name, and `unavailable`
  and `warnings` for the call.
- An input within 2 standard deviations of its range limit gives a full result, a `near_limit` entry in `warnings` that
  names the input, and a call of `carp`.
- At a seam, a corner gives `std_dev = u + s` with the gradient scaled by `(u + s) / u` and the `near_limit` warning. A
  jump gives `undef` for that output and a reason in `unavailable`; a function with no output left dies with a
  `NoValue` error.
- A negative, infinite or NaN `std_dev` dies with an error that names `std_dev`. An `Uncertain` object of the RiceMath
  uncertain library dies with an error. `arrangement`, `shell_passes` and `units` are exact and cannot be records.

Plain calls do not change.

## Release notes

- Rust 0.1.0 and 0.1.1 (2026-12-08) set the calculations that this library holds. They are all in this page.
- This language has no release of its own today.
- The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

## Technical notes

**Why this route**

FFI::Platypus calls the [C library](c-api.md), which calls the Rust core.
The binding contains no heat exchanger formulas. At a given precision, its
results have the same bits as the C library and Rust core. FFI::Platypus 2.00
or later is the only runtime dependency outside the Perl standard library.
Test2::V0 is required for the tests.

**Build and install options**

Use Perl 5.20 or later, Cargo, and the dependencies above. From the repository
root, build the shared library and run the example on Linux:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ht-hx-capi
perl -I perl/lib perl/examples/example.pl
```

The loader uses `target/release/libricemath_ht_hx_capi.so` relative to the
checkout, independently of the current directory. On macOS it uses `.dylib`.
Set `RICEMATH_HT_HX_LIB` to the absolute shared-library path to override it:

```sh
export RICEMATH_HT_HX_LIB="$PWD/target/release/libricemath_ht_hx_capi.so"
perl -I perl/lib perl/examples/example.pl
```

To install the Perl modules locally, run the following in `perl/` with a
writable installation prefix (replace the path):

```sh
perl Makefile.PL INSTALL_BASE=/path/to/perl-prefix
make
make install
```

Add that prefix's `lib/perl5` to `PERL5LIB`. An installed binding still needs
the separately built shared library; set `RICEMATH_HT_HX_LIB` to its absolute
path. The Perl tarball does not bundle or build the Rust or C libraries.

**Lint and tests**

From the repository root, `tools/gate.sh` runs the project checks, ending in
`GATE GREEN` on success. Its Perl steps are:

- `perl -Iperl/lib -c` for each module, test and script, plus `podchecker` for modules.
- `perlcritic --profile perl/.perlcriticrc` at severity 3.
- `perltidy --profile=perl/.perltidyrc -st` compared with each source file.
- A release C-library build and Rust reference-result generation, then
  `prove -I perl/lib -r perl/t` with `RICEMATH_HT_HX_LIB` and
  `RICEMATH_HT_HX_RESULTS` pointing to the built library and generated results.

The gate reports skipped optional checks when their tools or dependencies are
missing. A lint exception must name its policy and explain why, using
`## no critic (Policy::Name) -- reason`.

`perl/t/20-docs.t` compares the script below with the example file, runs it,
compares each output line with the marked block, and checks every optional
export appears in this document. `perl/t/21-dist.t` copies the distribution to
a temporary directory outside the checkout, then runs `perl Makefile.PL`,
`make distcheck` and `make dist`, and checks the tarball contains the sources.
It skips with a reason if make is missing. It leaves no build or archive files
in the checkout. Neither test uploads anything to CPAN.

Run `perl/t/20-docs.t` and `perl/t/22-examples.t` to check this page. The first runs the example script. The second runs every function example in this page and compares its output with the block after it.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
