# ricemath_hx, for Fortran

<<<<<<< HEAD
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-ht-hx/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
=======
**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)
>>>>>>> origin/dev-001

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
You supply the flow conditions and the ability of the device to pass heat.
The library gives numbers that your program can use.

The Fortran module `ricemath_hx` calls the C library through `iso_c_binding`.
The source folder is https://github.com/ricemath/ricemath-ht-hx/tree/main/fortran .

## Install

You need a Fortran 2018 compiler (for example gfortran), the Fortran package manager `fpm`, and Rust to build the C library.
These steps are for Linux.

```text
git clone https://github.com/ricemath/ricemath-ht-hx.git
cd ricemath-ht-hx
cargo build --release -p ricemath-ht-hx-capi
mkdir -p target/fortran-lib
cp target/release/libricemath_ht_hx_capi.a target/fortran-lib/
export HX_LIB="$PWD/target/fortran-lib"
cd fortran
fpm run --example rate_exchanger --link-flag "-L$HX_LIB"
```

To use the module in your own `fpm` project, add these lines to your `fpm.toml`:

```toml
[dependencies]
ricemath_hx = { path = "../ricemath-ht-hx/fortran" }
```

Change the path to the place of your copy.
Give the same `--link-flag` option when you build your program.

## Quick start

This program finds the heat moved by a counterflow device and the two outlet temperatures.
It then asks for an impossible value, to show an error.

```fortran
program rate_exchanger
  use, intrinsic :: iso_c_binding, only: c_double
  use ricemath_hx
  implicit none
  type(hx_rating) :: result
  type(hx_error) :: err
  real(c_double) :: effectiveness_value

  ! Counterflow: hot inlet 100 C, cold inlet 20 C, C hot 2 W/K, C cold 3 W/K, UA 4 W/K.
  call rate(hx_arrangement_counterflow, 1, 100.0_c_double, 20.0_c_double, 2.0_c_double, &
            3.0_c_double, 4.0_c_double, result, err)
  if (.not. err%ok()) then
    print '(2a)', 'error: ', trim(err%reason)
    stop 1
  end if
  print '(a, f0.6, a)', 'duty ', result%duty, ' W'
  print '(a, f0.6, a)', 'hot outlet ', result%t_hot_out, ' C'
  print '(a, f0.6, a)', 'cold outlet ', result%t_cold_out, ' C'

  ! A size (NTU) below zero is rejected. The program goes on.
  call counterflow_effectiveness(-1.0_c_double, 0.5_c_double, effectiveness_value, err)
  if (.not. err%ok()) then
    print '(6a)', 'error: ', trim(err%kind_name), ', input ', trim(err%field), ', ', trim(err%reason)
  end if
end program rate_exchanger
```

It prints:

<!-- expected output of fortran/example/rate_exchanger.f90 -->
```text
duty 118.368050 W
hot outlet 40.815975 C
cold outlet 59.456017 C
error: invalid_input, input ntu, must be finite and at least 0
```

## Errors

Each call takes the inputs, then the result `value`, then `err` of type `hx_error`.
A failed call never stops your program, and it leaves `value` as it was.
Check `err%ok()` after each call.

| Part of `err` | What it tells you |
| --- | --- |
| `err%ok()` | True when the call succeeded. |
| `err%kind` | `hx_ok`, `hx_invalid_input`, `hx_no_value`, `hx_no_convergence`, `hx_panic` or `hx_unknown_error`. |
| `err%kind_name` | The kind as a text, for example `invalid_input`. |
| `err%field` | The name of the rejected input. Blank when no input is named. |
| `err%reason` | Why the input was rejected. |
| `err%status` | The full status number of the C library. |

## Number types

Each function takes `real(c_double)` values or `real(c_float)` values from `iso_c_binding`.
Use one type for all real inputs and the result of a call.
The results of the `c_float` form are `hx_rating_f32` and `hx_peak_f32` where the `c_double` form uses `hx_rating` and `hx_peak`.
Counts (`shell_passes`, `units`) and arrangement codes are ordinary integers.
`hx_version()` gives the version of the C library as a text.

## Functions

Temperatures are in one unit, °C or K. Heat capacity rates and conductance are in one set of units, for example W/K.

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite, phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, correction_factor_u, correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate

### counterflow_effectiveness

`call counterflow_effectiveness(ntu, cr, value, err)`

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### parallel_flow_effectiveness

`call parallel_flow_effectiveness(ntu, cr, value, err)`

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### phase_change_effectiveness

`call phase_change_effectiveness(ntu, value, err)`

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### shell_tube_effectiveness

`call shell_tube_effectiveness(ntu, cr, shell_passes, value, err)`

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### crossflow_unmixed_effectiveness

`call crossflow_unmixed_effectiveness(ntu, cr, value, err)`

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite in [0, 1000000].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### crossflow_unmixed_effectiveness_approx

`call crossflow_unmixed_effectiveness_approx(ntu, cr, value, err)`

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### crossflow_cmax_mixed_effectiveness

`call crossflow_cmax_mixed_effectiveness(ntu, cr, value, err)`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### crossflow_cmin_mixed_effectiveness

`call crossflow_cmin_mixed_effectiveness(ntu, cr, value, err)`

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### crossflow_both_mixed_effectiveness

`call crossflow_both_mixed_effectiveness(ntu, cr, value, err)`

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

**Inputs:**

- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### counterflow_ntu

`call counterflow_ntu(effectiveness, cr, value, err)`

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.

### parallel_flow_ntu

`call parallel_flow_ntu(effectiveness, cr, value, err)`

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 / (1 + cr)`.

### phase_change_ntu

`call phase_change_ntu(effectiveness, value, err)`

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1.

### shell_tube_ntu

`call shell_tube_ntu(effectiveness, cr, shell_passes, value, err)`

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.

### crossflow_unmixed_ntu

`call crossflow_unmixed_ntu(effectiveness, cr, value, err)`

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.

### crossflow_cmax_mixed_ntu

`call crossflow_cmax_mixed_ntu(effectiveness, cr, value, err)`

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.

### crossflow_cmin_mixed_ntu

`call crossflow_cmin_mixed_ntu(effectiveness, cr, value, err)`

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.

### crossflow_both_mixed_ntu

`call crossflow_both_mixed_ntu(effectiveness, cr, value, err)`

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

**Inputs:**

- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit; multiply by Cmin to obtain conductance.

**It fails when:** An input is outside its allowed range, or the result is not finite. For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.

### crossflow_both_mixed_peak

`call crossflow_both_mixed_peak(cr, value, err)`

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

**Inputs:**

- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** A value of type `hx_peak` with the fields `ntu` and `effectiveness`, both with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The capacity ratio is zero, or the solver reaches its step limit.

### series_counterflow_effectiveness

`call series_counterflow_effectiveness(unit_effectiveness, cr, units, value, err)`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.

### series_counterflow_unit_effectiveness

`call series_counterflow_unit_effectiveness(effectiveness, cr, units, value, err)`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Zero and one are accepted as limits.

### series_parallel_effectiveness

`call series_parallel_effectiveness(unit_effectiveness, cr, units, value, err)`

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `unit_effectiveness`: no unit; one-unit effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of the group, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.

### series_parallel_unit_effectiveness

`call series_parallel_unit_effectiveness(effectiveness, cr, units, value, err)`

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

**Inputs:**

- `effectiveness`: no unit; whole-group effectiveness; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].
- `units`: count, no unit; number of equal units; integer in 1..=4294967295.

**Result:** Effectiveness of one unit, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Effectiveness must be below `1 / (1 + cr)`.

### counterflow_temperatures_at

`call counterflow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, err)`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** An array of two values, the hot then the cold temperature, at the position `z`, in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.

### parallel_flow_temperatures_at

`call parallel_flow_temperatures_at(t_hot_in, t_cold_in, c_hot, c_cold, ua, z, value, err)`

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.
- `z`: no unit; position measured from the hot inlet; finite in [0, 1], from inlet to outlet.

**Result:** An array of two values, the hot then the cold temperature, at the position `z`, in the input temperature unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. The rating calculation can also fail; all its input rules apply.

### log_mean_temperature_difference

`call log_mean_temperature_difference(dt_a, dt_b, value, err)`

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

**Inputs:**

- `dt_a`: K or °C difference; first end difference; finite and greater than 0.
- `dt_b`: same difference unit; second end difference; finite and greater than 0.

**Result:** The log mean temperature difference, in the input difference unit.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### counterflow_lmtd

`call counterflow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, err)`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.

### parallel_flow_lmtd

`call parallel_flow_lmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, err)`

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

**Inputs:**

- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** LMTD in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.

### p_and_r

`call p_and_r(t_in, t_out, t_other_in, t_other_out, value, err)`

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

**Inputs:**

- `t_in`: °C or K; chosen stream inlet; any finite value.
- `t_out`: same temperature unit; chosen stream outlet; any finite value.
- `t_other_in`: same temperature unit; other stream inlet; any finite value.
- `t_other_out`: same temperature unit; other stream outlet; any finite value.

**Result:** An array of two values, `p` then `r`, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.

### mean_temperature_difference

`call mean_temperature_difference(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, value, err)`

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

**Inputs:**

- `arrangement`: no unit; one of the codes `hx_arrangement_counterflow`, `hx_arrangement_parallel_flow`, `hx_arrangement_shell_tube`, `hx_arrangement_crossflow_unmixed`, `hx_arrangement_crossflow_cmax_mixed`, `hx_arrangement_crossflow_cmin_mixed` or `hx_arrangement_crossflow_both_mixed`.
- `shell_passes`: count, no unit; number of equal casings; at least 1 for shell tube, not used by the others.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.

**Result:** The corrected mean temperature difference in K or °C difference.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.

### ua_from_temperatures

`call ua_from_temperatures(arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty, value, err)`

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

**Inputs:**

- `arrangement`: no unit; one of the codes `hx_arrangement_counterflow`, `hx_arrangement_parallel_flow`, `hx_arrangement_shell_tube`, `hx_arrangement_crossflow_unmixed`, `hx_arrangement_crossflow_cmax_mixed`, `hx_arrangement_crossflow_cmin_mixed` or `hx_arrangement_crossflow_both_mixed`.
- `shell_passes`: count, no unit; number of equal casings; at least 1 for shell tube, not used by the others.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_hot_out`: same temperature unit; hot outlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; any finite value.
- `t_cold_out`: same temperature unit; cold outlet temperature; any finite value.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.

### shell_tube_correction_factor

`call shell_tube_correction_factor(p, r, shell_passes, value, err)`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

**Inputs:**

- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.

### shell_tube_max_p

`call shell_tube_max_p(r, shell_passes, value, err)`

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

**Inputs:**

- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.
- `shell_passes`: count, no unit; number of equal casings; integer in 1..=4294967295.

**Result:** The limiting P, with no unit; use a smaller P when R is positive.

**It fails when:** An input is outside its allowed range, or the result is not finite.

### correction_factor

`call correction_factor(arrangement, shell_passes, p, r, value, err)`

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

**Inputs:**

- `arrangement`: no unit; one of the codes `hx_arrangement_counterflow`, `hx_arrangement_parallel_flow`, `hx_arrangement_shell_tube`, `hx_arrangement_crossflow_unmixed`, `hx_arrangement_crossflow_cmax_mixed`, `hx_arrangement_crossflow_cmin_mixed` or `hx_arrangement_crossflow_both_mixed`.
- `shell_passes`: count, no unit; number of equal casings; at least 1 for shell tube, not used by the others.
- `p`: no unit; chosen stream temperature ratio P; finite in [0, 1].
- `r`: no unit; ratio R of the stream temperature changes; finite and at least 0.

**Result:** Correction factor F, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.

### effectiveness

`call effectiveness(arrangement, shell_passes, ntu, cr, value, err)`

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

**Inputs:**

- `arrangement`: no unit; one of the codes `hx_arrangement_counterflow`, `hx_arrangement_parallel_flow`, `hx_arrangement_shell_tube`, `hx_arrangement_crossflow_unmixed`, `hx_arrangement_crossflow_cmax_mixed`, `hx_arrangement_crossflow_cmin_mixed` or `hx_arrangement_crossflow_both_mixed`.
- `shell_passes`: count, no unit; number of equal casings; at least 1 for shell tube, not used by the others.
- `ntu`: no unit; exchanger size as NTU; finite and at least 0.
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** Effectiveness, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-unmixed crossflow needs NTU at most 1000000.

### rate

`call rate(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua, value, err)`

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

**Inputs:**

- `arrangement`: no unit; one of the codes `hx_arrangement_counterflow`, `hx_arrangement_parallel_flow`, `hx_arrangement_shell_tube`, `hx_arrangement_crossflow_unmixed`, `hx_arrangement_crossflow_cmax_mixed`, `hx_arrangement_crossflow_cmin_mixed` or `hx_arrangement_crossflow_both_mixed`.
- `shell_passes`: count, no unit; number of equal casings; at least 1 for shell tube, not used by the others.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `ua`: W/K; exchanger conductance; finite and at least 0.

**Result:** A value of type `hx_rating` with the fields `duty` (W), `t_hot_out` and `t_cold_out` (input temperature unit).

**It fails when:** An input is outside its allowed range, or the result is not finite. The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000.

### ntu

`call ntu(arrangement, shell_passes, effectiveness, cr, value, err)`

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

**Inputs:**

- `arrangement`: no unit; one of the codes `hx_arrangement_counterflow`, `hx_arrangement_parallel_flow`, `hx_arrangement_shell_tube`, `hx_arrangement_crossflow_unmixed`, `hx_arrangement_crossflow_cmax_mixed`, `hx_arrangement_crossflow_cmin_mixed` or `hx_arrangement_crossflow_both_mixed`.
- `shell_passes`: count, no unit; number of equal casings; at least 1 for shell tube, not used by the others.
- `effectiveness`: no unit; requested share of the largest possible duty; finite in [0, 1].
- `cr`: no unit; smaller divided by larger heat capacity rate; finite in [0, 1].

**Result:** NTU, with no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.

### size_ua

`call size_ua(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty, value, err)`

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

**Inputs:**

- `arrangement`: no unit; one of the codes `hx_arrangement_counterflow`, `hx_arrangement_parallel_flow`, `hx_arrangement_shell_tube`, `hx_arrangement_crossflow_unmixed`, `hx_arrangement_crossflow_cmax_mixed`, `hx_arrangement_crossflow_cmin_mixed` or `hx_arrangement_crossflow_both_mixed`.
- `shell_passes`: count, no unit; number of equal casings; at least 1 for shell tube, not used by the others.
- `t_hot_in`: °C or K; hot inlet temperature; any finite value.
- `t_cold_in`: same temperature unit; cold inlet temperature; finite and at most `t_hot_in`.
- `c_hot`: W/K; hot heat capacity rate; finite and greater than 0.
- `c_cold`: W/K; cold heat capacity rate; finite and greater than 0.
- `duty`: W; heat to move per second; finite and at least 0.

**Result:** Conductance in W/K.

**It fails when:** An input is outside its allowed range, or the result is not finite. Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit.

### shell_f_p

`call shell_f_p(ntu1, r, value, err)`

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_f_ntu1

`call shell_f_ntu1(p, r, value, err)`

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_f_correction_factor

`call shell_f_correction_factor(p, r, value, err)`

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_j_p

`call shell_j_p(ntu1, r, value, err)`

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_j_ntu1

`call shell_j_ntu1(p, r, value, err)`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_j_correction_factor

`call shell_j_correction_factor(p, r, value, err)`

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_x_p

`call shell_x_p(ntu1, r, value, err)`

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_x_ntu1

`call shell_x_ntu1(p, r, value, err)`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_x_correction_factor

`call shell_x_correction_factor(p, r, value, err)`

**In plain words:** Gives the correction factor of a TEMA X shell.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_j2_p

`call shell_j2_p(ntu1, r, value, err)`

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_j2_ntu1

`call shell_j2_ntu1(p, r, value, err)`

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

### shell_j2_correction_factor

`call shell_j2_correction_factor(p, r, value, err)`

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

## Numbers with an uncertainty (optional)

Read [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md) for when to use it, what `std_dev` means and what a warning looks like.

You do not need this section to use the library. Add it when an input has a standard deviation.

Use the module `ricemath_hx_uncertain` instead of `ricemath_hx`. It has every plain name, and a second form of each
function takes one `hx_measured` (`value`, `std_dev`) per input, in the order of the plain call. The result is an
`hx_uncertain` with `value`, `std_dev`, `gradient` and `note`. A correlation matrix is optional, last in the call; the
default is the identity. A `std_dev` of 0 is exact.

```fortran
use ricemath_hx_uncertain
type(hx_uncertain) :: u
real(c_double) :: p
call counterflow_effectiveness(2.0_c_double, 0.3_c_double, p, err)            ! plain
call counterflow_effectiveness(hx_measured(2.0_c_double, 0.02_c_double), &
                               hx_measured(0.3_c_double, 0.01_c_double), u, err)   ! uncertain
! u%value has the same bits as p. u%std_dev and u%gradient(1:2) are the new numbers.
```

How to read the note: `hx_note_text(u)` is empty when there is nothing to report. A text that starts with `near_limit`
means the call succeeded and gave the full result; the text names the input whose nominal value plus or minus 2
`std_dev` leaves its range, or says that a seam lies within 2 `std_dev`. At a seam with a small step the `std_dev` is the
larger side plus the step. A text that starts with `unavailable` means that output has no value. A bad `std_dev`
(negative, infinite or NaN) gives an error whose `err%field` is `std_dev`.

Plain calls do not change.

## Release notes

- The Fortran module has no release in a package registry. Build it from a copy of the source (see Install).
- The module follows the library version 0.1.1.

The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
