# MATLAB and Octave

## Status

The unpublished `ricemath.hthx` functions call the [C library](c-api.md) through one MEX gateway; no formulas live in MATLAB. Licence: MIT OR Apache-2.0. No File Exchange upload is available. The Octave tarball contains a prebuilt MEX specific to its platform and Octave ABI; build from the same checkout as the C library.

## Build with Octave

Install Octave >= 8.0.0, development tools (`mkoctfile`), Rust/Cargo, a C compiler and Python 3. Run the gate's Linux build commands from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ht-hx-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_hthx_mex.mex
```

In Octave, from the repository root, use the checkout:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
ricemath.hthx.counterflow_effectiveness(2, 0.5)
```

Or build and install a package. `build_pkg` obtains INDEX from `tools/matlab/gen_mex.py --list` using Python 3. Choose `out_dir` outside the checkout: it holds the archive and temporary staging directory, removed on success or failure. Sources are copied; both licence files are included, with MIT text also in `COPYING`.

```octave
addpath(fullfile(root, 'matlab', 'pkg'));
out_dir = tempname();
archive = build_pkg(out_dir, fullfile(root, 'target', 'matlab', 'ricemath_hthx_mex.mex'));
pkg('install', '-local', archive);
rmpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
       fullfile(root, 'target', 'matlab'));
clear ricemath_hthx_mex ricemath_hthx_call;
pkg('load', 'ricemath-hthx');
ricemath.hthx.counterflow_effectiveness(2, 0.5)
```

For isolation, set `pkg('prefix', install_dir, arch_dir)` and `pkg('local_list', list_file)` to temporary locations before installing. Unload with `pkg('unload', 'ricemath-hthx')`; remove with `pkg('uninstall', '-local', 'ricemath-hthx')`.

## Build with MATLAB

Build the release C static library and create `target/matlab` as above. Configure MATLAB's C compiler (`mex -setup C`), then run this Linux example from the repository root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_ht_hx_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_hthx_mex');
addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
        fullfile(pwd(), 'target', 'matlab'));
```

Other platforms need their native Rust library filename and linker flags. The gate has no MATLAB licence; the native build and `checkcode` are owner validation steps (D54). MATLAB uses source directories and MEX; `pkg` installation applies only to Octave.

## API

Inputs are full real numeric arrays with singleton broadcasting. Any `single` input selects the `_f32` C export for the whole call; otherwise inputs convert to `double` for f64. Integer arguments also select precision and must be exact, in-range codes or unsigned counts. There are no `_f32` MATLAB names.

Each numerical C export below has an `_f32` twin; final `out, detail` pointers are omitted. MATLAB uses the listed argument order. Numeric results and struct fields have the broadcast shape. Pairs append a size-two dimension (scalar inputs yield `1 x 1 x 2`).

| C export | MATLAB call | Arguments in order | Result / fields |
|---|---|---|---|
| `rm_hx_correction_factor` | `ricemath.hthx.correction_factor(...)` | `arrangement, shell_passes, p, r` | numeric array |
| `rm_hx_counterflow_effectiveness` | `ricemath.hthx.counterflow_effectiveness(...)` | `ntu, cr` | numeric array |
| `rm_hx_counterflow_lmtd` | `ricemath.hthx.counterflow_lmtd(...)` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | numeric array |
| `rm_hx_counterflow_ntu` | `ricemath.hthx.counterflow_ntu(...)` | `effectiveness, cr` | numeric array |
| `rm_hx_counterflow_temperatures_at` | `ricemath.hthx.counterflow_temperatures_at(...)` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | pair: hot, cold |
| `rm_hx_crossflow_both_mixed_effectiveness` | `ricemath.hthx.crossflow_both_mixed_effectiveness(...)` | `ntu, cr` | numeric array |
| `rm_hx_crossflow_both_mixed_ntu` | `ricemath.hthx.crossflow_both_mixed_ntu(...)` | `effectiveness, cr` | numeric array |
| `rm_hx_crossflow_both_mixed_peak` | `ricemath.hthx.crossflow_both_mixed_peak(...)` | `cr` | struct: `ntu`, `effectiveness` |
| `rm_hx_crossflow_cmax_mixed_effectiveness` | `ricemath.hthx.crossflow_cmax_mixed_effectiveness(...)` | `ntu, cr` | numeric array |
| `rm_hx_crossflow_cmax_mixed_ntu` | `ricemath.hthx.crossflow_cmax_mixed_ntu(...)` | `effectiveness, cr` | numeric array |
| `rm_hx_crossflow_cmin_mixed_effectiveness` | `ricemath.hthx.crossflow_cmin_mixed_effectiveness(...)` | `ntu, cr` | numeric array |
| `rm_hx_crossflow_cmin_mixed_ntu` | `ricemath.hthx.crossflow_cmin_mixed_ntu(...)` | `effectiveness, cr` | numeric array |
| `rm_hx_crossflow_unmixed_effectiveness` | `ricemath.hthx.crossflow_unmixed_effectiveness(...)` | `ntu, cr` | numeric array |
| `rm_hx_crossflow_unmixed_effectiveness_approx` | `ricemath.hthx.crossflow_unmixed_effectiveness_approx(...)` | `ntu, cr` | numeric array |
| `rm_hx_crossflow_unmixed_ntu` | `ricemath.hthx.crossflow_unmixed_ntu(...)` | `effectiveness, cr` | numeric array |
| `rm_hx_effectiveness` | `ricemath.hthx.effectiveness(...)` | `arrangement, shell_passes, ntu, cr` | numeric array |
| `rm_hx_log_mean_temperature_difference` | `ricemath.hthx.log_mean_temperature_difference(...)` | `dt_a, dt_b` | numeric array |
| `rm_hx_mean_temperature_difference` | `ricemath.hthx.mean_temperature_difference(...)` | `arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out` | numeric array |
| `rm_hx_ntu` | `ricemath.hthx.ntu(...)` | `arrangement, shell_passes, effectiveness, cr` | numeric array |
| `rm_hx_p_and_r` | `ricemath.hthx.p_and_r(...)` | `t_in, t_out, t_other_in, t_other_out` | pair: P, R |
| `rm_hx_parallel_flow_effectiveness` | `ricemath.hthx.parallel_flow_effectiveness(...)` | `ntu, cr` | numeric array |
| `rm_hx_parallel_flow_lmtd` | `ricemath.hthx.parallel_flow_lmtd(...)` | `t_hot_in, t_hot_out, t_cold_in, t_cold_out` | numeric array |
| `rm_hx_parallel_flow_ntu` | `ricemath.hthx.parallel_flow_ntu(...)` | `effectiveness, cr` | numeric array |
| `rm_hx_parallel_flow_temperatures_at` | `ricemath.hthx.parallel_flow_temperatures_at(...)` | `t_hot_in, t_cold_in, c_hot, c_cold, ua, z` | pair: hot, cold |
| `rm_hx_phase_change_effectiveness` | `ricemath.hthx.phase_change_effectiveness(...)` | `ntu` | numeric array |
| `rm_hx_phase_change_ntu` | `ricemath.hthx.phase_change_ntu(...)` | `effectiveness` | numeric array |
| `rm_hx_rate` | `ricemath.hthx.rate(...)` | `arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, ua` | struct: `duty`, `t_hot_out`, `t_cold_out` |
| `rm_hx_series_counterflow_effectiveness` | `ricemath.hthx.series_counterflow_effectiveness(...)` | `unit_effectiveness, cr, units` | numeric array |
| `rm_hx_series_counterflow_unit_effectiveness` | `ricemath.hthx.series_counterflow_unit_effectiveness(...)` | `effectiveness, cr, units` | numeric array |
| `rm_hx_series_parallel_effectiveness` | `ricemath.hthx.series_parallel_effectiveness(...)` | `unit_effectiveness, cr, units` | numeric array |
| `rm_hx_series_parallel_unit_effectiveness` | `ricemath.hthx.series_parallel_unit_effectiveness(...)` | `effectiveness, cr, units` | numeric array |
| `rm_hx_shell_tube_correction_factor` | `ricemath.hthx.shell_tube_correction_factor(...)` | `p, r, shell_passes` | numeric array |
| `rm_hx_shell_tube_effectiveness` | `ricemath.hthx.shell_tube_effectiveness(...)` | `ntu, cr, shell_passes` | numeric array |
| `rm_hx_shell_tube_max_p` | `ricemath.hthx.shell_tube_max_p(...)` | `r, shell_passes` | numeric array |
| `rm_hx_shell_tube_ntu` | `ricemath.hthx.shell_tube_ntu(...)` | `effectiveness, cr, shell_passes` | numeric array |
| `rm_hx_size_ua` | `ricemath.hthx.size_ua(...)` | `arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty` | numeric array |
| `rm_hx_ua_from_temperatures` | `ricemath.hthx.ua_from_temperatures(...)` | `arrangement, shell_passes, t_hot_in, t_hot_out, t_cold_in, t_cold_out, duty` | numeric array |
| `rm_hx_version` | `ricemath.hthx.version(...)` | `` | version character string |


`rm_hx_error_kind` and `rm_hx_error_kind_name` appear through error fields, rather than separate MATLAB functions. `version` has no inputs or f32 variant. `crossflow_both_mixed_ntu` selects the rising branch below the peak; the unmixed approximation is separate from the exact series. See [specifications](../spec/) for domains.

Arrangement codes: 0 counterflow, 1 parallel flow, 2 shell-and-tube, 3 both unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed. Dispatchers take `shell_passes` after the arrangement (0 except for shell-and-tube). Shell and series counts are unsigned integers checked by the core.

Use consistent units, e.g. degrees C, W/K for capacity rates and UA, W for duty. NTU, effectiveness, Cr, P, R, F and axial position z are dimensionless. Temperature differences use the temperature scale; `size_ua` and `ua_from_temperatures` return capacity-rate units.

### Two output forms and identifiers

Generated wrappers return one result and throw on a C error. Use the shared dispatcher for two outputs:

```octave
value = ricemath.hthx.counterflow_effectiveness(2, 0.5);
[value, err] = ricemath_hthx_call('counterflow_effectiveness', -1, 0.5);
```

Success gives `err = []`. A C error gives `value = []` and fields `status` (kind number, not encoded argument-position status), `kind_name`, `field`, `reason`, `message`. Errors retain no previous state; any failing array element fails the whole call without partial output.

Thrown identifiers: `ricemath:hthx:invalid_input` (1), `ricemath:hthx:no_value` (2), `ricemath:hthx:no_convergence` (3), `ricemath:hthx:null_pointer` (4), `ricemath:hthx:panic` (5), `ricemath:hthx:unknown_error` (6). Messages copy C field and reason. Shape, type, argument-count, integer-range and unknown-command errors still throw with two outputs.

## Bits

The gateway copies the Rust f64/f32 results through C without numerical changes; transcendental functions use `libm`. Equal precision and inputs yield native Rust result bits. Selecting f32 rounds floating inputs to C float; integer arguments remain counts and codes. Broadcasting makes independent scalar calls. Example `%.12g` formatting is for display, not an accuracy guarantee.

## Lint and tests

Run `tools/gate.sh`; success ends with `GATE GREEN`. Its MATLAB steps cover:

- Generated wrappers and gateway table: `python3 -I tools/matlab/gen_mex.py --check`.
- MISS_HIT: `mh_style --single matlab/`, `mh_lint --single matlab/`, `mh_metric --single --ci matlab/`.
- Gateway C: strict GCC warnings/analyzer, clang-tidy and cppcheck.
- MEX build, native `fixture_results`, every `test_*.m` via `matlab/tests/run_tests.m`; replay checks fixture bits, status kinds and detail fields at both precisions.
- `test_docs.m`: script equality, function coverage and output comparison, including a changed-output failure naming the line.
- `test_pkg.m`: temporary build, isolated prefix/list/configuration in a child Octave, installed-file resolution, load, call, unload, uninstall and `onCleanup`. New tests run under one minute.

Focused tests after building the MEX:

```sh
octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); test_docs(); test_pkg()"
```

Lint exceptions require a reason: `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or `% mh:ignore_style -- <reason>`. Never hand-edit generated files.

## Example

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
