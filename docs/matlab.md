# MATLAB and Octave

## Status

The `ricemath.hthx` functions call the [C library](c-api.md) through one MEX
gateway. They are not published, including on File Exchange. The Octave tarball
contains a prebuilt MEX and is specific to its platform and Octave ABI. Build it
locally with a C library from the same checkout. No formulas are implemented in
MATLAB. The licences are MIT OR Apache-2.0.

## Build with Octave

Install Octave >= 8.0.0, its development tools (`mkoctfile`), Rust/Cargo, a C
compiler and Python 3. From the repository root, the Linux build commands used
by the gate are:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-ht-hx-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_hthx_mex.mex
```

In Octave, with the repository root as the current directory, use the checkout:

```octave
root = pwd();
addpath(fullfile(root, 'matlab', 'src'), fullfile(root, 'matlab', 'generated'), ...
        fullfile(root, 'target', 'matlab'));
ricemath.hthx.counterflow_effectiveness(2, 0.5)
```

Or build and install an Octave package. `build_pkg` requires Python 3 to obtain
its INDEX from `tools/matlab/gen_mex.py --list`. Both the archive and transient
staging directory are under `out_dir`; choose a directory outside the checkout.
The staging directory is removed on success or failure. Source files are copied,
never rewritten. Both licence files are included; `COPYING` contains the MIT text.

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

For an isolated installation, set `pkg('prefix', install_dir, arch_dir)` and
`pkg('local_list', list_file)` to temporary locations before installing. Unload
with `pkg('unload', 'ricemath-hthx')` and remove the installation with
`pkg('uninstall', '-local', 'ricemath-hthx')`.

## Build with MATLAB

Build the release C static library as above. With MATLAB's supported C compiler
configured (`mex -setup C`), run this Linux example from the repository root:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_ht_hx_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_hthx_mex');
addpath(fullfile(pwd(), 'matlab', 'src'), fullfile(pwd(), 'matlab', 'generated'), ...
        fullfile(pwd(), 'target', 'matlab'));
```

Create `target/matlab` before running `mex`. Other platforms require their native
Rust static library filename and platform linker flags. The gate does not run
MATLAB: no MATLAB licence is available to it. Under owner decision D54, MATLAB
`checkcode` and the native MATLAB build are owner validation steps. Octave `pkg`
installation applies only to Octave; MATLAB uses the source directories and MEX.

## API

Each generated name returns one result. Inputs are full real numeric arrays;
compatible singleton dimensions broadcast. Inputs other than `single` are
converted to `double`. Any `single` input selects the `_f32` C export for the
whole call; otherwise it selects the unsuffixed f64 export. Integer arguments
must be exact, in-range arrangement codes or unsigned counts. They participate
in precision selection too. No `_f32` MATLAB names are needed.

In this table each numerical C export also has an `_f32` twin, with final
`out, detail` pointers omitted. The MATLAB call uses the listed argument order.
Scalar results have the broadcast shape; struct fields each have that shape.
Pairs append a final dimension of size two (scalar inputs give `1 x 1 x 2`).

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

The status helpers `rm_hx_error_kind` and `rm_hx_error_kind_name` are represented
by the error fields below; they are not separate MATLAB functions. `version`
has no inputs and no f32 variant. `crossflow_both_mixed_ntu` chooses the rising
branch below the both-mixed peak. The unmixed approximation is a separate call
from the exact series. See the [specifications](../spec/) for input domains.

Arrangement codes are 0 counterflow, 1 parallel flow, 2 shell-and-tube,
3 crossflow both unmixed, 4 Cmax mixed, 5 Cmin mixed, and 6 both mixed.
Dispatchers require `shell_passes` immediately after the arrangement; use 0
for arrangements other than shell-and-tube. Shell counts and series unit counts
are unsigned integers, with domain checks made by the core.

Use consistent units: e.g. degrees C for all temperatures, W/K for capacity
rates and UA, and W for duty. NTU, effectiveness, Cr, P, R, F and axial position
z are dimensionless. LMTD and mean temperature difference use the temperature
scale. The rate result contains duty and both outlet temperatures; `size_ua`
and `ua_from_temperatures` return UA in capacity-rate units.

### Two output forms and identifiers

The one-output form throws on a C error. The two-output form is provided by the
shared dispatcher `ricemath_hthx_call`, rather than the generated wrappers:

```octave
value = ricemath.hthx.counterflow_effectiveness(2, 0.5);
[value, err] = ricemath_hthx_call('counterflow_effectiveness', -1, 0.5);
```

On success `err` is `[]`. On a C error, `value` is `[]` and `err` has `status`
(the kind number, **not** the encoded C argument-position status), `kind_name`,
`field`, `reason`, and `message`. No previous call's error is retained. An array
call fails as a whole if any element fails; partial output is not returned.

Thrown identifiers are `ricemath:hthx:invalid_input` (1),
`ricemath:hthx:no_value` (2), `ricemath:hthx:no_convergence` (3),
`ricemath:hthx:null_pointer` (4), `ricemath:hthx:panic` (5), and
`ricemath:hthx:unknown_error` (6). Messages include the copied C field and reason.
Shape, type, argument-count, integer-range and unknown-command errors still
throw in the two-output form; these are interface errors rather than C statuses.

## Bits

The gateway selects the Rust core's f64 or f32 calculation through the C library
and copies results without numerical changes. All transcendental functions use
`libm`. At the same precision and inputs, the outputs have the native Rust result
bits. Selecting f32 rounds floating inputs to C float; integer arguments remain
counts and codes. Broadcasting performs independent scalar calls. Formatting
with `%.12g` in the example is for display, not an accuracy guarantee.

## Lint and tests

Run `tools/gate.sh` from the repository root. Its last successful line is
`GATE GREEN`. The MATLAB steps run:

- `python3 -I tools/matlab/gen_mex.py --check` to compare generated wrappers
  and the gateway table with the C header.
- `mh_style --single matlab/`, `mh_lint --single matlab/`, and
  `mh_metric --single --ci matlab/` (MISS_HIT).
- Gateway C lint with GCC's strict warnings and analyzer, clang-tidy, and cppcheck.
- A MEX build, native `fixture_results` generation, then every `test_*.m` through
  `matlab/tests/run_tests.m`, including replay of every fixture result's bits,
  status kind and detail field at both precisions.
- `test_docs.m`: script equality, function coverage, output-line comparison, and
  a changed-output test that requires a failure naming the line.
- `test_pkg.m`: build, isolated temporary prefix/list installation, load, a call
  using installed files, unload, uninstall and cleanup with `onCleanup`. The
  child Octave also uses a temporary configuration directory. New tests run in
  under one minute.

For the focused tests after building the MEX:

```sh
octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); test_docs(); test_pkg()"
```

Allowed lint exceptions include a reason, using only
`%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`. Generated files are not edited by hand.

## Example

The script [matlab/examples/example.m](../matlab/examples/example.m) makes five
typical calls from different modules and handles one error without throwing.
After adding the source and MEX paths as above, run `eval(fileread(
'matlab/examples/example.m'))` from the repository root. The test compares the
following script byte for byte and checks each output line.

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
