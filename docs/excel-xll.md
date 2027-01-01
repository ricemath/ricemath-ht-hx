# Excel XLL

## Install

The XLL supports **64-bit Excel for Windows only**. It is never code-signed.
You build it and install it by hand, as shown below.

### Build

From the repository root, build the XLL with the commands below.

The host needs mingw-w64 (`x86_64-w64-mingw32-gcc`), the Rust
`x86_64-pc-windows-gnu` target, wine, clang-tidy and cppcheck, plus the other
other language tools of the full repository check. Cargo steps use `--offline --locked`
and `-j 2`. The XLL build commands are:

```sh
cargo build --offline --locked -j 2 --release --target x86_64-pc-windows-gnu -p ricemath-ht-hx-capi
x86_64-w64-mingw32-gcc -std=c11 -Wall -Wextra -Wpedantic -Werror -I capi/include -I excel-xll/src -static-libgcc -shared excel-xll/src/xll.c target/x86_64-pc-windows-gnu/release/libricemath_ht_hx_capi.a -lws2_32 -luserenv -lbcrypt -lntdll -lsynchronization -o target/excel-xll/hx.xll
```

The build creates `target/excel-xll/` and writes `target/excel-xll/hx.xll`.
To prepare the installation filename `target/xll/ricemath_hthx.xll`, copy that
artifact after a successful build:

```sh
mkdir -p target/xll
cp target/excel-xll/hx.xll target/xll/ricemath_hthx.xll
```

There is no signing step and no certificate placeholder in the build.
The Rust static library is linked into the XLL; no separate ricemath DLL is
needed at installation.

### Install and unblock

Do these steps by hand on your Windows computer:

1. Copy `ricemath_hthx.xll` to a trusted folder that you control. Use the built
   artifact above, or a copy from the maker of this library.
2. The add-in is never code-signed. For a downloaded file, right-click the XLL,
   select **Properties**, tick **Unblock**, then select **Apply** and **OK**
   before adding it to Excel. If Windows shows no Unblock checkbox, the file
   may already be unblocked. Only unblock a file whose origin you trust.
3. In 64-bit Excel for Windows, select **File > Options > Add-ins**. At
   **Manage**, choose **Excel Add-ins**, select **Go**, then **Browse** to the
   XLL. Select its checkbox and confirm.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Review the
   file's origin and your organization's policy. Unblocking does not override
   an administrator's policy; ask your administrator if Excel still blocks it.
5. Enter `=HX.COUNTERFLOW_EFFECTIVENESS(2,0.5)`. Use your locale's argument
   separator. For array results, leave cells to the right empty; Excel versions
   without dynamic arrays require a matching one-row array formula selection.

To stop loading it, clear its checkbox in Excel Add-ins. Keep only one of the
Office.js add-in and the XLL loaded.

## Which route

Use the [Office.js add-in](excel.md) on supported Excel hosts on the web, Mac
and Windows. It needs an HTTPS server and a host with custom functions and
SharedRuntime support. The XLL runs in Windows desktop Excel without a web
server and is faster on large sheets because calls go directly to the native
library. Both routes use the same names, `HX.<ID>`: load only one route in an
Excel session to avoid duplicate registrations.

## Functions

Use `=HX.<ID>(...)` in a worksheet. All inputs and results use double precision
(C `double` and Rust `f64`); there is no Excel `f32` variant.
The table lists arguments in worksheet order and the corresponding C function.
All real inputs must be finite. Use consistent units: temperatures in one common
scale (for example degrees C), temperature intervals in K, heat capacity rates
`c_hot`, `c_cold` and conductance `ua` in W/K, and `duty` in W. Other consistent unit
systems work too. NTU = UA/Cmin, Cr = Cmin/Cmax; effectiveness, P, R, F, z and counts
are dimensionless. R may exceed 1.

Arrangement codes are 0 counterflow, 1 parallel flow, 2 shell-and-tube, 3 crossflow
both unmixed, 4 Cmax mixed, 5 Cmin mixed, and 6 both mixed. Arrangement arguments
must be integers in [0, 6]. For dispatchers, `shell_passes` is an integer in
[1, 4294967295] for code 2 and 0 otherwise. Direct shell functions require an
integer count in [1, 4294967295]; `units` has the same positive integer range.
Shell-and-tube means equal shells in counterflow series, each with one shell pass
and an even number of tube passes.

Matrix results spill into one row of empty cells: NTU, effectiveness for the peak;
P, R for `P_AND_R`; hot, cold for profiles; duty, hot outlet, cold outlet for `RATE`.
Other functions return one number.

| Excel name | Arguments with units and ranges, in order | C function |
|---|---|---|
| `HX.VERSION` | `=HX.VERSION()`; no arguments; returns the linked C library version as text. | `rm_hx_version` |
| `HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_cmax_mixed_effectiveness` |
| `HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_cmin_mixed_effectiveness` |
| `HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_both_mixed_effectiveness` |
| `HX.CROSSFLOW_CMAX_MIXED_NTU` | `effectiveness`: Dimensionless, finite in [0, 1], below (1-exp(-cr))/cr, or 1 at cr=0.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_cmax_mixed_ntu` |
| `HX.CROSSFLOW_CMIN_MIXED_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_cmin_mixed_ntu` |
| `HX.CROSSFLOW_BOTH_MIXED_PEAK` | `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in (0, 1]. | `rm_hx_crossflow_both_mixed_peak` |
| `HX.CROSSFLOW_BOTH_MIXED_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_both_mixed_ntu` |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite in [0, 1e6].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_unmixed_effectiveness` |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX` | `ntu`: Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_unmixed_effectiveness_approx` |
| `HX.CROSSFLOW_UNMIXED_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_crossflow_unmixed_ntu` |
| `HX.COUNTERFLOW_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_counterflow_ntu` |
| `HX.PARALLEL_FLOW_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_parallel_flow_ntu` |
| `HX.PHASE_CHANGE_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit. | `rm_hx_phase_change_ntu` |
| `HX.SHELL_TUBE_CORRECTION_FACTOR` | `p`: Temperature effectiveness of the named stream, dimensionless, finite in [0, 1].; `r`: Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `rm_hx_shell_tube_correction_factor` |
| `HX.SHELL_TUBE_MAX_P` | `r`: Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `rm_hx_shell_tube_max_p` |
| `HX.CORRECTION_FACTOR` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `p`: Temperature effectiveness of the named stream, dimensionless, finite in [0, 1].; `r`: Capacity rate ratio of the named stream, dimensionless, finite and nonnegative. | `rm_hx_correction_factor` |
| `HX.CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_crossflow_both_mixed_correction_factor` |
| `HX.SHELL_F_P` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_f_p` |
| `HX.SHELL_F_NTU1` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_f_ntu1` |
| `HX.SHELL_F_CORRECTION_FACTOR` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_f_correction_factor` |
| `HX.SHELL_J_P` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_j_p` |
| `HX.SHELL_J_NTU1` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_j_ntu1` |
| `HX.SHELL_J_CORRECTION_FACTOR` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_j_correction_factor` |
| `HX.SHELL_X_P` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_x_p` |
| `HX.SHELL_X_NTU1` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_x_ntu1` |
| `HX.SHELL_X_CORRECTION_FACTOR` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_x_correction_factor` |
| `HX.SHELL_J2_P` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_j2_p` |
| `HX.SHELL_J2_NTU1` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_j2_ntu1` |
| `HX.SHELL_J2_CORRECTION_FACTOR` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `r`: Capacity rate ratio, dimensionless, finite and positive. | `rm_hx_shell_j2_correction_factor` |
| `HX.LOG_MEAN_TEMPERATURE_DIFFERENCE` | `dt_a`: Temperature interval in one common unit, finite and positive.; `dt_b`: Temperature interval in one common unit, finite and positive. | `rm_hx_log_mean_temperature_difference` |
| `HX.COUNTERFLOW_LMTD` | `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite. | `rm_hx_counterflow_lmtd` |
| `HX.PARALLEL_FLOW_LMTD` | `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite. | `rm_hx_parallel_flow_lmtd` |
| `HX.P_AND_R` | `t_in`: Temperature in one common scale, finite.; `t_out`: Temperature in one common scale, finite.; `t_other_in`: Temperature in one common scale, finite.; `t_other_out`: Temperature in one common scale, finite. | `rm_hx_p_and_r` |
| `HX.MEAN_TEMPERATURE_DIFFERENCE` | `a`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite. | `rm_hx_mean_temperature_difference` |
| `HX.UA_FROM_TEMPERATURES` | `a`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_hot_out`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `t_cold_out`: Temperature in one common scale, finite.; `duty`: Heat rate, W, finite and nonnegative. | `rm_hx_ua_from_temperatures` |
| `HX.SHELL_TUBE_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `rm_hx_shell_tube_effectiveness` |
| `HX.SHELL_TUBE_NTU` | `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit for NTU.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `shell_passes`: Shell count, dimensionless integer in [1, 4294967295]. | `rm_hx_shell_tube_ntu` |
| `HX.SERIES_COUNTERFLOW_EFFECTIVENESS` | `unit_effectiveness`: Unit effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `rm_hx_series_counterflow_effectiveness` |
| `HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS` | `effectiveness`: Combined effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `rm_hx_series_counterflow_unit_effectiveness` |
| `HX.SERIES_PARALLEL_EFFECTIVENESS` | `unit_effectiveness`: Unit effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `rm_hx_series_parallel_effectiveness` |
| `HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS` | `effectiveness`: Combined effectiveness, dimensionless, finite in [0, 1].; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].; `units`: Unit count, dimensionless integer in [1, 4294967295]. | `rm_hx_series_parallel_unit_effectiveness` |
| `HX.COUNTERFLOW_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_counterflow_effectiveness` |
| `HX.PARALLEL_FLOW_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_parallel_flow_effectiveness` |
| `HX.PHASE_CHANGE_EFFECTIVENESS` | `ntu`: UA/Cmin, dimensionless, finite and nonnegative. | `rm_hx_phase_change_effectiveness` |
| `HX.COUNTERFLOW_TEMPERATURES_AT` | `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `ua`: Conductance, W/K, finite and nonnegative.; `z`: Area fraction from the hot inlet, dimensionless, finite in [0, 1]. | `rm_hx_counterflow_temperatures_at` |
| `HX.PARALLEL_FLOW_TEMPERATURES_AT` | `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `ua`: Conductance, W/K, finite and nonnegative.; `z`: Area fraction from the hot inlet, dimensionless, finite in [0, 1]. | `rm_hx_parallel_flow_temperatures_at` |
| `HX.EFFECTIVENESS` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `ntu`: Total UA/Cmin, dimensionless, finite and nonnegative; unmixed crossflow at most 1e6.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_effectiveness` |
| `HX.RATE` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `ua`: Conductance, W/K, finite and nonnegative; unmixed UA/Cmin at most 1e6. | `rm_hx_rate` |
| `HX.NTU` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `effectiveness`: Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit for NTU.; `cr`: Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1]. | `rm_hx_ntu` |
| `HX.SIZE_UA` | `arrangement`: Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.; `shell_passes`: Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.; `t_hot_in`: Temperature in one common scale, finite.; `t_cold_in`: Temperature in one common scale, finite.; `c_hot`: Hot capacity rate, W/K, finite and positive.; `c_cold`: Cold capacity rate, W/K, finite and positive.; `duty`: Heat rate, W, finite and nonnegative; must be attainable. | `rm_hx_size_ua` |

For `CROSSFLOW_CMIN_MIXED_NTU`, the attainable limit is `1-exp(-1/cr)` for
positive Cr, and 1 at Cr = 0. For shell-and-tube inverses the limit is the
forward effectiveness as NTU tends to infinity. `CROSSFLOW_BOTH_MIXED_NTU`
selects the lower NTU branch; its target must be strictly below the peak.
`NTU` and `SIZE_UA` do not support arrangement 6.

For correction factors, P must stay below the arrangement's attainable limit
and P R below 1; `SHELL_TUBE_MAX_P` gives the shell limit (use P strictly below
it for positive R). `CORRECTION_FACTOR`, `MEAN_TEMPERATURE_DIFFERENCE` and
`UA_FROM_TEMPERATURES` do not support both-mixed crossflow. LMTD end differences
must be positive. `P_AND_R` requires nonzero denominators and a result with
P in [0, 1] and R nonnegative. Rating, sizing and profiles require hot inlet
at least cold inlet; sizing duty must be attainable, and equal inlets require
zero duty. Parallel-series effectiveness must be strictly below `1/(1+cr)`.
See the [Rust source](../src/) and [specifications](../spec/) for the full domains.

## Functions with an uncertainty

Each function above has a form with the ending `_U`. It takes the same inputs in the same order.
A real input is followed by its standard deviation, in the same unit, finite and at least 0.
Integer inputs (the arrangement code, `shell_passes`, `units`) have no standard deviation and keep their place.
The inputs are independent. A standard deviation of 0 gives the plain result with a spread of 0.

The result has one row for each output of the plain function and three columns: value, std_dev and note.
Note is 0 when there is nothing to report. Otherwise it is the kind plus 256 times the position of the input
plus 1: kind 1 is near_limit (an input is within 2 standard deviations of its range limit), kind 2 is
unavailable (the value and the std_dev cells show #NUM!). An invalid input gives #NUM! as for the plain function.
No function of this add-in takes a callback, so no function is left out.

| Excel name | Arguments with units and ranges, in order | C function |
|---|---|---|
| `HX.CORRECTION_FACTOR_U` | `arrangement`: Arrangement code 0..6.; `shell_passes`: Integer shell count.; `p`: Dimensionless.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Dimensionless.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_correction_factor_propagate` |
| `HX.COUNTERFLOW_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_counterflow_effectiveness_propagate` |
| `HX.COUNTERFLOW_LMTD_U` | `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_hot_out`: Temperature; one consistent unit.; `t_hot_out_sd`: Standard deviation of t_hot_out, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `t_cold_out`: Temperature; one consistent unit.; `t_cold_out_sd`: Standard deviation of t_cold_out, in its unit; finite and at least 0. | `rm_hx_counterflow_lmtd_propagate` |
| `HX.COUNTERFLOW_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_counterflow_ntu_propagate` |
| `HX.COUNTERFLOW_TEMPERATURES_AT_U` | `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `c_hot`: Hot capacity rate; W/K or consistent units.; `c_hot_sd`: Standard deviation of c_hot, in its unit; finite and at least 0.; `c_cold`: Cold capacity rate; W/K or consistent units.; `c_cold_sd`: Standard deviation of c_cold, in its unit; finite and at least 0.; `ua`: Conductance; W/K or consistent units.; `ua_sd`: Standard deviation of ua, in its unit; finite and at least 0.; `z`: Position fraction; dimensionless in [0,1].; `z_sd`: Standard deviation of z, in its unit; finite and at least 0. | `rm_hx_counterflow_temperatures_at_propagate` |
| `HX.CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_crossflow_both_mixed_correction_factor_propagate` |
| `HX.CROSSFLOW_BOTH_MIXED_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_both_mixed_effectiveness_propagate` |
| `HX.CROSSFLOW_BOTH_MIXED_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_both_mixed_ntu_propagate` |
| `HX.CROSSFLOW_BOTH_MIXED_PEAK_U` | `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_both_mixed_peak_propagate` |
| `HX.CROSSFLOW_CMAX_MIXED_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_cmax_mixed_effectiveness_propagate` |
| `HX.CROSSFLOW_CMAX_MIXED_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_cmax_mixed_ntu_propagate` |
| `HX.CROSSFLOW_CMIN_MIXED_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_cmin_mixed_effectiveness_propagate` |
| `HX.CROSSFLOW_CMIN_MIXED_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_cmin_mixed_ntu_propagate` |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_unmixed_effectiveness_propagate` |
| `HX.CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_unmixed_effectiveness_approx_propagate` |
| `HX.CROSSFLOW_UNMIXED_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_crossflow_unmixed_ntu_propagate` |
| `HX.EFFECTIVENESS_U` | `arrangement`: Arrangement code 0..6.; `shell_passes`: Integer shell count.; `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_effectiveness_propagate` |
| `HX.LOG_MEAN_TEMPERATURE_DIFFERENCE_U` | `dt_a`: Temperature; one consistent unit.; `dt_a_sd`: Standard deviation of dt_a, in its unit; finite and at least 0.; `dt_b`: Temperature; one consistent unit.; `dt_b_sd`: Standard deviation of dt_b, in its unit; finite and at least 0. | `rm_hx_log_mean_temperature_difference_propagate` |
| `HX.MEAN_TEMPERATURE_DIFFERENCE_U` | `arrangement`: Arrangement code 0..6.; `shell_passes`: Integer shell count.; `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_hot_out`: Temperature; one consistent unit.; `t_hot_out_sd`: Standard deviation of t_hot_out, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `t_cold_out`: Temperature; one consistent unit.; `t_cold_out_sd`: Standard deviation of t_cold_out, in its unit; finite and at least 0. | `rm_hx_mean_temperature_difference_propagate` |
| `HX.NTU_U` | `arrangement`: Arrangement code 0..6.; `shell_passes`: Integer shell count.; `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_ntu_propagate` |
| `HX.P_AND_R_U` | `t_in`: Temperature; one consistent unit.; `t_in_sd`: Standard deviation of t_in, in its unit; finite and at least 0.; `t_out`: Temperature; one consistent unit.; `t_out_sd`: Standard deviation of t_out, in its unit; finite and at least 0.; `t_other_in`: Temperature; one consistent unit.; `t_other_in_sd`: Standard deviation of t_other_in, in its unit; finite and at least 0.; `t_other_out`: Temperature; one consistent unit.; `t_other_out_sd`: Standard deviation of t_other_out, in its unit; finite and at least 0. | `rm_hx_p_and_r_propagate` |
| `HX.PARALLEL_FLOW_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_parallel_flow_effectiveness_propagate` |
| `HX.PARALLEL_FLOW_LMTD_U` | `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_hot_out`: Temperature; one consistent unit.; `t_hot_out_sd`: Standard deviation of t_hot_out, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `t_cold_out`: Temperature; one consistent unit.; `t_cold_out_sd`: Standard deviation of t_cold_out, in its unit; finite and at least 0. | `rm_hx_parallel_flow_lmtd_propagate` |
| `HX.PARALLEL_FLOW_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0. | `rm_hx_parallel_flow_ntu_propagate` |
| `HX.PARALLEL_FLOW_TEMPERATURES_AT_U` | `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `c_hot`: Hot capacity rate; W/K or consistent units.; `c_hot_sd`: Standard deviation of c_hot, in its unit; finite and at least 0.; `c_cold`: Cold capacity rate; W/K or consistent units.; `c_cold_sd`: Standard deviation of c_cold, in its unit; finite and at least 0.; `ua`: Conductance; W/K or consistent units.; `ua_sd`: Standard deviation of ua, in its unit; finite and at least 0.; `z`: Position fraction; dimensionless in [0,1].; `z_sd`: Standard deviation of z, in its unit; finite and at least 0. | `rm_hx_parallel_flow_temperatures_at_propagate` |
| `HX.PHASE_CHANGE_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0. | `rm_hx_phase_change_effectiveness_propagate` |
| `HX.PHASE_CHANGE_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0. | `rm_hx_phase_change_ntu_propagate` |
| `HX.RATE_U` | `arrangement`: Arrangement code 0..6.; `shell_passes`: Integer shell count.; `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `c_hot`: Hot capacity rate; W/K or consistent units.; `c_hot_sd`: Standard deviation of c_hot, in its unit; finite and at least 0.; `c_cold`: Cold capacity rate; W/K or consistent units.; `c_cold_sd`: Standard deviation of c_cold, in its unit; finite and at least 0.; `ua`: Conductance; W/K or consistent units.; `ua_sd`: Standard deviation of ua, in its unit; finite and at least 0. | `rm_hx_rate_propagate` |
| `HX.SERIES_COUNTERFLOW_EFFECTIVENESS_U` | `unit_effectiveness`: Dimensionless.; `unit_effectiveness_sd`: Standard deviation of unit_effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0.; `units`: Integer unit count. | `rm_hx_series_counterflow_effectiveness_propagate` |
| `HX.SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0.; `units`: Integer unit count. | `rm_hx_series_counterflow_unit_effectiveness_propagate` |
| `HX.SERIES_PARALLEL_EFFECTIVENESS_U` | `unit_effectiveness`: Dimensionless.; `unit_effectiveness_sd`: Standard deviation of unit_effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0.; `units`: Integer unit count. | `rm_hx_series_parallel_effectiveness_propagate` |
| `HX.SERIES_PARALLEL_UNIT_EFFECTIVENESS_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0.; `units`: Integer unit count. | `rm_hx_series_parallel_unit_effectiveness_propagate` |
| `HX.SHELL_F_CORRECTION_FACTOR_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_f_correction_factor_propagate` |
| `HX.SHELL_F_NTU1_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_f_ntu1_propagate` |
| `HX.SHELL_F_P_U` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `ntu1_sd`: Standard deviation of ntu1, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_f_p_propagate` |
| `HX.SHELL_J2_CORRECTION_FACTOR_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_j2_correction_factor_propagate` |
| `HX.SHELL_J2_NTU1_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_j2_ntu1_propagate` |
| `HX.SHELL_J2_P_U` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `ntu1_sd`: Standard deviation of ntu1, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_j2_p_propagate` |
| `HX.SHELL_J_CORRECTION_FACTOR_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_j_correction_factor_propagate` |
| `HX.SHELL_J_NTU1_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_j_ntu1_propagate` |
| `HX.SHELL_J_P_U` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `ntu1_sd`: Standard deviation of ntu1, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_j_p_propagate` |
| `HX.SHELL_TUBE_CORRECTION_FACTOR_U` | `p`: Dimensionless.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Dimensionless.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0.; `shell_passes`: Integer shell count. | `rm_hx_shell_tube_correction_factor_propagate` |
| `HX.SHELL_TUBE_EFFECTIVENESS_U` | `ntu`: UA/Cmin; dimensionless.; `ntu_sd`: Standard deviation of ntu, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0.; `shell_passes`: Integer shell count. | `rm_hx_shell_tube_effectiveness_propagate` |
| `HX.SHELL_TUBE_MAX_P_U` | `r`: Dimensionless.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0.; `shell_passes`: Integer shell count. | `rm_hx_shell_tube_max_p_propagate` |
| `HX.SHELL_TUBE_NTU_U` | `effectiveness`: Dimensionless.; `effectiveness_sd`: Standard deviation of effectiveness, in its unit; finite and at least 0.; `cr`: Cmin/Cmax; dimensionless in [0,1].; `cr_sd`: Standard deviation of cr, in its unit; finite and at least 0.; `shell_passes`: Integer shell count. | `rm_hx_shell_tube_ntu_propagate` |
| `HX.SHELL_X_CORRECTION_FACTOR_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_x_correction_factor_propagate` |
| `HX.SHELL_X_NTU1_U` | `p`: Temperature effectiveness of the named stream, dimensionless, finite.; `p_sd`: Standard deviation of p, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_x_ntu1_propagate` |
| `HX.SHELL_X_P_U` | `ntu1`: Heat transfer units of the first shell pass, dimensionless, finite and positive.; `ntu1_sd`: Standard deviation of ntu1, in its unit; finite and at least 0.; `r`: Capacity rate ratio, dimensionless, finite and positive.; `r_sd`: Standard deviation of r, in its unit; finite and at least 0. | `rm_hx_shell_x_p_propagate` |
| `HX.SIZE_UA_U` | `arrangement`: Arrangement code 0..6.; `shell_passes`: Integer shell count.; `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `c_hot`: Hot capacity rate; W/K or consistent units.; `c_hot_sd`: Standard deviation of c_hot, in its unit; finite and at least 0.; `c_cold`: Cold capacity rate; W/K or consistent units.; `c_cold_sd`: Standard deviation of c_cold, in its unit; finite and at least 0.; `duty`: Heat duty; W or consistent units.; `duty_sd`: Standard deviation of duty, in its unit; finite and at least 0. | `rm_hx_size_ua_propagate` |
| `HX.UA_FROM_TEMPERATURES_U` | `arrangement`: Arrangement code 0..6.; `shell_passes`: Integer shell count.; `t_hot_in`: Temperature; one consistent unit.; `t_hot_in_sd`: Standard deviation of t_hot_in, in its unit; finite and at least 0.; `t_hot_out`: Temperature; one consistent unit.; `t_hot_out_sd`: Standard deviation of t_hot_out, in its unit; finite and at least 0.; `t_cold_in`: Temperature; one consistent unit.; `t_cold_in_sd`: Standard deviation of t_cold_in, in its unit; finite and at least 0.; `t_cold_out`: Temperature; one consistent unit.; `t_cold_out_sd`: Standard deviation of t_cold_out, in its unit; finite and at least 0.; `duty`: Heat duty; W or consistent units.; `duty_sd`: Standard deviation of duty, in its unit; finite and at least 0. | `rm_hx_ua_from_temperatures_propagate` |

## Errors

| Failure | Excel cell |
|---|---|
| InvalidInput, including a fractional or out-of-range integer argument | `#NUM!` |
| NoValue: valid inputs have no finite result | `#NUM!` |
| NoConvergence, or any other C error kind | `#VALUE!` |

The XLL returns an Excel error value, without the Office.js hover message.
For example, negative NTU returns `#NUM!`. Worksheet arguments are doubles;
integer arguments are checked before conversion to C integer types.

## The declarations

[excel-xll/src/xll_abi.h](../excel-xll/src/xll_abi.h) is our own text describing
the small set of public Excel C API facts needed by this adapter. It is not a
Microsoft SDK header. No Microsoft SDK file is in the tree or fetched during
build or tests. The declarations are project code under **MIT OR Apache-2.0**,
the same licence as this repository; they do not import an SDK licence.

Compile-time size checks pin the 64-bit layout: `XCHAR` is a two-byte UTF-16
code unit, `XLOPER12` is 32 bytes, and `xltype` is at byte offset 24. The value
union occupies 24 bytes. This is why the header rejects non-64-bit Windows
builds. The adapter resolves Excel's `MdCallBack12` from the host and registers
the UDFs with `xlfRegister`; it does not link an SDK import library.

## Example

The first three calls cover flow, shell-and-tube and crossflow. The last call
shows the negative-NTU error. Run the harness command in the Technical notes to print and check
these lines; the output also includes fixture and registration summaries.

<!-- expected output of the XLL harness example -->
```text
=HX.COUNTERFLOW_EFFECTIVENESS(2,0.5) | 0.774600326439
=HX.SHELL_TUBE_EFFECTIVENESS(2,0.5,2) | 0.752227200588
=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS(2,0.5) | 0.732409252482
=HX.COUNTERFLOW_EFFECTIVENESS(-1,0.5) | #NUM!
```

## Technical notes

### Full repository check

From the repository root, run the declared gate:

```sh
nice -n 10 tools/gate.sh
```

### Lint and tests

The gate compiles C11 with `-Wall -Wextra -Wpedantic -Werror` and performs a
separate `-fanalyzer` compilation. It runs clang-tidy with
`tools/lint/clang-tidy.yaml`, the Windows GNU target and mingw system includes.
It runs cppcheck with `--enable=warning,style,performance,portability`,
`--error-exitcode=1`, `--inline-suppr`, `--std=c11` and `--platform=win64`.

For a justified exception, use `// NOLINTNEXTLINE(<check>) -- <reason>` for
clang-tidy, or `// cppcheck-suppress <id>` with a reason comment for cppcheck.
Do not weaken the compiler flags. This document check needs no lint exceptions.

The harness is linked from separate translation units
`excel-xll/tests/harness.c`, `docs.c` and `replay.c`. The gate compiles and lints
each file; `docs.h` declares the documentation check shared with the harness. The harness exports the Excel callback, loads the
XLL and verifies registration and unregistration of all 37 UDFs. It replays
every f64 fixture result against the exported UDFs and the native C library,
including invalid inputs; f32 rows are counted but do not have XLL exports.
The native fixture results are generated by the existing Rust fixture replay,
not typed into a test.

The gate runs this from the repository root with display variables unset:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-ht-hx-wasm --example fixture_results > target/excel-xll/fixture_results.tsv
WINEPREFIX="$PWD/target/excel-xll/wine" WINEDEBUG=-all wine target/excel-xll/harness.exe hx.xll target/excel-xll/fixture_results.tsv tests/fixtures capi/include/ricemath_hx.h
```

The gate's prefix is `target/excel-xll/wine`; it does not use `target/xll/wine`.
`hx.xll` is found beside `harness.exe`. The gate sets no DLL overrides.
For an owner-created headless wine prefix, `WINEDLLOVERRIDES="mscoree,mshtml="`
can disable optional Mono and HTML DLL loading; the harness itself needs
neither. This is a test-host setting, not an Excel installation step.

`docs.c` checks every registered Excel id appears as a function-table row.
It calls the four examples below through the XLL exports, prints their results
with 12 significant digits (`%.12g`), and compares them with the marked block.
A missing document, missing id, missing fence or changed example fails the
harness; an example mismatch prints the first differing line and both values.
A successful full gate ends with `GATE GREEN`.
