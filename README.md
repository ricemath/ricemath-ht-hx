# ricemath-ht-hx

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#vb)

This library helps you calculate how much heat moves between two flowing liquids or gases.
A heat exchanger is a device that moves heat from one flow to another.
The library helps you choose its size or find how warm each flow will be when it leaves.
Engineers and scientists can use these results when they design heating or cooling equipment.
For example, you can find how much cold water warms as hot water flows past it in separate pipes.
You supply the flow conditions and the ability of the device to pass heat.
The library gives numbers that your program can use.

`ricemath-ht-hx` is the Rust crate of this library. It uses the effectiveness-NTU method and the log mean temperature difference (LMTD) method.

- `no_std`: disable the default `std` feature.
- No allocation.
- No unsafe code (`#![forbid(unsafe_code)]`).
- `f32` and `f64` through the sealed `Float` trait.
- Same bits on every platform: all transcendental math uses `libm`.
- One dependency: `libm`.

## Install

```sh
cargo add ricemath-ht-hx
```

Or add this line to the `[dependencies]` of your Cargo.toml:

```toml
ricemath-ht-hx = "0.1"
```

For `no_std`, set `default-features = false`:

```toml
ricemath-ht-hx = { version = "0.1", default-features = false }
```

Supported versions and platforms:

- Rust 1.85 or later (edition 2024).
- Any platform that Rust supports, with or without the standard library.
- The crate gives the same bits on every platform.

Import the items that you use:

```rust
use ricemath_ht_hx::{Arrangement, counterflow_effectiveness, rate};
```

The same library is also in other languages:

- Rust: crates.io `ricemath-ht-hx`, releases 0.1.0 and 0.1.1 (both 2026-12-08).
- Python: PyPI `pyrmathhthx`, release 0.1.1 (2026-12-11).
- JavaScript and TypeScript: npm `@ricemath/ht-hx`, release 0.1.1 (2026-12-12).
- Go: no release yet, and `go get` does not work yet. Build from a checkout of the repository. In the `go/` folder, run `go build ./...` (see [docs/go.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/go.md)).
- C, Perl, MATLAB and Octave, and Excel: they are in the repository and in no package registry. Build the C library from a checkout with `cargo build --release -p ricemath-ht-hx-capi`. See [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md), [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md), [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md), [Excel add-in](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) and [Excel XLL add-in](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel-xll.md).

## Quick start

This program calculates the heat duty and the outlet temperatures of a balanced counterflow exchanger.

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Arrangement, rate};
    // Inlets in degrees C; capacity rates and UA in W/K.
    let rated = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
    println!("duty = {} W", rated.duty);
    println!("hot out = {} C, cold out = {} C", rated.t_hot_out, rated.t_cold_out);
    Ok(())
}
```

It prints this:

```text
duty = 80 W
hot out = 60 C, cold out = 60 C
```

This program shows an error. NTU cannot be negative.

```rust
fn main() {
    use ricemath_ht_hx::counterflow_effectiveness;
    // NTU must not be negative, so this call gives an error.
    match counterflow_effectiveness(-1.0_f64, 0.5) {
        Ok(eps) => println!("eps = {eps}"),
        Err(error) => println!("error: {error}"),
    }
}
```

It prints this:

```text
error: invalid input ntu: must be finite and at least 0
```

## Functions

All 22 functions of the first table are at the crate root. Each returns `Result<_, Error>`.
The crate has no units. The table uses W, W/K and degrees C or K as a consistent example.
Use one unit for all temperatures. Use one consistent unit system for heat rates and conductances.
A temperature difference in K has the same value as a difference in degrees C.

`Cmin` and `Cmax` are the smaller and the larger heat capacity rate (`m cp`).
`NTU = UA / Cmin`, `Cr = Cmin / Cmax`, and `eps = Q / (Cmin (Th,in - Tc,in))`.
For a correction factor, P is the temperature change of one stream divided by the inlet temperature difference.
R is the capacity rate of that stream divided by the capacity rate of the other stream. R can be more than 1.
NTU, Cr, eps, P, R and F are dimensionless.

| Function | Returns (units) | Main inputs (units) | Note |
|---|---|---|---|
| [`shell_tube_correction_factor`](#shell_tube_correction_factor) | Correction factor F (dimensionless) | P, R (dimensionless); shell_passes (count) | N shells in counterflow series; Q = UA F LMTD_counterflow. |
| [`shell_tube_max_p`](#shell_tube_max_p) | Limiting P (dimensionless) | R (dimensionless); shell_passes (count) | Upper P boundary for the correction factor. |
| [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu) | NTU (dimensionless) | eps, Cr (dimensionless) | Both streams unmixed; bounded numerical inverse. |
| [`crossflow_both_mixed_effectiveness`](#crossflow_both_mixed_effectiveness) | eps (dimensionless) | NTU, Cr (dimensionless) | Both streams mixed; has a maximum in NTU, so no inverse is provided. |
| [`crossflow_cmax_mixed_effectiveness`](#crossflow_cmax_mixed_effectiveness) | eps (dimensionless) | NTU, Cr (dimensionless) | Stream with larger capacity rate is mixed. |
| [`crossflow_cmax_mixed_ntu`](#crossflow_cmax_mixed_ntu) | NTU (dimensionless) | eps, Cr (dimensionless) | Inverse for the Cmax-mixed arrangement. |
| [`crossflow_cmin_mixed_effectiveness`](#crossflow_cmin_mixed_effectiveness) | eps (dimensionless) | NTU, Cr (dimensionless) | Stream with smaller capacity rate is mixed. |
| [`crossflow_cmin_mixed_ntu`](#crossflow_cmin_mixed_ntu) | NTU (dimensionless) | eps, Cr (dimensionless) | Inverse for the Cmin-mixed arrangement. |
| [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness) | eps (dimensionless) | NTU, Cr (dimensionless) | Exact series; NTU must not exceed 1e6. |
| [`counterflow_effectiveness`](#counterflow_effectiveness) | eps (dimensionless) | NTU, Cr (dimensionless) | Opposing flow directions; handles Cr = 1. |
| [`parallel_flow_effectiveness`](#parallel_flow_effectiveness) | eps (dimensionless) | NTU, Cr (dimensionless) | Same flow direction; limiting eps = 1 / (1 + Cr). |
| [`phase_change_effectiveness`](#phase_change_effectiveness) | eps (dimensionless) | NTU (dimensionless) | Cr = 0: condenser or evaporator. |
| [`counterflow_ntu`](#counterflow_ntu) | NTU (dimensionless) | eps, Cr (dimensionless) | Counterflow inverse; eps must be below 1. |
| [`parallel_flow_ntu`](#parallel_flow_ntu) | NTU (dimensionless) | eps, Cr (dimensionless) | Parallel-flow inverse; eps must be below 1 / (1 + Cr). |
| [`phase_change_ntu`](#phase_change_ntu) | NTU (dimensionless) | eps (dimensionless) | Cr = 0 inverse; eps must be below 1. |
| [`counterflow_lmtd`](#counterflow_lmtd) | LMTD (K) | t_hot_in, t_hot_out, t_cold_in, t_cold_out (degrees C or K) | Uses opposing end temperature differences. |
| [`log_mean_temperature_difference`](#log_mean_temperature_difference) | LMTD (K) | dt_a, dt_b (K) | Log mean of two positive end differences; equal differences are supported. |
| [`parallel_flow_lmtd`](#parallel_flow_lmtd) | LMTD (K) | t_hot_in, t_hot_out, t_cold_in, t_cold_out (degrees C or K) | Uses inlet and outlet temperature differences. |
| [`effectiveness`](#effectiveness) | eps (dimensionless) | Arrangement; NTU, Cr (dimensionless) | Dispatches to the selected arrangement. |
| [`rate`](#rate) | Rating: duty (W), t_hot_out and t_cold_out (degrees C or K) | Arrangement; inlet temperatures (degrees C or K); c_hot, c_cold, ua (W/K) | Energy balance from inlet conditions and UA. |
| [`shell_tube_effectiveness`](#shell_tube_effectiveness) | eps (dimensionless) | NTU, Cr (dimensionless); shell_passes (count) | N shells in counterflow series; each has 1 shell pass and 2, 4, ... tube passes. |
| [`shell_tube_ntu`](#shell_tube_ntu) | NTU (dimensionless) | eps, Cr (dimensionless); shell_passes (count) | Inverse of the N-shell relation; target must be below its limit. |

More functions are in modules of the crate, and the `Float` trait has methods:

- [`crossflow_unmixed_effectiveness_approx`](#crossflow_unmixed_effectiveness_approx): `ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx`.
- [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu): `ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu`.
- [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak): `ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak`.
- [`series_counterflow_effectiveness`](#series_counterflow_effectiveness): `ricemath_ht_hx::shell_tube::series_counterflow_effectiveness`.
- [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness): `ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness`.
- [`series_parallel_effectiveness`](#series_parallel_effectiveness): `ricemath_ht_hx::shell_tube::series_parallel_effectiveness`.
- [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness): `ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness`.
- [`counterflow_temperatures_at`](#counterflow_temperatures_at): `ricemath_ht_hx::flow::counterflow_temperatures_at`.
- [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at): `ricemath_ht_hx::flow::parallel_flow_temperatures_at`.
- [`p_and_r`](#p_and_r): `ricemath_ht_hx::lmtd::p_and_r`.
- [`mean_temperature_difference`](#mean_temperature_difference): `ricemath_ht_hx::lmtd::mean_temperature_difference`.
- [`ua_from_temperatures`](#ua_from_temperatures): `ricemath_ht_hx::lmtd::ua_from_temperatures`.
- [`correction_factor`](#correction_factor): `ricemath_ht_hx::correction::correction_factor`.
- [`ntu`](#ntu): `ricemath_ht_hx::rating::ntu`.
- [`size_ua`](#size_ua): `ricemath_ht_hx::rating::size_ua`.
- [`from_f64`](#from_f64): a method of the `Float` trait.
- [`to_f64`](#to_f64): a method of the `Float` trait.
- [`abs`](#abs): a method of the `Float` trait.
- [`min`](#min): a method of the `Float` trait.
- [`max`](#max): a method of the `Float` trait.
- [`sqrt`](#sqrt): a method of the `Float` trait.
- [`exp`](#exp): a method of the `Float` trait.
- [`exp_m1`](#exp_m1): a method of the `Float` trait.
- [`ln`](#ln): a method of the `Float` trait.
- [`ln_1p`](#ln_1p): a method of the `Float` trait.
- [`is_nan`](#is_nan): a method of the `Float` trait.
- [`is_finite`](#is_finite): a method of the `Float` trait.

**What you can calculate**

- [Effectiveness from NTU](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/effectiveness-from-ntu.md) for counterflow, parallel flow and phase change.
- [NTU from effectiveness](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/ntu-from-effectiveness.md) to size an exchanger.
- [Shell-and-tube effectiveness](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/shell-and-tube-effectiveness.md) for N shells in counterflow series.
- [Crossflow effectiveness](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/crossflow-effectiveness.md) for unmixed, one-mixed and both-mixed streams.
- [Log mean temperature difference](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/log-mean-temperature-difference.md) from end differences or four end temperatures.
- [Shell-and-tube LMTD correction factor](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/shell-and-tube-lmtd-correction-factor.md) from P and R.
- [Heat duty and outlet temperatures](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/heat-exchanger-duty-and-outlet-temperatures.md) from inlet conditions and UA.

Release 0.1 has no plate correlations (Nusselt number and friction factor of chevron plates): they are absent.
For a plate exchanger in counterflow, use `counterflow_effectiveness` and `counterflow_ntu`; for a plate exchanger in parallel flow, use `parallel_flow_effectiveness` and `parallel_flow_ntu`.

Release 0.1 has no plate correlations (Nusselt number and friction factor of chevron plates): they are absent.
For a plate exchanger in counterflow, use `counterflow_effectiveness` and `counterflow_ntu`; for a plate exchanger in parallel flow, use `parallel_flow_effectiveness` and `parallel_flow_ntu`.

The [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/index.md) helps you choose a calculation.
The [API source](https://github.com/ricemath/ricemath-ht-hx/blob/main/src/lib.rs) has the full documentation.

Each section below documents `f32` and `f64` together: the type `T` is one of them.

### `counterflow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:**

  ```rust
  pub fn counterflow_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::counterflow_effectiveness;
  let result = counterflow_effectiveness(1.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.5647334016064162
  ```

- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `parallel_flow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:**

  ```rust
  pub fn parallel_flow_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::parallel_flow_effectiveness;
  let result = parallel_flow_effectiveness(1.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.5179132265677134
  ```

- **Method:** Uses the parallel-flow exponential relation.

### `phase_change_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:**

  ```rust
  pub fn phase_change_effectiveness<T: Float>(ntu: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::phase_change_effectiveness;
  let result = phase_change_effectiveness(2.0_f64)?;
  println!("{result:?}");
  ```

  ```text
  0.8646647167633873
  ```

- **Method:** Uses the zero-capacity-ratio exponential relation.

### `shell_tube_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:**

  ```rust
  pub fn shell_tube_effectiveness<T: Float>(ntu: T, cr: T, shell_passes: u32) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `shell_passes` | `u32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube_effectiveness;
  let result = shell_tube_effectiveness(2.0_f64, 0.5, 2)?;
  println!("{result:?}");
  ```

  ```text
  0.7522272005876949
  ```

- **Method:** Computes one shell and combines equal shells in counterflow series.

### `crossflow_unmixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:**

  ```rust
  pub fn crossflow_unmixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite in [0, 1000000] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_unmixed_effectiveness;
  let result = crossflow_unmixed_effectiveness(2.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.7324092524821475
  ```

- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `crossflow_unmixed_effectiveness_approx`

- **In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:**

  ```rust
  pub fn crossflow_unmixed_effectiveness_approx<T: Float>(ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
  let result = crossflow_unmixed_effectiveness_approx(2.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.7387584625420099
  ```

- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `crossflow_cmax_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:**

  ```rust
  pub fn crossflow_cmax_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_cmax_mixed_effectiveness;
  let result = crossflow_cmax_mixed_effectiveness(2.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.7020127152802531
  ```

- **Method:** Uses the Cmax-mixed exponential relation.

### `crossflow_cmin_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:**

  ```rust
  pub fn crossflow_cmin_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_cmin_mixed_effectiveness;
  let result = crossflow_cmin_mixed_effectiveness(2.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.7175464361494597
  ```

- **Method:** Uses the Cmin-mixed exponential relation.

### `crossflow_both_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:**

  ```rust
  pub fn crossflow_both_mixed_effectiveness<T: Float>(ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_both_mixed_effectiveness;
  let result = crossflow_both_mixed_effectiveness(2.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.6908434249226126
  ```

- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

### `counterflow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:**

  ```rust
  pub fn counterflow_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The requested effectiveness is 1.
- **Example:**

  ```rust
  use ricemath_ht_hx::counterflow_ntu;
  let result = counterflow_ntu(0.6_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  1.1192315758708453
  ```

- **Method:** Uses the inverse counterflow relation with a logarithm.

### `parallel_flow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:**

  ```rust
  pub fn parallel_flow_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The requested effectiveness is at or above `1 / (1 + cr)`.
- **Example:**

  ```rust
  use ricemath_ht_hx::parallel_flow_ntu;
  let result = parallel_flow_ntu(0.5_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.9241962407465937
  ```

- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `phase_change_ntu`

- **In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:**

  ```rust
  pub fn phase_change_ntu<T: Float>(effectiveness: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The requested effectiveness is 1.
- **Example:**

  ```rust
  use ricemath_ht_hx::phase_change_ntu;
  let result = phase_change_ntu(0.8_f64)?;
  println!("{result:?}");
  ```

  ```text
  1.6094379124341005
  ```

- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `shell_tube_ntu`

- **In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:**

  ```rust
  pub fn shell_tube_ntu<T: Float>(effectiveness: T, cr: T, shell_passes: u32) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `shell_passes` | `u32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube_ntu;
  let result = shell_tube_ntu(0.6_f64, 0.5, 2)?;
  println!("{result:?}");
  ```

  ```text
  1.1500232352796877
  ```

- **Method:** Undoes the shell combination and then the one-shell relation.

### `crossflow_unmixed_ntu`

- **In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:**

  ```rust
  pub fn crossflow_unmixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_unmixed_ntu;
  let result = crossflow_unmixed_ntu(0.6_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  1.2048778603797647
  ```

- **Method:** Solves the exact forward series for NTU within its input limit.

### `crossflow_cmax_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:**

  ```rust
  pub fn crossflow_cmax_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_cmax_mixed_ntu;
  let result = crossflow_cmax_mixed_ntu(0.6_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  1.2494929284799574
  ```

- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `crossflow_cmin_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:**

  ```rust
  pub fn crossflow_cmin_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_cmin_mixed_ntu;
  let result = crossflow_cmin_mixed_ntu(0.6_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  1.22551503270248
  ```

- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `crossflow_both_mixed_ntu`

- **In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:**

  ```rust
  pub fn crossflow_both_mixed_ntu<T: Float>(effectiveness: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit; multiply by Cmin to obtain conductance.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu;
  let result = crossflow_both_mixed_ntu(0.4_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.5922007841379805
  ```

- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `crossflow_both_mixed_peak`

- **In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:**

  ```rust
  pub fn crossflow_both_mixed_peak<T: Float>(cr: T) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<[T; 2], Error>`. A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: The capacity ratio is zero, or the solver reaches its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak;
  let result = crossflow_both_mixed_peak(0.5_f64)?;
  println!("{result:?}");
  ```

  ```text
  [4.1027648485384, 0.74248552406383]
  ```

- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `series_counterflow_effectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

- **Call:**

  ```rust
  pub fn series_counterflow_effectiveness<T: Float>(
    unit_effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit_effectiveness` | `f32` or `f64` | none | one-unit effectiveness | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `u32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. Effectiveness of the group, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: Zero and one are accepted as limits.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube::series_counterflow_effectiveness;
  let result = series_counterflow_effectiveness(0.5_f64, 0.8, 3)?;
  println!("{result:?}");
  ```

  ```text
  0.7844827586206897
  ```

- **Method:** Uses the counterflow series combination.

### `series_counterflow_unit_effectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

- **Call:**

  ```rust
  pub fn series_counterflow_unit_effectiveness<T: Float>(
    effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | whole-group effectiveness | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `u32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. Effectiveness of one unit, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: Zero and one are accepted as limits.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness;
  let result = series_counterflow_unit_effectiveness(0.7_f64, 0.8, 3)?;
  println!("{result:?}");
  ```

  ```text
  0.40506518088218074
  ```

- **Method:** Uses the counterflow series combination in reverse.

### `series_parallel_effectiveness`

- **In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

- **Call:**

  ```rust
  pub fn series_parallel_effectiveness<T: Float>(
    unit_effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `unit_effectiveness` | `f32` or `f64` | none | one-unit effectiveness | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `u32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. Effectiveness of the group, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: Effectiveness must be below `1 / (1 + cr)`.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube::series_parallel_effectiveness;
  let result = series_parallel_effectiveness(0.5_f64, 0.8, 3)?;
  println!("{result:?}");
  ```

  ```text
  0.5549999999999999
  ```

- **Method:** Uses the parallel series combination.

### `series_parallel_unit_effectiveness`

- **In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

- **Call:**

  ```rust
  pub fn series_parallel_unit_effectiveness<T: Float>(
    effectiveness: T,
    cr: T,
    units: u32,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `effectiveness` | `f32` or `f64` | none | whole-group effectiveness | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |
  | `units` | `u32` | count, no unit | number of equal units | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. Effectiveness of one unit, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: Effectiveness must be below `1 / (1 + cr)`.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness;
  let result = series_parallel_unit_effectiveness(0.4_f64, 0.8, 3)?;
  println!("{result:?}");
  ```

  ```text
  0.19210374331237895
  ```

- **Method:** Uses the parallel series combination in reverse.

### `counterflow_temperatures_at`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

- **Call:**

  ```rust
  pub fn counterflow_temperatures_at<T: Float>(
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    ua: T,
    z: T,
) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `f32` or `f64` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `f32` or `f64` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `f32` or `f64` | W/K | exchanger conductance | finite and at least 0 |
  | `z` | `f32` or `f64` | none | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** `Result<[T; 2], Error>`. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The rating calculation can also fail; all its input rules apply.
- **Example:**

  ```rust
  use ricemath_ht_hx::flow::counterflow_temperatures_at;
  let result = counterflow_temperatures_at(100.0_f64, 20.0, 2.0, 4.0, 3.0, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  [67.24756486366586, 31.255198761749604]
  ```

- **Method:** Uses the rating result and the temperature profile for counterflow.

### `parallel_flow_temperatures_at`

- **In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

- **Call:**

  ```rust
  pub fn parallel_flow_temperatures_at<T: Float>(
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    ua: T,
    z: T,
) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `f32` or `f64` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `f32` or `f64` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `f32` or `f64` | W/K | exchanger conductance | finite and at least 0 |
  | `z` | `f32` or `f64` | none | position measured from the hot inlet | finite in [0, 1], from inlet to outlet |

- **Result:** `Result<[T; 2], Error>`. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The rating calculation can also fail; all its input rules apply.
- **Example:**

  ```rust
  use ricemath_ht_hx::flow::parallel_flow_temperatures_at;
  let result = parallel_flow_temperatures_at(100.0_f64, 20.0, 2.0, 4.0, 3.0, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  [63.98146492577865, 38.009267537110674]
  ```

- **Method:** Uses the rating result and the temperature profile for parallel flow.

### `log_mean_temperature_difference`

- **In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:**

  ```rust
  pub fn log_mean_temperature_difference<T: Float>(dt_a: T, dt_b: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `dt_a` | `f32` or `f64` | K or °C difference | first end difference | finite and greater than 0 |
  | `dt_b` | `f32` or `f64` | same difference unit | second end difference | finite and greater than 0 |

- **Result:** `Result<T, Error>`. The log mean temperature difference, in the input difference unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::log_mean_temperature_difference;
  let result = log_mean_temperature_difference(40.0_f64, 20.0)?;
  println!("{result:?}");
  ```

  ```text
  28.85390081777927
  ```

- **Method:** Uses a logarithmic mean with a separate form for equal differences.

### `counterflow_lmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

- **Call:**

  ```rust
  pub fn counterflow_lmtd<T: Float>(
    t_hot_in: T,
    t_hot_out: T,
    t_cold_in: T,
    t_cold_out: T,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `f32` or `f64` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `f32` or `f64` | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `Result<T, Error>`. LMTD in K or °C difference.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0.
- **Example:**

  ```rust
  use ricemath_ht_hx::counterflow_lmtd;
  let result = counterflow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
  println!("{result:?}");
  ```

  ```text
  44.814201177245494
  ```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `parallel_flow_lmtd`

- **In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

- **Call:**

  ```rust
  pub fn parallel_flow_lmtd<T: Float>(
    t_hot_in: T,
    t_hot_out: T,
    t_cold_in: T,
    t_cold_out: T,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `f32` or `f64` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `f32` or `f64` | same temperature unit | cold outlet temperature | any finite value |

- **Result:** `Result<T, Error>`. LMTD in K or °C difference.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0.
- **Example:**

  ```rust
  use ricemath_ht_hx::parallel_flow_lmtd;
  let result = parallel_flow_lmtd(100.0_f64, 70.0, 20.0, 50.0)?;
  println!("{result:?}");
  ```

  ```text
  43.2808512266689
  ```

- **Method:** Pairs temperatures at the same end and computes their logarithmic mean.

### `p_and_r`

- **In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

- **Call:**

  ```rust
  pub fn p_and_r<T: Float>(
    t_in: T,
    t_out: T,
    t_other_in: T,
    t_other_out: T,
) -> Result<[T; 2], Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `t_in` | `f32` or `f64` | °C or K | chosen stream inlet | any finite value |
  | `t_out` | `f32` or `f64` | same temperature unit | chosen stream outlet | any finite value |
  | `t_other_in` | `f32` or `f64` | same temperature unit | other stream inlet | any finite value |
  | `t_other_out` | `f32` or `f64` | same temperature unit | other stream outlet | any finite value |

- **Result:** `Result<[T; 2], Error>`. A pair `[p, r]`, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative.
- **Example:**

  ```rust
  use ricemath_ht_hx::lmtd::p_and_r;
  let result = p_and_r(20.0_f64, 50.0, 100.0, 70.0)?;
  println!("{result:?}");
  ```

  ```text
  [0.375, 1.0]
  ```

- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `mean_temperature_difference`

- **In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

- **Call:**

  ```rust
  pub fn mean_temperature_difference<T: Float>(
    a: Arrangement,
    t_hot_in: T,
    t_hot_out: T,
    t_cold_in: T,
    t_cold_out: T,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Arrangement` |  |  |  |
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `f32` or `f64` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `f32` or `f64` | same temperature unit | cold outlet temperature | any finite value |

- **Type `Arrangement`:** an enum. The variants are `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes: u32 }` (N equal shells in counterflow series; `shell_passes` is at least 1), `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` and `CrossflowBothMixed`.
- **Result:** `Result<T, Error>`. The corrected mean temperature difference in K or °C difference.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::{Arrangement, lmtd::mean_temperature_difference};
  let result = mean_temperature_difference(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0)?;
  println!("{result:?}");
  ```

  ```text
  44.814201177245494
  ```

- **Method:** Multiplies counterflow LMTD by the correction factor from the cold stream P and R.

### `ua_from_temperatures`

- **In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

- **Call:**

  ```rust
  pub fn ua_from_temperatures<T: Float>(
    a: Arrangement,
    t_hot_in: T,
    t_hot_out: T,
    t_cold_in: T,
    t_cold_out: T,
    duty: T,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | `Arrangement` |  |  |  |
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_hot_out` | `f32` or `f64` | same temperature unit | hot outlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | any finite value |
  | `t_cold_out` | `f32` or `f64` | same temperature unit | cold outlet temperature | any finite value |
  | `duty` | `f32` or `f64` | W | heat to move per second | finite and at least 0 |

- **Result:** `Result<T, Error>`. Conductance in W/K.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::{Arrangement, lmtd::ua_from_temperatures};
  let result = ua_from_temperatures(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0, 1200.0)?;
  println!("{result:?}");
  ```

  ```text
  26.777226157705172
  ```

- **Method:** Divides duty by the corrected mean temperature difference.

### `shell_tube_correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:**

  ```rust
  pub fn shell_tube_correction_factor<T: Float>(p: T, r: T, shell_passes: u32) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | `f32` or `f64` | none | chosen stream temperature ratio P | finite in [0, 1] |
  | `r` | `f32` or `f64` | none | ratio R of the stream temperature changes | finite and at least 0 |
  | `shell_passes` | `u32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. Correction factor F, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube_correction_factor;
  let result = shell_tube_correction_factor(0.4_f64, 0.8, 1)?;
  println!("{result:?}");
  ```

  ```text
  0.9453530344296898
  ```

- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `shell_tube_max_p`

- **In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:**

  ```rust
  pub fn shell_tube_max_p<T: Float>(r: T, shell_passes: u32) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | `f32` or `f64` | none | ratio R of the stream temperature changes | finite and at least 0 |
  | `shell_passes` | `u32` | count, no unit | number of equal casings | integer in 1..=4294967295 |

- **Result:** `Result<T, Error>`. The limiting P, with no unit; use a smaller P when R is positive.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
- **Example:**

  ```rust
  use ricemath_ht_hx::shell_tube_max_p;
  let result = shell_tube_max_p(0.8_f64, 1)?;
  println!("{result:?}");
  ```

  ```text
  0.6492189406417878
  ```

- **Method:** Finds the one-shell limit and combines the equal shells.

### `correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:**

  ```rust
  pub fn correction_factor<T: Float>(arrangement: Arrangement, p: T, r: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `Arrangement` | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
  | `p` | `f32` or `f64` | none | chosen stream temperature ratio P | finite in [0, 1] |
  | `r` | `f32` or `f64` | none | ratio R of the stream temperature changes | finite and at least 0 |

- **Result:** `Result<T, Error>`. Correction factor F, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::{Arrangement, correction::correction_factor};
  let result = correction_factor(Arrangement::ShellTube { shell_passes: 1 }, 0.4_f64, 0.8)?;
  println!("{result:?}");
  ```

  ```text
  0.9453530344296898
  ```

- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

### `effectiveness`

- **In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:**

  ```rust
  pub fn effectiveness<T: Float>(arrangement: Arrangement, ntu: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `Arrangement` | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
  | `ntu` | `f32` or `f64` | none | exchanger size as NTU | finite and at least 0 |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. Effectiveness, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: Both-unmixed crossflow needs NTU at most 1000000.
- **Example:**

  ```rust
  use ricemath_ht_hx::{Arrangement, effectiveness};
  let result = effectiveness(Arrangement::Counterflow, 1.0_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  0.5647334016064162
  ```

- **Method:** Calls the effectiveness function for the selected arrangement.

### `rate`

- **In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

- **Call:**

  ```rust
  pub fn rate<T: Float>(
    arrangement: Arrangement,
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    ua: T,
) -> Result<Rating<T>, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `Arrangement` | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `f32` or `f64` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `f32` or `f64` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `ua` | `f32` or `f64` | W/K | exchanger conductance | finite and at least 0 |

- **Type `Rating<T>`:** a struct with three fields:
  - `duty` (`T`, W): the heat that the hot stream gives to the cold stream per second.
  - `t_hot_out` (`T`, same unit as the inputs): outlet temperature of the hot stream.
  - `t_cold_out` (`T`, same unit as the inputs): outlet temperature of the cold stream.
- **Result:** `Result<Rating<T>, Error>`. A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - More detail: The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000.
- **Example:**

  ```rust
  use ricemath_ht_hx::{Arrangement, rate};
  let result = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
  println!("{result:?}");
  ```

  ```text
  Rating { duty: 80.0, t_hot_out: 60.0, t_cold_out: 60.0 }
  ```

- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `ntu`

- **In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:**

  ```rust
  pub fn ntu<T: Float>(arrangement: Arrangement, effectiveness: T, cr: T) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `Arrangement` | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
  | `effectiveness` | `f32` or `f64` | none | requested share of the largest possible duty | finite in [0, 1] |
  | `cr` | `f32` or `f64` | none | smaller divided by larger heat capacity rate | finite in [0, 1] |

- **Result:** `Result<T, Error>`. NTU, with no unit.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::{Arrangement, rating::ntu};
  let result = ntu(Arrangement::Counterflow, 0.6_f64, 0.5)?;
  println!("{result:?}");
  ```

  ```text
  1.1192315758708453
  ```

- **Method:** Calls the inverse function for the selected arrangement.

### `size_ua`

- **In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

- **Call:**

  ```rust
  pub fn size_ua<T: Float>(
    arrangement: Arrangement,
    t_hot_in: T,
    t_cold_in: T,
    c_hot: T,
    c_cold: T,
    duty: T,
) -> Result<T, Error>
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `arrangement` | `Arrangement` | none | one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` | shell count must be at least 1 when used |
  | `t_hot_in` | `f32` or `f64` | °C or K | hot inlet temperature | any finite value |
  | `t_cold_in` | `f32` or `f64` | same temperature unit | cold inlet temperature | finite and at most `t_hot_in` |
  | `c_hot` | `f32` or `f64` | W/K | hot heat capacity rate | finite and greater than 0 |
  | `c_cold` | `f32` or `f64` | W/K | cold heat capacity rate | finite and greater than 0 |
  | `duty` | `f32` or `f64` | W | heat to move per second | finite and at least 0 |

- **Result:** `Result<T, Error>`. Conductance in W/K.
- **Errors:**
  - `Error::InvalidInput { name, reason }`: An input is outside its allowed range, or the result is not finite. The field `name` names the input. Change that input to meet its limits in the table.
  - `Error::NoValue { reason }`: the inputs are valid, but no finite result exists, or the result is at or beyond a limit of the function. Change the inputs.
  - `Error::NoConvergence { reason }`: an iterative solver reached its step limit. Change the target or the inputs.
  - More detail: Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit.
- **Example:**

  ```rust
  use ricemath_ht_hx::{Arrangement, rating::size_ua};
  let result = size_ua(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 4.0, 80.0)?;
  println!("{result:?}");
  ```

  ```text
  1.6218604324326575
  ```

- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

### `from_f64`

- **In plain words:** Converts a number to the number type used by your calculation. Use it to supply a constant to code that accepts either float type.

- **Call:**

  ```rust
  fn from_f64(v: f64) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `v` | `f64` | any f64 value | units follow the quantity |  |

- **Result:** `Self`. The nearest value in the target type; a value too large for f32 becomes infinity.
- **Errors:**
  - None. It returns no Error; NaN stays NaN.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = <f32 as Float>::from_f64(0.1);
  println!("{result:?}");
  ```

  ```text
  0.1
  ```

- **Method:** Rounds to the target format with ties to even.

### `to_f64`

- **In plain words:** Converts your number to the wider number format. Use it when you need an f64 value.

- **Call:**

  ```rust
  fn to_f64(self) -> f64;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value | units follow the quantity |  |

- **Result:** `f64`. The value as f64, with no rounding loss.
- **Errors:**
  - None. It returns no Error.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::to_f64(0.5_f32);
  println!("{result:?}");
  ```

  ```text
  0.5
  ```

- **Method:** Converts f32 exactly or keeps f64 unchanged.

### `abs`

- **In plain words:** Removes the minus sign from a number. Use it to compare the size of a temperature difference or an error.

- **Call:**

  ```rust
  fn abs(self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value | units follow the quantity |  |

- **Result:** `Self`. The magnitude in the same unit.
- **Errors:**
  - None. It returns no Error; NaN remains NaN.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::abs(-2.5_f64);
  println!("{result:?}");
  ```

  ```text
  2.5
  ```

- **Method:** Clears the sign bit.

### `min`

- **In plain words:** Selects the smaller of two numbers. Use it to choose the smaller heat capacity rate.

- **Call:**

  ```rust
  fn min(self, other: Self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value |  |  |
  | `other` | `f32` or `f64` | any Float value in the same unit |  |  |

- **Result:** `Self`. The smaller value, or `other` when the comparison is false, including a NaN input.
- **Errors:**
  - None. It returns no Error.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::min(1.0_f64, 2.0);
  println!("{result:?}");
  ```

  ```text
  1.0
  ```

- **Method:** Compares self with other and selects a value.

### `max`

- **In plain words:** Selects the larger of two numbers. Use it to choose the larger heat capacity rate.

- **Call:**

  ```rust
  fn max(self, other: Self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value |  |  |
  | `other` | `f32` or `f64` | any Float value in the same unit |  |  |

- **Result:** `Self`. The larger value, or `other` when the comparison is false, including a NaN input.
- **Errors:**
  - None. It returns no Error.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::max(1.0_f64, 2.0);
  println!("{result:?}");
  ```

  ```text
  2.0
  ```

- **Method:** Compares self with other and selects a value.

### `sqrt`

- **In plain words:** Finds the number whose square gives your input. Use it when a relation needs a square root.

- **Call:**

  ```rust
  fn sqrt(self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value | a real square root needs a nonnegative value |  |

- **Result:** `Self`. The square root; its unit is the square root of the input unit.
- **Errors:**
  - None. It returns no Error; a negative input gives NaN.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::sqrt(2.0_f64);
  println!("{result:?}");
  ```

  ```text
  1.4142135623730951
  ```

- **Method:** Calls the libm square-root operation.

### `exp`

- **In plain words:** Finds the natural exponential of your number. Use it for changes that depend on the current temperature difference.

- **Call:**

  ```rust
  fn exp(self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value, with no unit |  |  |

- **Result:** `Self`. The exponential, with no unit.
- **Errors:**
  - None. It returns no Error; overflow gives infinity and NaN gives NaN.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::exp(1.0_f64);
  println!("{result:?}");
  ```

  ```text
  2.7182818284590455
  ```

- **Method:** Calls the libm exponential operation.

### `exp_m1`

- **In plain words:** Finds the natural exponential less one. Use it when the input is small and subtracting one would lose accuracy.

- **Call:**

  ```rust
  fn exp_m1(self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value, with no unit |  |  |

- **Result:** `Self`. The exponential less one, with no unit.
- **Errors:**
  - None. It returns no Error; overflow gives infinity and NaN gives NaN.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::exp_m1(0.5_f64);
  println!("{result:?}");
  ```

  ```text
  0.6487212707001282
  ```

- **Method:** Calls the libm expm1 operation.

### `ln`

- **In plain words:** Finds the natural logarithm of a number. Use it to undo a natural exponential.

- **Call:**

  ```rust
  fn ln(self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value, with no unit | a finite real result needs a value greater than 0 |  |

- **Result:** `Self`. The natural logarithm, with no unit.
- **Errors:**
  - None. It returns no Error; zero gives negative infinity and a negative input gives NaN.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::ln(2.0_f64);
  println!("{result:?}");
  ```

  ```text
  0.6931471805599453
  ```

- **Method:** Calls the libm logarithm operation.

### `ln_1p`

- **In plain words:** Finds the natural logarithm after adding one to your number. Use it for small changes where adding one first would lose accuracy.

- **Call:**

  ```rust
  fn ln_1p(self) -> Self;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value, with no unit | a finite real result needs a value greater than -1 |  |

- **Result:** `Self`. The natural logarithm of one plus the input, with no unit.
- **Errors:**
  - None. It returns no Error; -1 gives negative infinity and an input below -1 gives NaN.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::ln_1p(0.5_f64);
  println!("{result:?}");
  ```

  ```text
  0.4054651081081644
  ```

- **Method:** Calls the libm log1p operation.

### `is_nan`

- **In plain words:** Checks whether a number marks an undefined result. Use it before using a result from a direct number operation.

- **Call:**

  ```rust
  fn is_nan(self) -> bool;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value | any unit |  |

- **Result:** `bool`. True for NaN and false otherwise, with no unit.
- **Errors:**
  - None. It returns no Error.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::is_nan(f64::NAN);
  println!("{result:?}");
  ```

  ```text
  true
  ```

- **Method:** Uses the number format NaN check.

### `is_finite`

- **In plain words:** Checks whether a number can be used as a finite input. Use it to reject infinity and undefined results.

- **Call:**

  ```rust
  fn is_finite(self) -> bool;
  ```

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `self` | `f32` or `f64` | any Float value | any unit |  |

- **Result:** `bool`. True when the number is neither infinity nor NaN, with no unit.
- **Errors:**
  - None. It returns no Error.
- **Example:**

  ```rust
  use ricemath_ht_hx::Float;
  let result = Float::is_finite(f64::INFINITY);
  println!("{result:?}");
  ```

  ```text
  false
  ```

- **Method:** Uses the number format finite-value check.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Errors

Every function returns the non-exhaustive `Error` enum. The functions check the inputs in argument order.

- `InvalidInput { name, reason }`: NaN, infinity or an input outside its domain. NTU must be nonnegative. Cr and eps must be in [0, 1]. Both-unmixed crossflow also requires NTU <= 1e6. The number of shell passes must be at least 1.
- `NoValue { reason }`: the inputs are valid, but no finite result exists. An inverse rejects an effectiveness that it cannot reach or an infinite-NTU boundary. LMTD from four temperatures rejects end differences that are not positive. A correction factor rejects P at or above its limit. A result that overflows also gives this error.
- `NoConvergence { reason }`: an iterative inverse does not meet its stopping rule within its iteration limit.

For the direct log mean, both end differences must be finite and positive. If not, the function returns `InvalidInput`.
For a correction factor, P must be in [0, 1], and R must be finite and nonnegative.
For rating, the inlet temperatures must be finite, with hot >= cold. The capacity rates must be finite and positive. UA must be finite and nonnegative. Errors of the arrangement pass through.
The [specifications](https://github.com/ricemath/ricemath-ht-hx/blob/main/spec/) give the domain of each function. [The error type](https://github.com/ricemath/ricemath-ht-hx/blob/main/src/error.rs) gives the error details.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Select the type with an input suffix, for example `1.0_f32` or `1.0_f64`.
The doc of each function gives its f32 rule. Most functions calculate in the number type of the caller.
Near `Cr * w = 1`, `crossflow_cmin_mixed_ntu` (and `ntu` and `size_ua` for `CminMixed`) calculates in `f64` and rounds once to `f32`.

## Accuracy

The test data have 44 entries: 22 functions, each for `f64` and `f32`.
They hold 3,107 `f64` cases (318 error cases, 2,734 cases that compare with numpy and scipy values) and 3,017 `f32` cases (328 error cases, 2,638 such cases).
Reference values come from mpmath at 70 digits. Independent calculations check these values where they are available.
Separate tests check bounds, limits, inverse round trips and energy balance.
The largest error is 16.5 times the machine epsilon scale of its case. It is not a relative error in percent. Each case sets its own tolerance factor.
These numbers are test checks, not a universal accuracy bound. No comparison with printed tables or with an independent heat-exchanger package was made.
The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has the details.

## Sources

The formulas are the usual textbook relations: the effectiveness-NTU relations, the energy balance of two streams, the shell-and-tube relations and the log mean temperature difference.
The code is new. No code of another library was copied.
The book by R. K. Shah and D. P. Sekulic, *Fundamentals of Heat Exchanger Design*, names these relations. No text or table of it was read for this crate.
Reference values come from mpmath 1.3.0, numpy 2.3.5 and scipy 1.16.3 (all BSD-3-Clause). Only their documentation was read.
[PROVENANCE.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/PROVENANCE.md) has the details, the citation table and the read state of each source. [NOTICE](https://github.com/ricemath/ricemath-ht-hx/blob/main/NOTICE) lists third-party material, including the `libm` dependency.

## Release notes

**Rust 0.1.1 — 2026-12-08**

- Install `ricemath-ht-hx` version 0.1.1 from crates.io.
- Use the heat-exchanger calculations described below with `f32` or `f64` numbers.

**Rust 0.1.0 — 2026-12-08**

- Find how much of the possible heat an exchanger moves for a known size.
- Find the size needed to move a requested share of heat.
- Calculate counterflow, parallel flow, phase change, shell-and-tube and crossflow devices.
  Counterflow means the streams travel in opposite directions.
  Parallel flow means they travel in the same direction.
  Crossflow means their paths cross.
  Phase change means a liquid boils or a gas condenses at a fixed temperature in this model.
- Find the log mean temperature difference: one mean of the temperature differences at the two ends.
- Find the factor that adjusts that mean for shell-and-tube devices.
- Find heat duty, the heat moved per second, and the two outlet temperatures.
- Choose single precision (`f32`) or double precision (`f64`).
- Use the library without the Rust standard library by disabling the default `std` feature.
  Calculations need no memory allocation.

[The full CHANGELOG.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md) has the notes of all languages.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
