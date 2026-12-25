# C library of ricemath-ht-hx, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
For example, you can find how much cold water warms as hot water flows past it in separate pipes.
You supply the flow conditions and the ability of the device to pass heat.
The library gives numbers that your program can use.

The C library is in the folder `capi/`. It is a thin C layer over the Rust library. It has no formulas of its own, and it allocates no memory. The header also works in C++ (it has `extern "C"` guards).

## Install

The C library is in this repository. It is in no package registry. Build it from a checkout:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

- Needs: Rust (cargo) and a C compiler. The C99 standard is enough.
- The build makes a static library, `target/release/libricemath_ht_hx_capi.a`, and a shared library, `target/release/libricemath_ht_hx_capi.so` on Linux.
- The header is `capi/include/ricemath_hx.h`. It also works in C++.

Include line:

```c
#include "ricemath_hx.h"
```

Link the static library on Linux:

```sh
cc -std=c99 -I capi/include prog.c target/release/libricemath_ht_hx_capi.a -ldl -lpthread -lm -o prog
./prog
```

Or link and run with the shared library:

```sh
cc -std=c99 -I capi/include prog.c -L target/release -lricemath_ht_hx_capi -lm -o prog
LD_LIBRARY_PATH=target/release ./prog
```

For a microcontroller with the Rust target installed, build a static library that needs no standard library:

```sh
cargo rustc --release -p ricemath-ht-hx-capi --lib --crate-type staticlib --no-default-features --target thumbv7em-none-eabihf
```

The result is `target/thumbv7em-none-eabihf/release/libricemath_ht_hx_capi.a`. Its panic handler loops. Use the linker and runtime of your target for the final firmware image.

## Prebuilt archives

Get the archives from [GitHub Releases](https://github.com/ricemath/ricemath-ht-hx/releases).
Select the release version and the target for your system.
The name is `ricemath-ht-hx-capi-<version>-<target>.tar.gz`.
Windows uses `ricemath-ht-hx-capi-<version>-<target>.zip`.

| Kind | Target | System | Archive name after the version |
|---|---|---|---|
| Normal (recommended) | `x86_64-unknown-linux-gnu` | Linux, x86-64, glibc | `-x86_64-unknown-linux-gnu.tar.gz` |
| Normal | `aarch64-unknown-linux-gnu` | Linux, ARM64, glibc | `-aarch64-unknown-linux-gnu.tar.gz` |
| Normal | `x86_64-apple-darwin` | macOS, Intel | `-x86_64-apple-darwin.tar.gz` |
| Normal | `aarch64-apple-darwin` | macOS, Apple silicon | `-aarch64-apple-darwin.tar.gz` |
| Normal | `x86_64-pc-windows-msvc` | Windows, x86-64, MSVC | `-x86_64-pc-windows-msvc.zip` |
| Normal | `aarch64-pc-windows-msvc` | Windows, ARM64, MSVC | `-aarch64-pc-windows-msvc.zip` |
| Processor level | `x86_64-unknown-linux-gnu` | Linux, x86-64-v3 processor | `-x86_64-unknown-linux-gnu-x86-64-v3.tar.gz` |
| Processor level | `x86_64-unknown-linux-gnu` | Linux, x86-64-v4 processor | `-x86_64-unknown-linux-gnu-x86-64-v4.tar.gz` |
| Processor level | `x86_64-pc-windows-msvc` | Windows, x86-64-v3 processor | `-x86_64-pc-windows-msvc-x86-64-v3.zip` |
| Processor level | `x86_64-pc-windows-msvc` | Windows, x86-64-v4 processor | `-x86_64-pc-windows-msvc-x86-64-v4.zip` |

Use the normal archive unless you know the processor level. It runs on every processor of its target.
A level archive is built for a fixed processor level (`-C target-cpu=x86-64-v3` or `x86-64-v4`) with fused multiply-add off, so its results have the same bits as the normal archive.
A program that uses a level archive stops on a processor below that level.
To see the level of a Linux processor, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end names the levels that the processor supports, for example `x86-64-v3 (supported, searched)`.
On Windows, look up the model of the processor in the maker's data sheet for AVX2 (v3) or AVX-512 (v4).
If the release text says `<target> <level>: built and not run`, the build machine had no processor of that level. The archive was built but its tests did not run.

Each archive has one folder with the same base name.
It contains `include/ricemath_hx.h`, libraries in `lib/`, and the license files.
Linux and macOS include a shared library and a static library.
Windows includes the DLL and its import library, `ricemath_ht_hx_capi.dll.lib`.
It also includes the static library, `ricemath_ht_hx_capi.lib`, when the build produces it.

Download `SHA256SUMS.txt` and the archives that you need to one folder.
Run this command in that folder:

```sh
sha256sum -c SHA256SUMS.txt
```

Check that each archive has an `OK` result before you extract it.
Use the header and libraries from the same archive.
The Linux builds use Ubuntu 24.04.
Use a compatible glibc system.
The Windows libraries use the MSVC ABI.

The C archive workflow builds on `v*` and `c-v*` tag pushes.
The tag version must match `Cargo.toml` and `capi/Cargo.toml`.
A manual workflow run stores archives as workflow artifacts.
It does not attach files to a release.

## Quick start

A complete program that gets a result:

```c
#include "ricemath_hx.h"
#include <stdio.h>

int main(void)
{
    double effectiveness = 0.0;
    int32_t status = rm_hx_counterflow_effectiveness(2.0, 0.5, &effectiveness, NULL);
    if (status != RM_HX_OK) {
        return 1;
    }
    printf("effectiveness: %.15g\n", effectiveness);
    return 0;
}
```

```text
effectiveness: 0.774600326439436
```

A complete program that shows an error:

```c
#include "ricemath_hx.h"
#include <stdio.h>

int main(void)
{
    double effectiveness = 0.0;
    rm_hx_error_detail detail;
    int32_t status = rm_hx_counterflow_effectiveness(-1.0, 0.5, &effectiveness, &detail);
    if (status != RM_HX_OK) {
        printf("status=%d kind=%d name=%s\n", (int)status, (int)rm_hx_error_kind(status),
               rm_hx_error_kind_name(status));
        printf("position=%d field=%s\n", (int)(status / 256 - 1), detail.field);
        printf("reason=%s\n", detail.reason);
        return 0;
    }
    return 1;
}
```

```text
status=257 kind=1 name=invalid_input
position=0 field=ntu
reason=must be finite and at least 0
```

The C99 program [capi/examples/example.c](https://github.com/ricemath/ricemath-ht-hx/blob/main/capi/examples/example.c) calls many functions. It passes `NULL` for the optional details on value calls and gives a local detail struct for an invalid NTU. Its output is:

<!-- expected output of capi/examples/example.c -->
```text
counterflow effectiveness: 0.774600326439436
counterflow NTU: 2
shell tube effectiveness: 0.752227200587695
crossflow unmixed effectiveness: 0.732409252482147
counterflow LMTD: 60
shell tube correction factor: 0.938659599694142
rating: 110.568446559678 44.7157767201609 56.8561488532261
counterflow effectiveness f32: 0.7746
error: code=257 kind=1 name=invalid_input position=0 field=ntu reason=must be finite and at least 0
```

## Functions

Each function has the name `rm_hx_<function>` and takes `double` (Rust f64). Add `_f32` to the name for the version that takes `float` (Rust f32). The arguments of both versions are the same, in the order of the Inputs table.
Each function returns an `int32_t` status. The result goes to `out`, and the error detail goes to `detail`, both at the end of the argument list.
For a result with two values, `out` points to an array of two scalars. `rm_hx_rate` writes an `rm_hx_rating`. `rm_hx_crossflow_both_mixed_peak` writes an `rm_hx_peak` (see Number types).
The three functions `rm_hx_error_kind`, `rm_hx_error_kind_name` and `rm_hx_version` cannot fail. They have no `out` and no `detail`.

| Function | Arguments |
|---|---|
| [`counterflow_effectiveness`](#counterflow_effectiveness) | `ntu`, `cr` |
| [`parallel_flow_effectiveness`](#parallel_flow_effectiveness) | `ntu`, `cr` |
| [`phase_change_effectiveness`](#phase_change_effectiveness) | `ntu` |
| [`shell_tube_effectiveness`](#shell_tube_effectiveness) | `ntu`, `cr`, `shell_passes` |
| [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness) | `ntu`, `cr` |
| [`crossflow_unmixed_effectiveness_approx`](#crossflow_unmixed_effectiveness_approx) | `ntu`, `cr` |
| [`crossflow_cmax_mixed_effectiveness`](#crossflow_cmax_mixed_effectiveness) | `ntu`, `cr` |
| [`crossflow_cmin_mixed_effectiveness`](#crossflow_cmin_mixed_effectiveness) | `ntu`, `cr` |
| [`crossflow_both_mixed_effectiveness`](#crossflow_both_mixed_effectiveness) | `ntu`, `cr` |
| [`counterflow_ntu`](#counterflow_ntu) | `effectiveness`, `cr` |
| [`parallel_flow_ntu`](#parallel_flow_ntu) | `effectiveness`, `cr` |
| [`phase_change_ntu`](#phase_change_ntu) | `effectiveness` |
| [`shell_tube_ntu`](#shell_tube_ntu) | `effectiveness`, `cr`, `shell_passes` |
| [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu) | `effectiveness`, `cr` |
| [`crossflow_cmax_mixed_ntu`](#crossflow_cmax_mixed_ntu) | `effectiveness`, `cr` |
| [`crossflow_cmin_mixed_ntu`](#crossflow_cmin_mixed_ntu) | `effectiveness`, `cr` |
| [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu) | `effectiveness`, `cr` |
| [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak) | `cr` |
| [`series_counterflow_effectiveness`](#series_counterflow_effectiveness) | `unit_effectiveness`, `cr`, `units` |
| [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness) | `effectiveness`, `cr`, `units` |
| [`series_parallel_effectiveness`](#series_parallel_effectiveness) | `unit_effectiveness`, `cr`, `units` |
| [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness) | `effectiveness`, `cr`, `units` |
| [`counterflow_temperatures_at`](#counterflow_temperatures_at) | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` |
| [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at) | `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua`, `z` |
| [`log_mean_temperature_difference`](#log_mean_temperature_difference) | `dt_a`, `dt_b` |
| [`counterflow_lmtd`](#counterflow_lmtd) | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` |
| [`parallel_flow_lmtd`](#parallel_flow_lmtd) | `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` |
| [`p_and_r`](#p_and_r) | `t_in`, `t_out`, `t_other_in`, `t_other_out` |
| [`mean_temperature_difference`](#mean_temperature_difference) | `arrangement`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` |
| [`ua_from_temperatures`](#ua_from_temperatures) | `arrangement`, `shell_passes`, `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out`, `duty` |
| [`shell_tube_correction_factor`](#shell_tube_correction_factor) | `p`, `r`, `shell_passes` |
| [`shell_tube_max_p`](#shell_tube_max_p) | `r`, `shell_passes` |
| [`correction_factor`](#correction_factor) | `arrangement`, `shell_passes`, `p`, `r` |
| [`effectiveness`](#effectiveness) | `arrangement`, `shell_passes`, `ntu`, `cr` |
| [`rate`](#rate) | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `ua` |
| [`ntu`](#ntu) | `arrangement`, `shell_passes`, `effectiveness`, `cr` |
| [`size_ua`](#size_ua) | `arrangement`, `shell_passes`, `t_hot_in`, `t_cold_in`, `c_hot`, `c_cold`, `duty` |

Not in this language: p_and_r_batch, from_f64, to_f64, abs, min, max, sqrt, exp, exp_m1, ln, ln_1p, is_nan, is_finite (these are number helpers of the Rust library), phase_change_ntu_u, phase_change_ntu_propagate, shell_tube_max_p_u, shell_tube_max_p_propagate, shell_tube_correction_factor_u, shell_tube_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_correction_factor_propagate, correction_factor_u, correction_factor_propagate, crossflow_both_mixed_peak_u, crossflow_both_mixed_peak_propagate., log_mean_temperature_difference_u, log_mean_temperature_difference_propagate, mean_temperature_difference_u, mean_temperature_difference_propagate, p_and_r_u, p_and_r_propagate, ua_from_temperatures_u, ua_from_temperatures_propagate, shell_j2_correction_factor_u, shell_j2_correction_factor_propagate, shell_tube_effectiveness_u, shell_tube_effectiveness_propagate, shell_tube_ntu_u, shell_tube_ntu_propagate, series_counterflow_effectiveness_u, series_counterflow_effectiveness_propagate, series_counterflow_unit_effectiveness_u, series_counterflow_unit_effectiveness_propagate, series_parallel_effectiveness_u, series_parallel_effectiveness_propagate, series_parallel_unit_effectiveness_u, series_parallel_unit_effectiveness_propagate, counterflow_effectiveness_u, counterflow_effectiveness_propagate, parallel_flow_effectiveness_u, parallel_flow_effectiveness_propagate, phase_change_effectiveness_u, phase_change_effectiveness_propagate, counterflow_temperatures_at_u, counterflow_temperatures_at_propagate, parallel_flow_temperatures_at_u, parallel_flow_temperatures_at_propagate, effectiveness_u, effectiveness_propagate, ntu_u, ntu_propagate, rate_u, rate_propagate, size_ua_u, size_ua_propagate
The batch functions are in the Rust library only.

Arrangement codes (type `int32_t`):

| Macro | Code |
|---|---|
| `RM_HX_ARRANGEMENT_COUNTERFLOW` | 0 |
| `RM_HX_ARRANGEMENT_PARALLEL_FLOW` | 1 |
| `RM_HX_ARRANGEMENT_SHELL_TUBE` | 2 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED` | 3 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED` | 4 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED` | 5 |
| `RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED` | 6 |

The `shell_passes` argument (`uint32_t`) is used only for shell and tube. Pass 0 for the other arrangements.

### `counterflow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:** `rm_hx_counterflow_effectiveness` and `rm_hx_counterflow_effectiveness_f32`:

  ```c
  int32_t rm_hx_counterflow_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_counterflow_effectiveness_f32(float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_counterflow_effectiveness(2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_counterflow_effectiveness_f32(2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.774600326439436
  float status=0 value=0.7746003
  ```
- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `parallel_flow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:** `rm_hx_parallel_flow_effectiveness` and `rm_hx_parallel_flow_effectiveness_f32`:

  ```c
  int32_t rm_hx_parallel_flow_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_parallel_flow_effectiveness_f32(float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_parallel_flow_effectiveness(2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_parallel_flow_effectiveness_f32(2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.633475287754757
  float status=0 value=0.6334753
  ```
- **Method:** Uses the parallel-flow exponential relation.

### `phase_change_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:** `rm_hx_phase_change_effectiveness` and `rm_hx_phase_change_effectiveness_f32`:

  ```c
  int32_t rm_hx_phase_change_effectiveness(double ntu, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_phase_change_effectiveness_f32(float ntu, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_phase_change_effectiveness(2.0, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_phase_change_effectiveness_f32(2.0f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.864664716763387
  float status=0 value=0.8646647
  ```
- **Method:** Uses the zero-capacity-ratio exponential relation.

### `shell_tube_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:** `rm_hx_shell_tube_effectiveness` and `rm_hx_shell_tube_effectiveness_f32`:

  ```c
  int32_t rm_hx_shell_tube_effectiveness(double ntu, double cr, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_tube_effectiveness_f32(float ntu, float cr, uint32_t shell_passes, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `shell_passes` | `uint32_t` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_tube_effectiveness(2.0, 0.5, 2, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_shell_tube_effectiveness_f32(2.0f, 0.5f, 2, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.752227200587695
  float status=0 value=0.7522272
  ```
- **Method:** Computes one shell and combines equal shells in counterflow series.

### `crossflow_unmixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:** `rm_hx_crossflow_unmixed_effectiveness` and `rm_hx_crossflow_unmixed_effectiveness_f32`:

  ```c
  int32_t rm_hx_crossflow_unmixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_unmixed_effectiveness_f32(float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite in [0, 1000000] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_unmixed_effectiveness(2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_unmixed_effectiveness_f32(2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.732409252482147
  float status=0 value=0.7324092
  ```
- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `crossflow_unmixed_effectiveness_approx`

- **In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:** `rm_hx_crossflow_unmixed_effectiveness_approx` and `rm_hx_crossflow_unmixed_effectiveness_approx_f32`:

  ```c
  int32_t rm_hx_crossflow_unmixed_effectiveness_approx(double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_unmixed_effectiveness_approx_f32(float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_unmixed_effectiveness_approx(2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_unmixed_effectiveness_approx_f32(2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.73875846254201
  float status=0 value=0.7387584
  ```
- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `crossflow_cmax_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `rm_hx_crossflow_cmax_mixed_effectiveness` and `rm_hx_crossflow_cmax_mixed_effectiveness_f32`:

  ```c
  int32_t rm_hx_crossflow_cmax_mixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_cmax_mixed_effectiveness_f32(float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_cmax_mixed_effectiveness(2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_cmax_mixed_effectiveness_f32(2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.702012715280253
  float status=0 value=0.7020127
  ```
- **Method:** Uses the Cmax-mixed exponential relation.

### `crossflow_cmin_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:** `rm_hx_crossflow_cmin_mixed_effectiveness` and `rm_hx_crossflow_cmin_mixed_effectiveness_f32`:

  ```c
  int32_t rm_hx_crossflow_cmin_mixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_cmin_mixed_effectiveness_f32(float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_cmin_mixed_effectiveness(2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_cmin_mixed_effectiveness_f32(2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.71754643614946
  float status=0 value=0.7175465
  ```
- **Method:** Uses the Cmin-mixed exponential relation.

### `crossflow_both_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:** `rm_hx_crossflow_both_mixed_effectiveness` and `rm_hx_crossflow_both_mixed_effectiveness_f32`:

  ```c
  int32_t rm_hx_crossflow_both_mixed_effectiveness(double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_both_mixed_effectiveness_f32(float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_both_mixed_effectiveness(2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_both_mixed_effectiveness_f32(2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.690843424922613
  float status=0 value=0.6908435
  ```
- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### `counterflow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:** `rm_hx_counterflow_ntu` and `rm_hx_counterflow_ntu_f32`:

  ```c
  int32_t rm_hx_counterflow_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_counterflow_ntu_f32(float effectiveness, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is 1.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_counterflow_ntu(0.6, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_counterflow_ntu_f32(0.6f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=1.11923157587085
  float status=0 value=1.119232
  ```
- **Method:** Uses the inverse counterflow relation with a logarithm.

### `parallel_flow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:** `rm_hx_parallel_flow_ntu` and `rm_hx_parallel_flow_ntu_f32`:

  ```c
  int32_t rm_hx_parallel_flow_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_parallel_flow_ntu_f32(float effectiveness, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above `1 / (1 + cr)`.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_parallel_flow_ntu(0.6, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_parallel_flow_ntu_f32(0.6f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=1.5350567286627
  float status=0 value=1.535057
  ```
- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `phase_change_ntu`

- **In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:** `rm_hx_phase_change_ntu` and `rm_hx_phase_change_ntu_f32`:

  ```c
  int32_t rm_hx_phase_change_ntu(double effectiveness, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_phase_change_ntu_f32(float effectiveness, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is 1.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_phase_change_ntu(0.6, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_phase_change_ntu_f32(0.6f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.916290731874155
  float status=0 value=0.9162908
  ```
- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `shell_tube_ntu`

- **In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:** `rm_hx_shell_tube_ntu` and `rm_hx_shell_tube_ntu_f32`:

  ```c
  int32_t rm_hx_shell_tube_ntu(double effectiveness, double cr, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_tube_ntu_f32(float effectiveness, float cr, uint32_t shell_passes, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `shell_passes` | `uint32_t` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_tube_ntu(0.6, 0.5, 2, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_shell_tube_ntu_f32(0.6f, 0.5f, 2, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=1.15002323527969
  float status=0 value=1.150023
  ```
- **Method:** Undoes the shell combination and then the one-shell relation.

### `crossflow_unmixed_ntu`

- **In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:** `rm_hx_crossflow_unmixed_ntu` and `rm_hx_crossflow_unmixed_ntu_f32`:

  ```c
  int32_t rm_hx_crossflow_unmixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_unmixed_ntu_f32(float effectiveness, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_unmixed_ntu(0.6, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_unmixed_ntu_f32(0.6f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=1.20487786037976
  float status=0 value=1.204878
  ```
- **Method:** Solves the exact forward series for NTU within its input limit.

### `crossflow_cmax_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `rm_hx_crossflow_cmax_mixed_ntu` and `rm_hx_crossflow_cmax_mixed_ntu_f32`:

  ```c
  int32_t rm_hx_crossflow_cmax_mixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_cmax_mixed_ntu_f32(float effectiveness, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_cmax_mixed_ntu(0.6, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_cmax_mixed_ntu_f32(0.6f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=1.24949292847996
  float status=0 value=1.249493
  ```
- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `crossflow_cmin_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:** `rm_hx_crossflow_cmin_mixed_ntu` and `rm_hx_crossflow_cmin_mixed_ntu_f32`:

  ```c
  int32_t rm_hx_crossflow_cmin_mixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_cmin_mixed_ntu_f32(float effectiveness, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_cmin_mixed_ntu(0.6, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_cmin_mixed_ntu_f32(0.6f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=1.22551503270248
  float status=0 value=1.225515
  ```
- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `crossflow_both_mixed_ntu`

- **In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:** `rm_hx_crossflow_both_mixed_ntu` and `rm_hx_crossflow_both_mixed_ntu_f32`:

  ```c
  int32_t rm_hx_crossflow_both_mixed_ntu(double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_both_mixed_ntu_f32(float effectiveness, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_crossflow_both_mixed_ntu(0.5, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_crossflow_both_mixed_ntu_f32(0.5f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.861161406280766
  float status=0 value=0.8611615
  ```
- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `crossflow_both_mixed_peak`

- **In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:** `rm_hx_crossflow_both_mixed_peak` and `rm_hx_crossflow_both_mixed_peak_f32`:

  ```c
  int32_t rm_hx_crossflow_both_mixed_peak(double cr, rm_hx_peak *out, rm_hx_error_detail *detail);
  int32_t rm_hx_crossflow_both_mixed_peak_f32(float cr, rm_hx_peak_f32 *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `rm_hx_peak *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** written to `out` as an `rm_hx_peak` (`float` fields for `_f32`). Fields in order:

  - `ntu` (no unit): NTU at the peak
  - `effectiveness` (no unit): effectiveness at the peak
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The capacity ratio is zero, or the solver reaches its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  rm_hx_peak peak;
  int32_t status = rm_hx_crossflow_both_mixed_peak(0.5, &peak, NULL);
  printf("double status=%d ntu=%.15g effectiveness=%.15g\n", (int)status, (double)peak.ntu, (double)peak.effectiveness);
  rm_hx_peak_f32 peak_f32;
  int32_t status_f32 = rm_hx_crossflow_both_mixed_peak_f32(0.5f, &peak_f32, NULL);
  printf("float status=%d ntu=%.7g effectiveness=%.7g\n", (int)status_f32, (double)peak_f32.ntu, (double)peak_f32.effectiveness);
  ```

  ```text
  double status=0 ntu=4.1027648485384 effectiveness=0.74248552406383
  float status=0 ntu=4.102765 effectiveness=0.7424855
  ```
- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `series_counterflow_effectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

- **Call:** `rm_hx_series_counterflow_effectiveness` and `rm_hx_series_counterflow_effectiveness_f32`:

  ```c
  int32_t rm_hx_series_counterflow_effectiveness(double unit_effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_series_counterflow_effectiveness_f32(float unit_effectiveness, float cr, uint32_t units, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit_effectiveness` | `double` or `float` | no unit | one-unit effectiveness | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `uint32_t` | count, no unit | number of equal units | integer in 1..=4294967295 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness of the group, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Zero and one are accepted as limits.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_series_counterflow_effectiveness(0.5, 0.5, 3, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_series_counterflow_effectiveness_f32(0.5f, 0.5f, 3, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.826086956521739
  float status=0 value=0.8260869
  ```
- **Method:** Uses the counterflow series combination.

### `series_counterflow_unit_effectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

- **Call:** `rm_hx_series_counterflow_unit_effectiveness` and `rm_hx_series_counterflow_unit_effectiveness_f32`:

  ```c
  int32_t rm_hx_series_counterflow_unit_effectiveness(double effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_series_counterflow_unit_effectiveness_f32(float effectiveness, float cr, uint32_t units, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | whole-group effectiveness | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `uint32_t` | count, no unit | number of equal units | integer in 1..=4294967295 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness of one unit, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Zero and one are accepted as limits.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_series_counterflow_unit_effectiveness(0.8, 0.5, 3, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_series_counterflow_unit_effectiveness_f32(0.8f, 0.5f, 3, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.469355024659894
  float status=0 value=0.469355
  ```
- **Method:** Uses the counterflow series combination in reverse.

### `series_parallel_effectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

- **Call:** `rm_hx_series_parallel_effectiveness` and `rm_hx_series_parallel_effectiveness_f32`:

  ```c
  int32_t rm_hx_series_parallel_effectiveness(double unit_effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_series_parallel_effectiveness_f32(float unit_effectiveness, float cr, uint32_t units, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit_effectiveness` | `double` or `float` | no unit | one-unit effectiveness | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `uint32_t` | count, no unit | number of equal units | integer in 1..=4294967295 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness of the group, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Effectiveness must be below `1 / (1 + cr)`.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_series_parallel_effectiveness(0.5, 0.5, 3, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_series_parallel_effectiveness_f32(0.5f, 0.5f, 3, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.65625
  float status=0 value=0.65625
  ```
- **Method:** Uses the parallel series combination.

### `series_parallel_unit_effectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

- **Call:** `rm_hx_series_parallel_unit_effectiveness` and `rm_hx_series_parallel_unit_effectiveness_f32`:

  ```c
  int32_t rm_hx_series_parallel_unit_effectiveness(double effectiveness, double cr, uint32_t units, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_series_parallel_unit_effectiveness_f32(float effectiveness, float cr, uint32_t units, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `double` or `float` | no unit | whole-group effectiveness | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `uint32_t` | count, no unit | number of equal units | integer in 1..=4294967295 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness of one unit, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Effectiveness must be below `1 / (1 + cr)`.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_series_parallel_unit_effectiveness(0.5, 0.5, 3, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_series_parallel_unit_effectiveness_f32(0.5f, 0.5f, 3, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.246692983368376
  float status=0 value=0.246693
  ```
- **Method:** Uses the parallel series combination in reverse.

### `counterflow_temperatures_at`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

- **Call:** `rm_hx_counterflow_temperatures_at` and `rm_hx_counterflow_temperatures_at_f32`:

  ```c
  int32_t rm_hx_counterflow_temperatures_at(double t_hot_in, double t_cold_in, double c_hot, double c_cold, double ua, double z, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_counterflow_temperatures_at_f32(float t_hot_in, float t_cold_in, float c_hot, float c_cold, float ua, float z, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `double` or `float` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `double` or `float` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `double` or `float` | W/K | exchanger conductance | finite and at least 0 |
  | `z` | `double` or `float` | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** written to `out` as an array of two scalars (`float` fields for `_f32`). Fields in order:

  - `out[0]` (input temperature unit): hot stream temperature at the position
  - `out[1]` (input temperature unit): cold stream temperature at the position
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The rating calculation can also fail; all its input rules apply.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out[2];
  int32_t status = rm_hx_counterflow_temperatures_at(100.0, 20.0, 2.0, 3.0, 2.0, 0.5, out, NULL);
  printf("double status=%d hot=%.15g cold=%.15g\n", (int)status, (double)out[0], (double)out[1]);
  float out_f32[2];
  int32_t status_f32 = rm_hx_counterflow_temperatures_at_f32(100.0f, 20.0f, 2.0f, 3.0f, 2.0f, 0.5f, out_f32, NULL);
  printf("float status=%d hot=%.7g cold=%.7g\n", (int)status_f32, (double)out_f32[0], (double)out_f32[1]);
  ```

  ```text
  double status=0 hot=76.4863698297654 cold=33.2692388166268
  float status=0 hot=76.48637 cold=33.26924
  ```
- **Method:** Uses the rating result and the temperature profile for counterflow.

### `parallel_flow_temperatures_at`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

- **Call:** `rm_hx_parallel_flow_temperatures_at` and `rm_hx_parallel_flow_temperatures_at_f32`:

  ```c
  int32_t rm_hx_parallel_flow_temperatures_at(double t_hot_in, double t_cold_in, double c_hot, double c_cold, double ua, double z, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_parallel_flow_temperatures_at_f32(float t_hot_in, float t_cold_in, float c_hot, float c_cold, float ua, float z, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `double` or `float` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `double` or `float` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `double` or `float` | W/K | exchanger conductance | finite and at least 0 |
  | `z` | `double` or `float` | no unit | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** written to `out` as an array of two scalars (`float` fields for `_f32`). Fields in order:

  - `out[0]` (input temperature unit): hot stream temperature at the position
  - `out[1]` (input temperature unit): cold stream temperature at the position
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The rating calculation can also fail; all its input rules apply.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out[2];
  int32_t status = rm_hx_parallel_flow_temperatures_at(100.0, 20.0, 2.0, 3.0, 2.0, 0.5, out, NULL);
  printf("double status=%d hot=%.15g cold=%.15g\n", (int)status, (double)out[0], (double)out[1]);
  float out_f32[2];
  int32_t status_f32 = rm_hx_parallel_flow_temperatures_at_f32(100.0f, 20.0f, 2.0f, 3.0f, 2.0f, 0.5f, out_f32, NULL);
  printf("float status=%d hot=%.7g cold=%.7g\n", (int)status_f32, (double)out_f32[0], (double)out_f32[1]);
  ```

  ```text
  double status=0 hot=72.8607140083398 cold=38.0928573277735
  float status=0 hot=72.86072 cold=38.09286
  ```
- **Method:** Uses the rating result and the temperature profile for parallel flow.

### `log_mean_temperature_difference`

- **In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:** `rm_hx_log_mean_temperature_difference` and `rm_hx_log_mean_temperature_difference_f32`:

  ```c
  int32_t rm_hx_log_mean_temperature_difference(double dt_a, double dt_b, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_log_mean_temperature_difference_f32(float dt_a, float dt_b, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dt_a` | `double` or `float` | K or °C difference | first end difference | finite and greater than 0 |
  | `dt_b` | `double` or `float` | same difference unit | second end difference | finite and greater than 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. The log mean temperature difference, in the input difference unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_log_mean_temperature_difference(60.0, 30.0, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_log_mean_temperature_difference_f32(60.0f, 30.0f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=43.2808512266689
  float status=0 value=43.28085
  ```
- **Method:** Uses a logarithmic mean with a separate form for equal differences.

### `counterflow_lmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

- **Call:** `rm_hx_counterflow_lmtd` and `rm_hx_counterflow_lmtd_f32`:

  ```c
  int32_t rm_hx_counterflow_lmtd(double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_counterflow_lmtd_f32(float t_hot_in, float t_hot_out, float t_cold_in, float t_cold_out, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `double` or `float` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `double` or `float` | same temperature unit | cold outlet temperature | any finite value |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. LMTD in K or °C difference.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_counterflow_lmtd(150.0, 100.0, 40.0, 90.0, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_counterflow_lmtd_f32(150.0f, 100.0f, 40.0f, 90.0f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=60
  float status=0 value=60
  ```
- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `parallel_flow_lmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

- **Call:** `rm_hx_parallel_flow_lmtd` and `rm_hx_parallel_flow_lmtd_f32`:

  ```c
  int32_t rm_hx_parallel_flow_lmtd(double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_parallel_flow_lmtd_f32(float t_hot_in, float t_hot_out, float t_cold_in, float t_cold_out, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `double` or `float` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `double` or `float` | same temperature unit | cold outlet temperature | any finite value |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. LMTD in K or °C difference.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_parallel_flow_lmtd(150.0, 100.0, 40.0, 90.0, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_parallel_flow_lmtd_f32(150.0f, 100.0f, 40.0f, 90.0f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=41.7032391424246
  float status=0 value=41.70324
  ```
- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `p_and_r`

- **In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

- **Call:** `rm_hx_p_and_r` and `rm_hx_p_and_r_f32`:

  ```c
  int32_t rm_hx_p_and_r(double t_in, double t_out, double t_other_in, double t_other_out, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_p_and_r_f32(float t_in, float t_out, float t_other_in, float t_other_out, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_in` | `double` or `float` | °C or K | chosen stream inlet | any finite value |
  | `t_out` | `double` or `float` | same temperature unit | chosen stream outlet | any finite value |
  | `t_other_in` | `double` or `float` | same temperature unit | other stream inlet | any finite value |
  | `t_other_out` | `double` or `float` | same temperature unit | other stream outlet | any finite value |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** written to `out` as an array of two scalars (`float` fields for `_f32`). Fields in order:

  - `out[0]` (no unit): temperature effectiveness P
  - `out[1]` (no unit): capacity ratio R
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out[2];
  int32_t status = rm_hx_p_and_r(40.0, 90.0, 150.0, 100.0, out, NULL);
  printf("double status=%d p=%.15g r=%.15g\n", (int)status, (double)out[0], (double)out[1]);
  float out_f32[2];
  int32_t status_f32 = rm_hx_p_and_r_f32(40.0f, 90.0f, 150.0f, 100.0f, out_f32, NULL);
  printf("float status=%d p=%.7g r=%.7g\n", (int)status_f32, (double)out_f32[0], (double)out_f32[1]);
  ```

  ```text
  double status=0 p=0.454545454545455 r=1
  float status=0 p=0.4545455 r=1
  ```
- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `mean_temperature_difference`

- **In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

- **Call:** `rm_hx_mean_temperature_difference` and `rm_hx_mean_temperature_difference_f32`:

  ```c
  int32_t rm_hx_mean_temperature_difference(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_mean_temperature_difference_f32(int32_t arrangement, uint32_t shell_passes, float t_hot_in, float t_hot_out, float t_cold_in, float t_cold_out, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `int32_t` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `uint32_t` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `double` or `float` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `double` or `float` | same temperature unit | cold outlet temperature | any finite value |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. The corrected mean temperature difference in K or °C difference.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_mean_temperature_difference(0, 0, 150.0, 100.0, 40.0, 90.0, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_mean_temperature_difference_f32(0, 0, 150.0f, 100.0f, 40.0f, 90.0f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=60
  float status=0 value=60
  ```
- **Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### `ua_from_temperatures`

- **In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

- **Call:** `rm_hx_ua_from_temperatures` and `rm_hx_ua_from_temperatures_f32`:

  ```c
  int32_t rm_hx_ua_from_temperatures(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_hot_out, double t_cold_in, double t_cold_out, double duty, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_ua_from_temperatures_f32(int32_t arrangement, uint32_t shell_passes, float t_hot_in, float t_hot_out, float t_cold_in, float t_cold_out, float duty, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `int32_t` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `uint32_t` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `double` or `float` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `double` or `float` | same temperature unit | cold outlet temperature | any finite value |
  | `duty` | `double` or `float` | W | heat to move per second | finite and at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Conductance in W/K.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_ua_from_temperatures(0, 0, 150.0, 100.0, 40.0, 90.0, 1000.0, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_ua_from_temperatures_f32(0, 0, 150.0f, 100.0f, 40.0f, 90.0f, 1000.0f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=16.6666666666667
  float status=0 value=16.66667
  ```
- **Method:** Divides duty by the corrected mean temperature difference.

### `shell_tube_correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:** `rm_hx_shell_tube_correction_factor` and `rm_hx_shell_tube_correction_factor_f32`:

  ```c
  int32_t rm_hx_shell_tube_correction_factor(double p, double r, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_tube_correction_factor_f32(float p, float r, uint32_t shell_passes, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | chosen stream temperature ratio P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | ratio R of the stream temperature changes | finite and at least 0 |
  | `shell_passes` | `uint32_t` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Correction factor F, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_tube_correction_factor(0.3, 0.8, 1, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_shell_tube_correction_factor_f32(0.3f, 0.8f, 1, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.977026634249222
  float status=0 value=0.9770265
  ```
- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `shell_tube_max_p`

- **In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:** `rm_hx_shell_tube_max_p` and `rm_hx_shell_tube_max_p_f32`:

  ```c
  int32_t rm_hx_shell_tube_max_p(double r, uint32_t shell_passes, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_tube_max_p_f32(float r, uint32_t shell_passes, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `double` or `float` | no unit | ratio R of the stream temperature changes | finite and at least 0 |
  | `shell_passes` | `uint32_t` | no unit | number of equal casings | whole number; at least 1 for shell and tube, else 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. The limiting P, with no unit; use a smaller P when R is positive.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_tube_max_p(0.8, 1, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_shell_tube_max_p_f32(0.8f, 1, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.649218940641788
  float status=0 value=0.6492189
  ```
- **Method:** Finds the one-shell limit and combines the equal shells.

### `correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:** `rm_hx_correction_factor` and `rm_hx_correction_factor_f32`:

  ```c
  int32_t rm_hx_correction_factor(int32_t arrangement, uint32_t shell_passes, double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_correction_factor_f32(int32_t arrangement, uint32_t shell_passes, float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `int32_t` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `uint32_t` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `p` | `double` or `float` | no unit | chosen stream temperature ratio P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | ratio R of the stream temperature changes | finite and at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Correction factor F, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_correction_factor(2, 1, 0.3, 0.8, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_correction_factor_f32(2, 1, 0.3f, 0.8f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.977026634249222
  float status=0 value=0.9770265
  ```
- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### `effectiveness`

- **In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:** `rm_hx_effectiveness` and `rm_hx_effectiveness_f32`:

  ```c
  int32_t rm_hx_effectiveness(int32_t arrangement, uint32_t shell_passes, double ntu, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_effectiveness_f32(int32_t arrangement, uint32_t shell_passes, float ntu, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `int32_t` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `uint32_t` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `ntu` | `double` or `float` | no unit | exchanger size as NTU | finite and at least 0 |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Effectiveness, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-unmixed crossflow needs NTU at most 1000000.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_effectiveness(0, 0, 2.0, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_effectiveness_f32(0, 0, 2.0f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=0.774600326439436
  float status=0 value=0.7746003
  ```
- **Method:** Calls the effectiveness function for the selected arrangement.

### `rate`

- **In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

- **Call:** `rm_hx_rate` and `rm_hx_rate_f32`:

  ```c
  int32_t rm_hx_rate(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_cold_in, double c_hot, double c_cold, double ua, rm_hx_rating *out, rm_hx_error_detail *detail);
  int32_t rm_hx_rate_f32(int32_t arrangement, uint32_t shell_passes, float t_hot_in, float t_cold_in, float c_hot, float c_cold, float ua, rm_hx_rating_f32 *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `int32_t` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `uint32_t` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `double` or `float` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `double` or `float` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `double` or `float` | W/K | exchanger conductance | finite and at least 0 |
  | `out` | `rm_hx_rating *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** written to `out` as an `rm_hx_rating` (`float` fields for `_f32`). Fields in order:

  - `duty` (W (capacity rate times temperature unit)): heat moved per second
  - `t_hot_out` (input temperature unit): hot outlet temperature
  - `t_cold_out` (input temperature unit): cold outlet temperature
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  rm_hx_rating rating;
  int32_t status = rm_hx_rate(0, 0, 100.0, 20.0, 2.0, 3.0, 2.0, &rating, NULL);
  printf("double status=%d duty=%.15g t_hot_out=%.15g t_cold_out=%.15g\n", (int)status, (double)rating.duty, (double)rating.t_hot_out, (double)rating.t_cold_out);
  rm_hx_rating_f32 rating_f32;
  int32_t status_f32 = rm_hx_rate_f32(0, 0, 100.0f, 20.0f, 2.0f, 3.0f, 2.0f, &rating_f32, NULL);
  printf("float status=%d duty=%.7g t_hot_out=%.7g t_cold_out=%.7g\n", (int)status_f32, (double)rating_f32.duty, (double)rating_f32.t_hot_out, (double)rating_f32.t_cold_out);
  ```

  ```text
  double status=0 duty=86.8349767903495 t_hot_out=56.5825116048252 t_cold_out=48.9449922634498
  float status=0 duty=86.83498 t_hot_out=56.58251 t_cold_out=48.94499
  ```
- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `ntu`

- **In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:** `rm_hx_ntu` and `rm_hx_ntu_f32`:

  ```c
  int32_t rm_hx_ntu(int32_t arrangement, uint32_t shell_passes, double effectiveness, double cr, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_ntu_f32(int32_t arrangement, uint32_t shell_passes, float effectiveness, float cr, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `int32_t` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `uint32_t` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `effectiveness` | `double` or `float` | no unit | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `double` or `float` | no unit | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. NTU, with no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_ntu(0, 0, 0.6, 0.5, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_ntu_f32(0, 0, 0.6f, 0.5f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=1.11923157587085
  float status=0 value=1.119232
  ```
- **Method:** Calls the inverse function for the selected arrangement.

### `size_ua`

- **In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

- **Call:** `rm_hx_size_ua` and `rm_hx_size_ua_f32`:

  ```c
  int32_t rm_hx_size_ua(int32_t arrangement, uint32_t shell_passes, double t_hot_in, double t_cold_in, double c_hot, double c_cold, double duty, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_size_ua_f32(int32_t arrangement, uint32_t shell_passes, float t_hot_in, float t_cold_in, float c_hot, float c_cold, float duty, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `int32_t` | no unit | flow arrangement code (see Arrangement codes) | whole number 0 to 6 |
  | `shell_passes` | `uint32_t` | no unit | number of shell passes | whole number; at least 1 for shell and tube, else 0 |
  | `t_hot_in` | `double` or `float` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `double` or `float` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `double` or `float` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `double` or `float` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `duty` | `double` or `float` | W | heat to move per second | finite and at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. Conductance in W/K.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_convergence`: The solver did not reach an answer. Move the inputs away from the limits of their ranges.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - Also: Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the first call is double precision, the second call is single precision.

  ```c
  double out;
  int32_t status = rm_hx_size_ua(0, 0, 100.0, 20.0, 2.0, 3.0, 100.0, &out, NULL);
  printf("double status=%d value=%.15g\n", (int)status, (double)out);
  float out_f32;
  int32_t status_f32 = rm_hx_size_ua_f32(0, 0, 100.0f, 20.0f, 2.0f, 3.0f, 100.0f, &out_f32, NULL);
  printf("float status=%d value=%.7g\n", (int)status_f32, (double)out_f32);
  ```

  ```text
  double status=0 value=2.65099651367424
  float status=0 value=2.650996
  ```
- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### `shell_f_p`

- **In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

- **Call:** `rm_hx_shell_f_p` and `rm_hx_shell_f_p_f32`:

  ```c
  int32_t rm_hx_shell_f_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_f_p_f32(float ntu1, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `double` or `float` | no unit | UA / Cs, shell-side heat capacity rate | finite, at least 0 |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 (may exceed 1) |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. P, no unit, in [0, min(1, 1/r)].
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_f_p(1.0, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.564733
  ```
- **Method:** Counterflow relation at ntu1 and r.

### `shell_f_ntu1`

- **In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

- **Call:** `rm_hx_shell_f_ntu1` and `rm_hx_shell_f_ntu1_f32`:

  ```c
  int32_t rm_hx_shell_f_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_f_ntu1_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | requested P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. ntu1, no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_f_ntu1(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.575364
  ```
- **Method:** Inverse counterflow relation.

### `shell_f_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

- **Call:** `rm_hx_shell_f_correction_factor` and `rm_hx_shell_f_correction_factor_f32`:

  ```c
  int32_t rm_hx_shell_f_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_f_correction_factor_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. F, no unit; always 1.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_f_correction_factor(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=1.000000
  ```
- **Method:** Checks the range, then returns 1.

### `shell_j_p`

- **In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

- **Call:** `rm_hx_shell_j_p` and `rm_hx_shell_j_p_f32`:

  ```c
  int32_t rm_hx_shell_j_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_j_p_f32(float ntu1, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `double` or `float` | no unit | UA / Cs | finite, at least 0 |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_j_p(1.0, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.541854
  ```
- **Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### `shell_j_ntu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

- **Call:** `rm_hx_shell_j_ntu1` and `rm_hx_shell_j_ntu1_f32`:

  ```c
  int32_t rm_hx_shell_j_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_j_ntu1_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | requested P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. ntu1, no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_j_ntu1(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.591247
  ```
- **Method:** Bracketed root search on the increasing relation of shell_j_p.

### `shell_j_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

- **Call:** `rm_hx_shell_j_correction_factor` and `rm_hx_shell_j_correction_factor_f32`:

  ```c
  int32_t rm_hx_shell_j_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_j_correction_factor_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. F, no unit, in (0, 1].
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_j_correction_factor(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.973136
  ```
- **Method:** Counterflow ntu1 divided by the J ntu1.

### `shell_j2_p`

- **In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

- **Call:** `rm_hx_shell_j2_p` and `rm_hx_shell_j2_p_f32`:

  ```c
  int32_t rm_hx_shell_j2_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_j2_p_f32(float ntu1, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `double` or `float` | no unit | UA / Cs | finite, in [0, 50], with ntu1 (1 + r) at most 60 |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. P, no unit. P rises with ntu1 to a peak, then falls.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_j2_p(1.0, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.539788
  ```
- **Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### `shell_j2_ntu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

- **Call:** `rm_hx_shell_j2_ntu1` and `rm_hx_shell_j2_ntu1_f32`:

  ```c
  int32_t rm_hx_shell_j2_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_j2_ntu1_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | requested P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. ntu1, no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_j2_ntu1(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.592189
  ```
- **Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### `shell_j2_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

- **Call:** `rm_hx_shell_j2_correction_factor` and `rm_hx_shell_j2_correction_factor_f32`:

  ```c
  int32_t rm_hx_shell_j2_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_j2_correction_factor_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. F, no unit, in (0, 1].
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_j2_correction_factor(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.971589
  ```
- **Method:** Counterflow ntu1 divided by the J two-pass ntu1.

### `shell_x_p`

- **In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

- **Call:** `rm_hx_shell_x_p` and `rm_hx_shell_x_p_f32`:

  ```c
  int32_t rm_hx_shell_x_p(double ntu1, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_x_p_f32(float ntu1, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu1` | `double` or `float` | no unit | UA / Cs | finite, at least 0 |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. P, no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_x_p(1.0, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.547490
  ```
- **Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### `shell_x_ntu1`

- **In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

- **Call:** `rm_hx_shell_x_ntu1` and `rm_hx_shell_x_ntu1_f32`:

  ```c
  int32_t rm_hx_shell_x_ntu1(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_x_ntu1_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | requested P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. ntu1, no unit.
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_x_ntu1(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.588626
  ```
- **Method:** crossflow_unmixed_ntu with the same conversion.

### `shell_x_correction_factor`

- **In plain words:** Gives the correction factor of a TEMA X shell.

- **Call:** `rm_hx_shell_x_correction_factor` and `rm_hx_shell_x_correction_factor_f32`:

  ```c
  int32_t rm_hx_shell_x_correction_factor(double p, double r, double *out, rm_hx_error_detail *detail);
  int32_t rm_hx_shell_x_correction_factor_f32(float p, float r, float *out, rm_hx_error_detail *detail);
  ```
- **Inputs:**

  | Name | C type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `double` or `float` | no unit | P | finite in [0, 1] |
  | `r` | `double` or `float` | no unit | Cs / Ct | finite, at least 0 |
  | `out` | `double *` | see Result | where the result is written | not `NULL`; aligned and writable; you own it |
  | `detail` | `rm_hx_error_detail *` | - | optional error detail | may be `NULL`; if not, you own it |

- **Result:** one scalar (`double`, or `float` for `_f32`) written to `*out`. F, no unit, in (0, 1].
- **Errors:** The function returns a status; 0 is success. On an error, `*out` is not changed. The kind is `status & 255`:
  - `invalid_input`: An input is outside its limits (see the Inputs table) or is not a finite number. Correct the input that `field` names.
  - `no_value`: The result is not a finite number. Use inputs that give a finite result.
  - `null_pointer`: `out` is `NULL`. Give a pointer to writable memory.
- **Example:** the call is double precision.

  ```c
  double out;
  int32_t status = rm_hx_shell_x_correction_factor(0.4, 0.5, &out, NULL);
  printf("double status=%d value=%.6f\n", (int)status, out);
  ```

  ```text
  double status=0 value=0.977470
  ```
- **Method:** Counterflow ntu1 divided by the X ntu1.

## Errors

Status 0 means success. Any other status is `kind + 256 * (position + 1)` for a named argument at zero-based C argument `position`, or the kind alone when no argument is named.
Read the kind with `rm_hx_error_kind(status)`, which returns `status & 255`. Read the position only for a status that carries one: `status / 256 - 1`.

| Kind | Macro | Name | Meaning |
|---|---|---|---|
| 0 | `RM_HX_OK` | `ok` | Success |
| 1 | `RM_HX_INVALID_INPUT` | `invalid_input` | Input outside its limits |
| 2 | `RM_HX_NO_VALUE` | `no_value` | No finite result exists |
| 3 | `RM_HX_NO_CONVERGENCE` | `no_convergence` | The solver did not converge |
| 4 | `RM_HX_NULL_POINTER` | `null_pointer` | An output pointer is null |
| 5 | `RM_HX_PANIC` | `panic` | An internal fault |
| 6 | `RM_HX_UNKNOWN_ERROR` | `unknown_error` | An error that the library does not know |

- `rm_hx_error_kind_name(status)` returns the name in the table, or `unknown`. `rm_hx_version()` returns the version text. Both functions return static text. Do not free it.
- A successful call writes `*out`. A call with an error leaves it unchanged.
- A null `out` gives kind 4 with the position of that pointer.
- The standard build catches an internal panic and returns kind 5. The firmware build has no such catch: its panic handler loops.
- Calls may run at the same time. The library has no stored error, no lock and no shared state.

### Error detail

Every function that can fail takes `rm_hx_error_detail *detail` as its last argument.

- `NULL` is allowed. It asks for no detail.
- If it is not `NULL`, the call writes the struct once. It does not read the old contents. A success writes all zero.
- You own the struct. Use one aligned, writable struct for each call in progress, and do not overlap it with another argument. The library does not check this. You can reuse the struct after the call returns.
- `code` equals the returned status. `field` is the name of the input in error, or empty. `reason` is the cause. A null output gives the reason `the pointer is null`. A caught panic gives `the library had an internal error`.
- `field` and `reason` are NUL-terminated UTF-8 text. They are cut at a character boundary if they are too long.
- The numeric fields `expected`, `found`, `index`, `expected_value` and `found_value` are valid only when the matching bit is in `set`. No error of this version gives a number: `set` is always 0.

## Number types

| C type | Use |
|---|---|
| `double` | Temperatures, rates and all results of the plain function names (Rust f64) |
| `float` | The same values for the `_f32` names (Rust f32); about 7 decimal digits |
| `int32_t` | Arrangement code and status |
| `uint32_t` | `shell_passes` and `units`; whole numbers |

- The library has no units of its own. Give all temperatures in one unit, and capacity rates, UA and duty in one matching set, for example degrees C, W/K, W/K and W.
- NTU, `cr` (Cmin divided by Cmax), effectiveness, `p`, `r` and the correction factor are numbers with no unit. A temperature difference uses the scale of the temperature unit.
- `rm_hx_rating` has the fields `duty`, `t_hot_out` and `t_cold_out` (all `double`). `rm_hx_rating_f32` has the same fields as `float`.
- `rm_hx_peak` has the fields `ntu` and `effectiveness` (`double`). `rm_hx_peak_f32` has them as `float`.

```c
typedef struct rm_hx_rating {
    double duty;
    double t_hot_out;
    double t_cold_out;
} rm_hx_rating;
```

## Accuracy

The C library has no formulas of its own. It calls the Rust core, so each result has the same bits as the Rust result at the same precision.
The library was compared with reference values: mpmath at 70 digits, and numpy and scipy in float64. The validation report has 44 entries: 22 functions, each for f64 and f32.
The largest error in the report is 16.5 times the machine epsilon multiplied by the row scale. This is not a relative error in percent.
These numbers come from stored comparison rows. They are not a universal accuracy bound. No comparison with printed tables or with an independent heat-exchanger package was made.
The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has the full list.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md).

- The C library is in this repository. It has no package-registry release. Build it from a checkout, as the Install section shows.
- The C library supports both number formats (double and single precision). It builds as a static or a shared library.

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

## Numbers with an uncertainty

The optional header `ricemath_ht_hx_uncertain.h` adds a measured call for each function in scope. It includes the plain header and changes nothing in it. The measured call has the plain name with a `rm_ht_hx_` prefix and a `_u` suffix (`_f32_u` for single precision). The arguments keep the plain order. Each real input is one `rm_measured` with a `value` and a `std_dev`. An input that is not a real number (an arrangement code, a shell count or a unit count) keeps its place. A result struct holds one `rm_measured_out` for each field, and the error detail stays last.

| Plain call | Measured call |
|---|---|
| `rm_hx_counterflow_effectiveness(ntu, cr, &out, &detail)` | `rm_ht_hx_counterflow_effectiveness_u(ntu, cr, &out, &detail)` |
| `rm_hx_counterflow_effectiveness_f32(ntu, cr, &out, &detail)` | `rm_ht_hx_counterflow_effectiveness_f32_u(ntu, cr, &out, &detail)` |
| `rm_hx_rate(arr, passes, ..., &rating, &detail)` | `rm_ht_hx_rate_u(arr, passes, ..., &rating_u, &detail)` |

The inputs are independent. A status of 0 can still carry a warning, so read `note` after each call: 0 is nothing to report, kind 1 is `near_limit` (a limit is within two standard deviations) and kind 2 is `unavailable` (the value and `std_dev` of that output are NaN). The input position is `note / 256 - 1`. `rm_ht_hx_note_text` gives the text. A `std_dev` that is negative, infinite or NaN gives an invalid input status with the detail field `std_dev`. The output is written only when the status is 0.

The example [capi/examples/measured.c](https://github.com/ricemath/ricemath-ht-hx/blob/main/capi/examples/measured.c) calls both forms and checks `note`:

```c
#include <stdio.h>
#include "ricemath_ht_hx_uncertain.h"

int main(void) {
  rm_measured ntu = {2.0, 0.05};
  rm_measured cr = {0.5, 0.01};
  rm_measured_out e;
  double plain = 0.0;
  rm_hx_error_detail detail;
  int32_t status = rm_hx_counterflow_effectiveness(2.0, 0.5, &plain, &detail);
  if (status != 0) {
    return 1;
  }
  status = rm_ht_hx_counterflow_effectiveness_u(ntu, cr, &e, &detail);
  if (status != 0) {
    return 1;
  }
  if (e.note != RM_HT_HX_NOTE_NONE) {
    printf("note: %s\n", rm_ht_hx_note_text(e.note));
  }
  printf("plain %.6f, measured %.6f +/- %.6f\n", plain, e.value, e.std_dev);
  return e.value == plain ? 0 : 1;
}
```

For correlated inputs or the full gradient, use the lower-level form, `rm_hx_<name>_propagate` (and `_propagate_f32`). It takes `value[]` and `std_dev[]` for all real inputs in plain order, an optional row-major `corr` matrix (NULL for independent inputs), and writes `out_value`, `out_std_dev`, `out_note` and an optional `out_grad`. The measured call runs this form with independent inputs.

## Technical notes

- `capi/` is a thin C layer over the Rust crate. The calculation layer has no state and allocates nothing. The Rust crate forbids unsafe code. `capi/` uses unsafe code only at the C boundary. The C library is not published.
- The header [capi/include/ricemath_hx.h](https://github.com/ricemath/ricemath-ht-hx/blob/main/capi/include/ricemath_hx.h) is generated from the C boundary declarations. Regenerate it with `python3 -I tools/gen_capi.py`. The gate checks that it matches the generator, runs the C lint and runs the C tests.
- The status codes and names are stable for bindings, including .NET, Java, Perl and Ada.
- Layout of `rm_hx_error_detail`: 208 bytes on every target, with these byte offsets.

| Field | C type | Offset |
|---|---|---|
| `code` | `int32_t` | 0 |
| `set` | `uint32_t` | 4 |
| `expected` | `uint64_t` | 8 |
| `found` | `uint64_t` | 16 |
| `index` | `uint64_t` | 24 |
| `expected_value` | `double` | 32 |
| `found_value` | `double` | 40 |
| `field` | `char[32]` | 48 |
| `reason` | `char[128]` | 80 |

| Bit macro | Value | Valid field |
|---|---|---|
| `RM_HX_DETAIL_EXPECTED` | 1 | `expected` |
| `RM_HX_DETAIL_FOUND` | 2 | `found` |
| `RM_HX_DETAIL_INDEX` | 4 | `index` |
| `RM_HX_DETAIL_EXPECTED_VALUE` | 8 | `expected_value` |
| `RM_HX_DETAIL_FOUND_VALUE` | 16 | `found_value` |

- `rm_hx_rating` and `rm_hx_rating_f32` occupy 24 and 12 bytes, with fields at offsets 0, 8, 16 and 0, 4, 8.
- The inverse of `crossflow_both_mixed` chooses the rising branch below the peak. The approximate unmixed function uses an empirical relation.
- The gate compiles `capi/examples/example.c` against the static and the shared library and compares both outputs with the block in Quick start.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
