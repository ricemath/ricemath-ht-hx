# ricemath-ht-hx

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

`ricemath-ht-hx` calculates two-stream heat exchangers in Rust.
It is for engineers and scientists who design or rate an exchanger.
It uses the effectiveness-NTU method and the log mean temperature difference (LMTD) method.
It also gives shell-and-tube correction factors, heat duty and outlet temperatures.

- `no_std`: disable the default `std` feature.
- No allocation.
- Unsafe code is forbidden unless the optional `simd` feature is enabled.
- `f32` and `f64` through the sealed `Float` trait.
- Same bits on every platform: all transcendental math uses `libm`.
- One dependency: `libm`.

## Install

For Perl, run `cpanm Math::RiceMath::HtHx`. See [docs/perl.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) for the steps.

For Ada, the package is not in the Alire index yet. See [docs/ada.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) for the steps from the source.

For Rust, run this command in your project:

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

Enable the optional `simd` feature for batch calculations:

```toml
ricemath-ht-hx = { version = "0.1", features = ["simd"] }
```

The feature is off by default. It runs `batch::p_and_r_batch` with AVX2
on supported x86-64 processors and NEON on ARM64. Other targets use scalar code.
On x86-64, AVX2 selection needs `std`; without `std`, the batch uses scalar code.
Each result has the same bits as the scalar function, for both `f32` and `f64`.
The batch functions do not allocate. See [batch measurements](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/benchmarks.md)
for measured times and the command to repeat them.

Supported versions and platforms:

- Rust 1.85 or newer (edition 2024).
- Any platform that Rust supports. The default build uses scalar code.
- The crate builds for bare-metal targets without the standard library (for example `thumbv7em-none-eabihf`).
- The crate builds for `wasm32-unknown-unknown`.

Import the functions that you need from the crate root:

```text
use ricemath_ht_hx::{
    counterflow_effectiveness, rate, Arrangement, Error,
};
```

## Quick start

The first program gets a result. It calculates the effectiveness of a counterflow exchanger, and the heat duty and outlet temperatures of a rated exchanger.

```rust
use ricemath_ht_hx::{Arrangement, counterflow_effectiveness, rate};

fn main() -> Result<(), ricemath_ht_hx::Error> {
    let ntu = 1.0_f64; // UA / Cmin, no unit.
    let cr = 1.0_f64; // Cmin / Cmax, no unit.
    let eps = counterflow_effectiveness(ntu, cr)?;
    println!("effectiveness {eps}");
    // Inlets in degrees C; capacity rates and UA in W/K.
    let rated = rate(
        Arrangement::Counterflow,
        100.0,
        20.0,
        2.0,
        2.0,
        2.0,
    )?;
    println!("duty {} W", rated.duty);
    println!(
        "hot out {}, cold out {}",
        rated.t_hot_out,
        rated.t_cold_out,
    );
    Ok(())
}
```

Printed result:

```text
effectiveness 0.5
duty 80 W
hot out 60, cold out 60
```

The second program shows an error. The capacity ratio Cr must be in [0, 1]. The function gives `InvalidInput` for a bigger value.

```rust
use ricemath_ht_hx::{Error, counterflow_effectiveness};

fn main() {
    // Cr must be in [0, 1]. Here Cmax / Cmin = 2 was given by mistake.
    match counterflow_effectiveness(1.5_f64, 2.0) {
        Ok(eps) => println!("effectiveness {eps:.4}"),
        Err(Error::InvalidInput { name, reason }) => {
            println!("bad {name}: {reason}");
        }
        Err(other) => println!("error: {other}"),
    }
}
```

Printed result:

```text
bad cr: must be finite, at least 0 and at most 1
```

The examples of single functions below are lines for the inside of a function that returns `Result<(), ricemath_ht_hx::Error>`.

<!-- bibliography -->
Sources and methods: 45 of 51 public functions in the checked modules have a complete source or derivation; the others are listed in the [bibliography](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/bibliography.md).

## Functions

All 22 functions in the index are at the crate root. Each returns `Result<_, Error>`.
The crate has more functions in its public modules and in the `Float` trait. They follow the index.
The crate has no units. The sections use W, W/K and degrees C or K as a consistent example.
Use one unit for all temperatures. Use one consistent unit system for heat rates and conductances.
A temperature difference in K has the same value as a difference in degrees C.

`Cmin` and `Cmax` are the smaller and the larger heat capacity rate (`m cp`).
`NTU = UA / Cmin`, `Cr = Cmin / Cmax`, and `eps = Q / (Cmin (Th,in - Tc,in))`.
For a correction factor, P is the temperature change of one stream divided by the inlet temperature difference.
R is the capacity rate of that stream divided by the capacity rate of the other stream. R can be more than 1.
NTU, Cr, eps, P, R and F are dimensionless.

Words to know:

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
- **Floating point:** a computer number format with limited accuracy; Rust offers `f32` and the more precise `f64` here.
- **Float:** the Rust trait that supplies number operations for `f32` and `f64`.
- **Natural logarithm and exponential:** inverse number operations based on the mathematical constant e, about 2.718.
- **libm:** the math package used for square roots, logarithms and exponentials.
- **Solver:** a calculation that tries successive values until it finds the requested answer.

Index of the functions at the crate root:

- [`shell_tube_correction_factor`](#shell_tube_correction_factor): returns Correction factor F (dimensionless); inputs P, R (dimensionless); shell_passes (count). N shells in counterflow series; Q = UA F LMTD_counterflow.
- [`shell_tube_max_p`](#shell_tube_max_p): returns Limiting P (dimensionless); inputs R (dimensionless); shell_passes (count). Upper P boundary for the correction factor.
- [`crossflow_unmixed_ntu`](#crossflow_unmixed_ntu): returns NTU (dimensionless); inputs eps, Cr (dimensionless). Both streams unmixed; bounded numerical inverse.
- [`crossflow_both_mixed_effectiveness`](#crossflow_both_mixed_effectiveness): returns eps (dimensionless); inputs NTU, Cr (dimensionless). Both streams mixed; has a maximum in NTU, so no inverse is provided.
- [`crossflow_cmax_mixed_effectiveness`](#crossflow_cmax_mixed_effectiveness): returns eps (dimensionless); inputs NTU, Cr (dimensionless). Stream with larger capacity rate is mixed.
- [`crossflow_cmax_mixed_ntu`](#crossflow_cmax_mixed_ntu): returns NTU (dimensionless); inputs eps, Cr (dimensionless). Inverse for the Cmax-mixed arrangement.
- [`crossflow_cmin_mixed_effectiveness`](#crossflow_cmin_mixed_effectiveness): returns eps (dimensionless); inputs NTU, Cr (dimensionless). Stream with smaller capacity rate is mixed.
- [`crossflow_cmin_mixed_ntu`](#crossflow_cmin_mixed_ntu): returns NTU (dimensionless); inputs eps, Cr (dimensionless). Inverse for the Cmin-mixed arrangement.
- [`crossflow_unmixed_effectiveness`](#crossflow_unmixed_effectiveness): returns eps (dimensionless); inputs NTU, Cr (dimensionless). Exact series; NTU must not exceed 1e6.
- [`counterflow_effectiveness`](#counterflow_effectiveness): returns eps (dimensionless); inputs NTU, Cr (dimensionless). Opposing flow directions; handles Cr = 1.
- [`parallel_flow_effectiveness`](#parallel_flow_effectiveness): returns eps (dimensionless); inputs NTU, Cr (dimensionless). Same flow direction; limiting eps = 1 / (1 + Cr).
- [`phase_change_effectiveness`](#phase_change_effectiveness): returns eps (dimensionless); inputs NTU (dimensionless). Cr = 0: condenser or evaporator.
- [`counterflow_ntu`](#counterflow_ntu): returns NTU (dimensionless); inputs eps, Cr (dimensionless). Counterflow inverse; eps must be below 1.
- [`parallel_flow_ntu`](#parallel_flow_ntu): returns NTU (dimensionless); inputs eps, Cr (dimensionless). Parallel-flow inverse; eps must be below 1 / (1 + Cr).
- [`phase_change_ntu`](#phase_change_ntu): returns NTU (dimensionless); inputs eps (dimensionless). Cr = 0 inverse; eps must be below 1.
- [`counterflow_lmtd`](#counterflow_lmtd): returns LMTD (K); inputs t_hot_in, t_hot_out, t_cold_in, t_cold_out (degrees C or K). Uses opposing end temperature differences.
- [`log_mean_temperature_difference`](#log_mean_temperature_difference): returns LMTD (K); inputs dt_a, dt_b (K). Log mean of two positive end differences; equal differences are supported.
- [`parallel_flow_lmtd`](#parallel_flow_lmtd): returns LMTD (K); inputs t_hot_in, t_hot_out, t_cold_in, t_cold_out (degrees C or K). Uses inlet and outlet temperature differences.
- [`effectiveness`](#effectiveness): returns eps (dimensionless); inputs Arrangement; NTU, Cr (dimensionless). Dispatches to the selected arrangement.
- [`rate`](#rate): returns Rating: duty (W), t_hot_out and t_cold_out (degrees C or K); inputs Arrangement; inlet temperatures (degrees C or K); c_hot, c_cold, ua (W/K). Energy balance from inlet conditions and UA.
- [`shell_tube_effectiveness`](#shell_tube_effectiveness): returns eps (dimensionless); inputs NTU, Cr (dimensionless); shell_passes (count). N shells in counterflow series; each has 1 shell pass and 2, 4, ... tube passes.
- [`shell_tube_ntu`](#shell_tube_ntu): returns NTU (dimensionless); inputs eps, Cr (dimensionless); shell_passes (count). Inverse of the N-shell relation; target must be below its limit.
- [`shell_f_p`](#shell_f_p): returns P (dimensionless); inputs ntu1 = UA/Cs, r = Cs/Ct (dimensionless). TEMA F shell, two tube passes; shell fluid is side 1.
- [`shell_f_ntu1`](#shell_f_ntu1): returns ntu1 (dimensionless); inputs p, r (dimensionless). Inverse for the TEMA F shell, two tube passes; p must be below its limit.
- [`shell_f_correction_factor`](#shell_f_correction_factor): returns F (dimensionless); inputs p, r (dimensionless). F factor of the TEMA F shell, two tube passes.
- [`shell_j_p`](#shell_j_p): returns P (dimensionless); inputs ntu1 = UA/Cs, r = Cs/Ct (dimensionless). TEMA J shell, one tube pass; shell fluid is side 1.
- [`shell_j_ntu1`](#shell_j_ntu1): returns ntu1 (dimensionless); inputs p, r (dimensionless). Inverse for the TEMA J shell, one tube pass; p must be below its limit.
- [`shell_j_correction_factor`](#shell_j_correction_factor): returns F (dimensionless); inputs p, r (dimensionless). F factor of the TEMA J shell, one tube pass.
- [`shell_j2_p`](#shell_j2_p): returns P (dimensionless); inputs ntu1 = UA/Cs, r = Cs/Ct (dimensionless). TEMA J shell, two tube passes; shell fluid is side 1.
- [`shell_j2_ntu1`](#shell_j2_ntu1): returns ntu1 (dimensionless); inputs p, r (dimensionless). Inverse for the TEMA J shell, two tube passes, on the rising branch; p must be below the peak.
- [`shell_j2_correction_factor`](#shell_j2_correction_factor): returns F (dimensionless); inputs p, r (dimensionless). F factor of the TEMA J shell, two tube passes.
- [`shell_x_p`](#shell_x_p): returns P (dimensionless); inputs ntu1 = UA/Cs, r = Cs/Ct (dimensionless). TEMA X shell, crossflow; shell fluid is side 1.
- [`shell_x_ntu1`](#shell_x_ntu1): returns ntu1 (dimensionless); inputs p, r (dimensionless). Inverse for the TEMA X shell, crossflow; p must be below its limit.
- [`shell_x_correction_factor`](#shell_x_correction_factor): returns F (dimensionless); inputs p, r (dimensionless). F factor of the TEMA X shell, crossflow.

Other public functions, with their module:

- [`crossflow_unmixed_effectiveness_approx`](#crossflow_unmixed_effectiveness_approx) in `ricemath_ht_hx::crossflow_unmixed`
- [`crossflow_both_mixed_ntu`](#crossflow_both_mixed_ntu) in `ricemath_ht_hx::crossflow_mixed`
- [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak) in `ricemath_ht_hx::crossflow_mixed`
- [`series_counterflow_effectiveness`](#series_counterflow_effectiveness) in `ricemath_ht_hx::shell_tube`
- [`series_counterflow_unit_effectiveness`](#series_counterflow_unit_effectiveness) in `ricemath_ht_hx::shell_tube`
- [`series_parallel_effectiveness`](#series_parallel_effectiveness) in `ricemath_ht_hx::shell_tube`
- [`series_parallel_unit_effectiveness`](#series_parallel_unit_effectiveness) in `ricemath_ht_hx::shell_tube`
- [`counterflow_temperatures_at`](#counterflow_temperatures_at) in `ricemath_ht_hx::flow`
- [`parallel_flow_temperatures_at`](#parallel_flow_temperatures_at) in `ricemath_ht_hx::flow`
- [`p_and_r`](#p_and_r) in `ricemath_ht_hx::lmtd`
- [`p_and_r_batch`](#p_and_r_batch) in `ricemath_ht_hx::batch`
- [`mean_temperature_difference`](#mean_temperature_difference) in `ricemath_ht_hx::lmtd`
- [`ua_from_temperatures`](#ua_from_temperatures) in `ricemath_ht_hx::lmtd`
- [`correction_factor`](#correction_factor) in `ricemath_ht_hx::correction`
- [`ntu`](#ntu) in `ricemath_ht_hx::rating`
- [`size_ua`](#size_ua) in `ricemath_ht_hx::rating`

Methods of the `Float` trait: [`from_f64`](#from_f64), [`to_f64`](#to_f64), [`abs`](#abs), [`min`](#min), [`max`](#max), [`sqrt`](#sqrt), [`exp`](#exp), [`exp_m1`](#exp_m1), [`ln`](#ln), [`ln_1p`](#ln_1p), [`is_nan`](#is_nan), [`is_finite`](#is_finite).

Guides with worked examples:

- [Effectiveness from NTU](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/effectiveness-from-ntu.md) for counterflow, parallel flow and phase change.
- [NTU from effectiveness](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/ntu-from-effectiveness.md) to size an exchanger.
- [Shell-and-tube effectiveness](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/shell-and-tube-effectiveness.md) for N shells in counterflow series.
- [Crossflow effectiveness](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/crossflow-effectiveness.md) for unmixed, one-mixed and both-mixed streams.
- [Log mean temperature difference](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/log-mean-temperature-difference.md) from end differences or four end temperatures.
- [Shell-and-tube LMTD correction factor](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/shell-and-tube-lmtd-correction-factor.md) from P and R.
- [Heat duty and outlet temperatures](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/heat-exchanger-duty-and-outlet-temperatures.md) from inlet conditions and UA.

Release 0.1 has no plate correlations (Nusselt number and friction factor of chevron plates): they are absent.
For a plate exchanger in counterflow, use `counterflow_effectiveness` and `counterflow_ntu`; for a plate exchanger in parallel flow, use `parallel_flow_effectiveness` and `parallel_flow_ntu`.

The [guide index and “Which function do I need?” map](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/index.md) helps you choose a calculation.
The [API source](https://github.com/ricemath/ricemath-ht-hx/blob/main/src/lib.rs) has the full documentation.
The [specifications](https://github.com/ricemath/ricemath-ht-hx/blob/main/spec/) give the domain of each function.

#### Heat moved for a known size — flow, shell_tube and crossflow modules

### `counterflow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

- **Call:**

  ```rust
  pub fn counterflow_effectiveness<T: Float>(
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::counterflow_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::counterflow_effectiveness;
  let x = counterflow_effectiveness(1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6908
  ```

- **Method:** Uses the counterflow relation with a separate form for equal capacity rates.

### `parallel_flow_effectiveness`

- **In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

- **Call:**

  ```rust
  pub fn parallel_flow_effectiveness<T: Float>(
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::parallel_flow_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::parallel_flow_effectiveness;
  let x = parallel_flow_effectiveness(1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.5964
  ```

- **Method:** Uses the parallel-flow exponential relation.

### `phase_change_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

- **Call:**

  ```rust
  pub fn phase_change_effectiveness<T: Float>(ntu: T) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::phase_change_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::phase_change_effectiveness;
  let x = phase_change_effectiveness(1.5_f64)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.7769
  ```

- **Method:** Uses the zero-capacity-ratio exponential relation.

### `shell_tube_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

- **Call:**

  ```rust
  pub fn shell_tube_effectiveness<T: Float>(
      ntu: T,
      cr: T,
      shell_passes: u32,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::shell_tube_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].
  - `shell_passes` (`u32`, unit count): number of equal casings. Limits: integer in 1..=4294967295.

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube_effectiveness;
  let x = shell_tube_effectiveness(1.5_f64, 0.5, 2)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6768
  ```

- **Method:** Computes one shell and combines equal shells in counterflow series.

### `crossflow_unmixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

- **Call:**

  ```rust
  pub fn crossflow_unmixed_effectiveness<T: Float>(
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_unmixed_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite in [0, 1000000].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_unmixed_effectiveness;
  let x = crossflow_unmixed_effectiveness(1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6597
  ```

- **Method:** Sums the exact crossflow series with small end terms removed after they become negligible.

### `crossflow_unmixed_effectiveness_approx`

- **In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

- **Call:**

  ```rust
  pub fn crossflow_unmixed_effectiveness_approx<T: Float>(
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_unmixed::crossflow_unmixed_effectiveness_approx;
  let x = crossflow_unmixed_effectiveness_approx(1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6623
  ```

- **Method:** Uses the approximate crossflow relation with powers 0.22 and 0.78 in f64.

### `crossflow_cmax_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:**

  ```rust
  pub fn crossflow_cmax_mixed_effectiveness<T: Float>(
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_cmax_mixed_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_cmax_mixed_effectiveness;
  let x = crossflow_cmax_mixed_effectiveness(1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6438
  ```

- **Method:** Uses the Cmax-mixed exponential relation.

### `crossflow_cmin_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

- **Call:**

  ```rust
  pub fn crossflow_cmin_mixed_effectiveness<T: Float>(
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_cmin_mixed_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_cmin_mixed_effectiveness;
  let x = crossflow_cmin_mixed_effectiveness(1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6519
  ```

- **Method:** Uses the Cmin-mixed exponential relation.

### `crossflow_both_mixed_effectiveness`

- **In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

- **Call:**

  ```rust
  pub fn crossflow_both_mixed_effectiveness<T: Float>(
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_both_mixed_effectiveness`.

- **Inputs:**

  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_both_mixed_effectiveness;
  let x = crossflow_both_mixed_effectiveness(1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6377
  ```

- **Method:** Uses the both-mixed relation with a series for small NTU to retain accuracy.

#### Size for a requested heat share — flow_inverse, shell_tube and crossflow modules

### `counterflow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

- **Call:**

  ```rust
  pub fn counterflow_ntu<T: Float>(
      effectiveness: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::counterflow_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The requested effectiveness is 1. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::counterflow_ntu;
  let x = counterflow_ntu(0.6_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  1.1192
  ```

- **Method:** Uses the inverse counterflow relation with a logarithm.

### `parallel_flow_ntu`

- **In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

- **Call:**

  ```rust
  pub fn parallel_flow_ntu<T: Float>(
      effectiveness: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::parallel_flow_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The requested effectiveness is at or above `1 / (1 + cr)`. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::parallel_flow_ntu;
  let x = parallel_flow_ntu(0.4_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6109
  ```

- **Method:** Uses the inverse parallel-flow logarithmic relation.

### `phase_change_ntu`

- **In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

- **Call:**

  ```rust
  pub fn phase_change_ntu<T: Float>(effectiveness: T) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::phase_change_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The requested effectiveness is 1. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::phase_change_ntu;
  let x = phase_change_ntu(0.6_f64)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.9163
  ```

- **Method:** Uses the inverse zero-capacity-ratio logarithmic relation.

### `shell_tube_ntu`

- **In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

- **Call:**

  ```rust
  pub fn shell_tube_ntu<T: Float>(
      effectiveness: T,
      cr: T,
      shell_passes: u32,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::shell_tube_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].
  - `shell_passes` (`u32`, unit count): number of equal casings. Limits: integer in 1..=4294967295.

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The requested effectiveness is at or above the limit of those shells. That limit is `shell_tube_effectiveness` as NTU grows without bound; it is 1 at `cr = 0`. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube_ntu;
  let x = shell_tube_ntu(0.6_f64, 0.5, 2)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  1.1500
  ```

- **Method:** Undoes the shell combination and then the one-shell relation.

### `crossflow_unmixed_ntu`

- **In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

- **Call:**

  ```rust
  pub fn crossflow_unmixed_ntu<T: Float>(
      effectiveness: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_unmixed_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The requested effectiveness is 1, or, for positive `cr`, at or above the forward value at NTU 1000000. A solver can also reach its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_unmixed_ntu;
  let x = crossflow_unmixed_ntu(0.6_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  1.2049
  ```

- **Method:** Solves the exact forward series for NTU within its input limit.

### `crossflow_cmax_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:**

  ```rust
  pub fn crossflow_cmax_mixed_ntu<T: Float>(
      effectiveness: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_cmax_mixed_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The requested effectiveness is at or above `(1 - exp(-cr)) / cr`, with limit 1 at `cr = 0`. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_cmax_mixed_ntu;
  let x = crossflow_cmax_mixed_ntu(0.6_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  1.2495
  ```

- **Method:** Uses the inverse Cmax-mixed logarithmic relation.

### `crossflow_cmin_mixed_ntu`

- **In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

- **Call:**

  ```rust
  pub fn crossflow_cmin_mixed_ntu<T: Float>(
      effectiveness: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_cmin_mixed_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The requested effectiveness is at or above `1 - exp(-1 / cr)`, with limit 1 at `cr = 0`. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_cmin_mixed_ntu;
  let x = crossflow_cmin_mixed_ntu(0.6_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  1.2255
  ```

- **Method:** Uses the inverse Cmin-mixed relation with extra precision near its limit.

### `crossflow_both_mixed_ntu`

- **In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

- **Call:**

  ```rust
  pub fn crossflow_both_mixed_ntu<T: Float>(
      effectiveness: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit; multiply by Cmin to obtain conductance.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: For positive `cr`, the requested effectiveness is at or above the peak; at `cr = 0`, effectiveness 1 has no finite NTU. A solver can also reach its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_ntu;
  let x = crossflow_both_mixed_ntu(0.6_f64, 0.5);
  println!("{x:?}");
  ```

  Printed result:

  ```text
  Ok(1.2702114965694347)
  ```

- **Method:** Solves the both-mixed forward relation below the peak, or uses the phase-change inverse at zero Cr.

### `crossflow_both_mixed_peak`

- **In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

- **Call:**

  ```rust
  pub fn crossflow_both_mixed_peak<T: Float>(
      cr: T,
  ) -> Result<[T; 2], Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak`.

- **Inputs:**

  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `[T; 2]`. A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The capacity ratio is zero, or the solver reaches its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_mixed::crossflow_both_mixed_peak;
  let x = crossflow_both_mixed_peak(0.5_f64)?;
  println!("{x:.4?}");
  ```

  Printed result:

  ```text
  [4.1028, 0.7425]
  ```

- **Method:** Solves for zero slope of the both-mixed relation and evaluates effectiveness there.

### `crossflow_both_mixed_correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

- **Call:**

  ```rust
  pub fn crossflow_both_mixed_correction_factor<T: Float>(
      p: T,
      r: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor`.

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), no unit): chosen stream temperature ratio P. Limits: finite in [0, 1].
  - `r` (`T` (`f32` or `f64`), no unit): ratio R of the stream temperature changes. Limits: finite and at least 0.

- **Result:** `T`. Correction factor F, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits.
  - `NoValue`: the heat share is at or above 1, or above the peak of this arrangement. Use a smaller P or R.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::crossflow_both_mixed_f::crossflow_both_mixed_correction_factor;
  let f = crossflow_both_mixed_correction_factor(0.3_f64, 0.5)?;
  assert!(f > 0.0 && f <= 1.0);
  ```

- **Method:** The ratio of the counterflow NTU to the rising-branch both-mixed NTU at the same heat share and capacity ratio.

#### Several equal units — shell_tube module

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

  Import it with `use ricemath_ht_hx::shell_tube::series_counterflow_effectiveness`.

- **Inputs:**

  - `unit_effectiveness` (`T` (`f32` or `f64`), no unit): one-unit effectiveness. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].
  - `units` (`u32`, unit count): number of equal units. Limits: integer in 1..=4294967295.

- **Result:** `T`. Effectiveness of the group, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Zero and one are accepted as limits. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube::series_counterflow_effectiveness;
  let x = series_counterflow_effectiveness(0.5_f64, 0.5, 3)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.8261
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

  Import it with `use ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): whole-group effectiveness. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].
  - `units` (`u32`, unit count): number of equal units. Limits: integer in 1..=4294967295.

- **Result:** `T`. Effectiveness of one unit, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Zero and one are accepted as limits. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube::series_counterflow_unit_effectiveness;
  let x = series_counterflow_unit_effectiveness(0.5_f64, 0.5, 3)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.2245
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

  Import it with `use ricemath_ht_hx::shell_tube::series_parallel_effectiveness`.

- **Inputs:**

  - `unit_effectiveness` (`T` (`f32` or `f64`), no unit): one-unit effectiveness. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].
  - `units` (`u32`, unit count): number of equal units. Limits: integer in 1..=4294967295.

- **Result:** `T`. Effectiveness of the group, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Effectiveness must be below `1 / (1 + cr)`. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube::series_parallel_effectiveness;
  let x = series_parallel_effectiveness(0.5_f64, 0.5, 3)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6562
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

  Import it with `use ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness`.

- **Inputs:**

  - `effectiveness` (`T` (`f32` or `f64`), no unit): whole-group effectiveness. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].
  - `units` (`u32`, unit count): number of equal units. Limits: integer in 1..=4294967295.

- **Result:** `T`. Effectiveness of one unit, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Effectiveness must be below `1 / (1 + cr)`. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube::series_parallel_unit_effectiveness;
  let x = series_parallel_unit_effectiveness(0.5_f64, 0.5, 3)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.2467
  ```

- **Method:** Uses the parallel series combination in reverse.

#### Temperatures inside a device — flow module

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

  Import it with `use ricemath_ht_hx::flow::counterflow_temperatures_at`.

- **Inputs:**

  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: finite and at most `t_hot_in`.
  - `c_hot` (`T` (`f32` or `f64`), unit W/K): hot heat capacity rate. Limits: finite and greater than 0.
  - `c_cold` (`T` (`f32` or `f64`), unit W/K): cold heat capacity rate. Limits: finite and greater than 0.
  - `ua` (`T` (`f32` or `f64`), unit W/K): exchanger conductance. Limits: finite and at least 0.
  - `z` (`T` (`f32` or `f64`), no unit): position measured from the hot inlet. Limits: finite in [0, 1], from inlet to outlet.

- **Result:** `[T; 2]`. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The rating calculation can also fail; all its input rules apply. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::flow::counterflow_temperatures_at;
  let x = counterflow_temperatures_at(100.0_f64, 20.0, 2.0, 2.0, 2.0, 0.5)?;
  println!("{x:.4?}");
  ```

  Printed result:

  ```text
  [80.0000, 40.0000]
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

  Import it with `use ricemath_ht_hx::flow::parallel_flow_temperatures_at`.

- **Inputs:**

  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: finite and at most `t_hot_in`.
  - `c_hot` (`T` (`f32` or `f64`), unit W/K): hot heat capacity rate. Limits: finite and greater than 0.
  - `c_cold` (`T` (`f32` or `f64`), unit W/K): cold heat capacity rate. Limits: finite and greater than 0.
  - `ua` (`T` (`f32` or `f64`), unit W/K): exchanger conductance. Limits: finite and at least 0.
  - `z` (`T` (`f32` or `f64`), no unit): position measured from the hot inlet. Limits: finite in [0, 1], from inlet to outlet.

- **Result:** `[T; 2]`. A pair `[hot_temperature, cold_temperature]` in the input temperature unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The rating calculation can also fail; all its input rules apply. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::flow::parallel_flow_temperatures_at;
  let x = parallel_flow_temperatures_at(100.0_f64, 20.0, 2.0, 2.0, 2.0, 0.5)?;
  println!("{x:.4?}");
  ```

  Printed result:

  ```text
  [74.7152, 45.2848]
  ```

- **Method:** Uses the rating result and the temperature profile for parallel flow.

#### Mean temperature difference — lmtd module

### `log_mean_temperature_difference`

- **In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

- **Call:**

  ```rust
  pub fn log_mean_temperature_difference<T: Float>(
      dt_a: T,
      dt_b: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::log_mean_temperature_difference`.

- **Inputs:**

  - `dt_a` (`T` (`f32` or `f64`), unit K or °C difference): first end difference. Limits: finite and greater than 0.
  - `dt_b` (`T` (`f32` or `f64`), unit same difference unit): second end difference. Limits: finite and greater than 0.

- **Result:** `T`. The log mean temperature difference, in the input difference unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::log_mean_temperature_difference;
  let x = log_mean_temperature_difference(40.0_f64, 20.0)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  28.8539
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

  Import it with `use ricemath_ht_hx::counterflow_lmtd`.

- **Inputs:**

  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_hot_out` (`T` (`f32` or `f64`), unit same temperature unit): hot outlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: any finite value.
  - `t_cold_out` (`T` (`f32` or `f64`), unit same temperature unit): cold outlet temperature. Limits: any finite value.

- **Result:** `T`. LMTD in K or °C difference.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: `t_hot_in - t_cold_out` and `t_hot_out - t_cold_in` must each be finite and greater than 0. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::counterflow_lmtd;
  let x = counterflow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  44.8142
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

  Import it with `use ricemath_ht_hx::parallel_flow_lmtd`.

- **Inputs:**

  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_hot_out` (`T` (`f32` or `f64`), unit same temperature unit): hot outlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: any finite value.
  - `t_cold_out` (`T` (`f32` or `f64`), unit same temperature unit): cold outlet temperature. Limits: any finite value.

- **Result:** `T`. LMTD in K or °C difference.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: `t_hot_in - t_cold_in` and `t_hot_out - t_cold_out` must each be finite and greater than 0. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::parallel_flow_lmtd;
  let x = parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 40.0)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  43.2809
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

  Import it with `use ricemath_ht_hx::lmtd::p_and_r`.

- **Inputs:**

  - `t_in` (`T` (`f32` or `f64`), unit °C or K): chosen stream inlet. Limits: any finite value.
  - `t_out` (`T` (`f32` or `f64`), unit same temperature unit): chosen stream outlet. Limits: any finite value.
  - `t_other_in` (`T` (`f32` or `f64`), unit same temperature unit): other stream inlet. Limits: any finite value.
  - `t_other_out` (`T` (`f32` or `f64`), unit same temperature unit): other stream outlet. Limits: any finite value.

- **Result:** `[T; 2]`. A pair `[p, r]`, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: A temperature change or inlet difference makes a ratio undefined, P lies outside [0, 1], or R is negative. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::lmtd::p_and_r;
  let x = p_and_r(20.0_f64, 60.0, 100.0, 60.0)?;
  println!("{x:.4?}");
  ```

  Printed result:

  ```text
  [0.5000, 1.0000]
  ```

- **Method:** Forms P and R from the two stream temperature changes and the inlet difference.

### `p_and_r_batch`

- **In plain words:** Runs `p_and_r` for many sets of four temperatures in one call. Each result has the same bits as the single call. A bad set gives its own error and does not stop the others.

- **Call:**

  ```rust
  pub fn p_and_r_batch<T: Float>(
      t_in: &[T],
      t_out: &[T],
      t_other_in: &[T],
      t_other_out: &[T],
      out: &mut [Result<[T; 2], Error>],
  ) -> Result<(), BatchError>
  ```

  Import it with `use ricemath_ht_hx::batch::p_and_r_batch`.

- **Inputs:**

  - `t_in`, `t_out`, `t_other_in`, `t_other_out`: slices of temperatures, as for `p_and_r`. Use one temperature unit for all four slices.
  - `out`: a mutable slice of `Result<[T; 2], Error>` values. All five slices must have the same length. Empty slices are valid.

- **Result:** `Result<(), BatchError>`. On success, fills `out` with one `[p, r]` pair or one error for each set. P and R have no unit.

- **Errors:** `BatchError::LengthMismatch` when a slice length differs; then `out` is not written. A bad set holds the error of `p_and_r` in its own place.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::batch::BatchError>`.

  ```rust
  use ricemath_ht_hx::batch::p_and_r_batch;
  let mut out = [Ok([0.0_f64; 2]); 1];
  p_and_r_batch(&[20.0], &[40.0], &[100.0], &[80.0], &mut out)?;
  assert_eq!(out[0], Ok([0.25, 1.0]));
  ```

- **Method:** Runs the single call for each set, in chunks of at most 64 sets. Batch functions are in the Rust library only.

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

  Import it with `use ricemath_ht_hx::lmtd::mean_temperature_difference`.

- **Inputs:**

  - `a` (`Arrangement`, no unit): one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`. Limits: shell count must be at least 1 when used.
  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_hot_out` (`T` (`f32` or `f64`), unit same temperature unit): hot outlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: any finite value.
  - `t_cold_out` (`T` (`f32` or `f64`), unit same temperature unit): cold outlet temperature. Limits: any finite value.

- **Result:** `T`. The corrected mean temperature difference in K or °C difference.

  `Arrangement` is a public enum that selects the flow arrangement. Its variants are:

  - `Counterflow`: the streams move in opposite directions.
  - `ParallelFlow`: the streams move in the same direction.
  - `ShellTube { shell_passes }`: equal shell-and-tube casings in counterflow series. `shell_passes` is a `u32` count of at least 1.
  - `CrossflowUnmixed`: crossflow, neither stream mixes across its width.
  - `CrossflowCmaxMixed`: crossflow, the stream with the larger capacity rate mixes.
  - `CrossflowCminMixed`: crossflow, the stream with the smaller capacity rate mixes.
  - `CrossflowBothMixed`: crossflow, both streams mix.

  The enum is `#[non_exhaustive]`: a `match` on it needs a wildcard arm.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::{Arrangement, lmtd::mean_temperature_difference};
  let x = mean_temperature_difference(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  44.8142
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

  Import it with `use ricemath_ht_hx::lmtd::ua_from_temperatures`.

- **Inputs:**

  - `a` (`Arrangement`, no unit): one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`. Limits: shell count must be at least 1 when used.
  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_hot_out` (`T` (`f32` or `f64`), unit same temperature unit): hot outlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: any finite value.
  - `t_cold_out` (`T` (`f32` or `f64`), unit same temperature unit): cold outlet temperature. Limits: any finite value.
  - `duty` (`T` (`f32` or `f64`), unit W): heat to move per second. Limits: finite and at least 0.

- **Result:** `T`. Conductance in W/K.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Both-mixed crossflow is unsupported. The cold-stream P and R must be defined, with P in [0, 1] and R at least 0. The correction factor must exist. Both counterflow end differences must be finite and greater than 0. A solver can reach its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::{Arrangement, lmtd::ua_from_temperatures};
  let x = ua_from_temperatures(Arrangement::Counterflow, 100.0_f64, 60.0, 20.0, 50.0, 60.0)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  1.3389
  ```

- **Method:** Divides duty by the corrected mean temperature difference.

#### Correct the temperature difference — correction module

### `shell_tube_correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

- **Call:**

  ```rust
  pub fn shell_tube_correction_factor<T: Float>(
      p: T,
      r: T,
      shell_passes: u32,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::shell_tube_correction_factor`.

- **Inputs:**

  - `p` (`T` (`f32` or `f64`), no unit): chosen stream temperature ratio P. Limits: finite in [0, 1].
  - `r` (`T` (`f32` or `f64`), no unit): ratio R of the stream temperature changes. Limits: finite and at least 0.
  - `shell_passes` (`u32`, unit count): number of equal casings. Limits: integer in 1..=4294967295.

- **Result:** `T`. Correction factor F, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Except when P or R is zero, P and P times R must each be below 1, and P must be below the shell limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube_correction_factor;
  let x = shell_tube_correction_factor(0.5_f64, 1.0, 1)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.8023
  ```

- **Method:** Converts P to one shell and uses the shell-and-tube logarithmic relation.

### `shell_tube_max_p`

- **In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

- **Call:**

  ```rust
  pub fn shell_tube_max_p<T: Float>(
      r: T,
      shell_passes: u32,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::shell_tube_max_p`.

- **Inputs:**

  - `r` (`T` (`f32` or `f64`), no unit): ratio R of the stream temperature changes. Limits: finite and at least 0.
  - `shell_passes` (`u32`, unit count): number of equal casings. Limits: integer in 1..=4294967295.

- **Result:** `T`. The limiting P, with no unit; use a smaller P when R is positive.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::shell_tube_max_p;
  let x = shell_tube_max_p(1.0_f64, 1)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.5858
  ```

- **Method:** Finds the one-shell limit and combines the equal shells.

### `correction_factor`

- **In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

- **Call:**

  ```rust
  pub fn correction_factor<T: Float>(
      arrangement: Arrangement,
      p: T,
      r: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::correction::correction_factor`.

- **Inputs:**

  - `arrangement` (`Arrangement`, no unit): one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`. Limits: shell count must be at least 1 when used.
  - `p` (`T` (`f32` or `f64`), no unit): chosen stream temperature ratio P. Limits: finite in [0, 1].
  - `r` (`T` (`f32` or `f64`), no unit): ratio R of the stream temperature changes. Limits: finite and at least 0.

- **Result:** `T`. Correction factor F, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Both-mixed crossflow is unsupported. Shell-and-tube uses its shell limit. Counterflow returns 1 for all valid P and R. Other arrangements accept P = 0; otherwise their requested heat share must stay below their inverse limit. A solver can reach its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::{Arrangement, correction::correction_factor};
  let x = correction_factor(Arrangement::ShellTube { shell_passes: 1 }, 0.5_f64, 1.0)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.8023
  ```

- **Method:** Uses the shell relation or the ratio of counterflow NTU to the selected arrangement NTU.

#### Select a device and find duty or size — rating module

### `effectiveness`

- **In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

- **Call:**

  ```rust
  pub fn effectiveness<T: Float>(
      arrangement: Arrangement,
      ntu: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::effectiveness`.

- **Inputs:**

  - `arrangement` (`Arrangement`, no unit): one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`. Limits: shell count must be at least 1 when used.
  - `ntu` (`T` (`f32` or `f64`), no unit): exchanger size as NTU. Limits: finite and at least 0.
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. Effectiveness, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Both-unmixed crossflow needs NTU at most 1000000. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::{Arrangement, effectiveness};
  let x = effectiveness(Arrangement::Counterflow, 1.5_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6908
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

  Import it with `use ricemath_ht_hx::rate`.

- **Inputs:**

  - `arrangement` (`Arrangement`, no unit): one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`. Limits: shell count must be at least 1 when used.
  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: finite and at most `t_hot_in`.
  - `c_hot` (`T` (`f32` or `f64`), unit W/K): hot heat capacity rate. Limits: finite and greater than 0.
  - `c_cold` (`T` (`f32` or `f64`), unit W/K): cold heat capacity rate. Limits: finite and greater than 0.
  - `ua` (`T` (`f32` or `f64`), unit W/K): exchanger conductance. Limits: finite and at least 0.

- **Result:** `Rating<T>`. A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit.

  `Rating<T>` is a public struct with three fields:

  - `duty`: heat moved per second, in W (`T`).
  - `t_hot_out`: hot outlet temperature, in the unit of the inputs (`T`).
  - `t_cold_out`: cold outlet temperature, in the unit of the inputs (`T`).

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: The derived NTU must be finite; both-unmixed crossflow needs it at most 1000000. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::{Arrangement, rate};
  let x = rate(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 2.0)?;
  println!("{x:.4?}");
  ```

  Printed result:

  ```text
  Rating { duty: 80.0000, t_hot_out: 60.0000, t_cold_out: 60.0000 }
  ```

- **Method:** Computes effectiveness and applies the heat balance to both streams.

### `ntu`

- **In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

- **Call:**

  ```rust
  pub fn ntu<T: Float>(
      arrangement: Arrangement,
      effectiveness: T,
      cr: T,
  ) -> Result<T, Error>
  ```

  Import it with `use ricemath_ht_hx::rating::ntu`.

- **Inputs:**

  - `arrangement` (`Arrangement`, no unit): one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`. Limits: shell count must be at least 1 when used.
  - `effectiveness` (`T` (`f32` or `f64`), no unit): requested share of the largest possible duty. Limits: finite in [0, 1].
  - `cr` (`T` (`f32` or `f64`), no unit): smaller divided by larger heat capacity rate. Limits: finite in [0, 1].

- **Result:** `T`. NTU, with no unit.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Both-mixed crossflow is unsupported. The target must be below the selected inverse limit, including the NTU 1000000 limit for both-unmixed crossflow with positive Cr. A solver can reach its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::{Arrangement, rating::ntu};
  let x = ntu(Arrangement::Counterflow, 0.6_f64, 0.5)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  1.1192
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

  Import it with `use ricemath_ht_hx::rating::size_ua`.

- **Inputs:**

  - `arrangement` (`Arrangement`, no unit): one of `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed`. Limits: shell count must be at least 1 when used.
  - `t_hot_in` (`T` (`f32` or `f64`), unit °C or K): hot inlet temperature. Limits: any finite value.
  - `t_cold_in` (`T` (`f32` or `f64`), unit same temperature unit): cold inlet temperature. Limits: finite and at most `t_hot_in`.
  - `c_hot` (`T` (`f32` or `f64`), unit W/K): hot heat capacity rate. Limits: finite and greater than 0.
  - `c_cold` (`T` (`f32` or `f64`), unit W/K): cold heat capacity rate. Limits: finite and greater than 0.
  - `duty` (`T` (`f32` or `f64`), unit W): heat to move per second. Limits: finite and at least 0.

- **Result:** `T`. Conductance in W/K.

- **Errors:**

  - `InvalidInput`: an input is outside its allowed range or is not a finite number. The error names the input. Change that input to a value inside the limits in the table above.
  - `NoValue`: the inputs are valid, but the result is not a finite number. Use inputs that give a finite result.
  - More causes: Equal inlet temperatures require zero duty and then give zero conductance. Otherwise the derived effectiveness must be valid and below the selected inverse limit. Both-mixed crossflow is unsupported when an inverse is needed. A solver can reach its step limit. Change the input that the cause names.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::{Arrangement, rating::size_ua};
  let x = size_ua(Arrangement::Counterflow, 100.0_f64, 20.0, 2.0, 2.0, 40.0)?;
  println!("{x:.4}");
  ```

  Printed result:

  ```text
  0.6667
  ```

- **Method:** Computes the required effectiveness, finds NTU and multiplies it by Cmin.

#### Number operations — Float trait

### `from_f64`

- **In plain words:** Converts a number to the number type used by your calculation. Use it to supply a constant to code that accepts either float type.

- **Call:**

  ```rust
  fn from_f64(v: f64) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `v` (`f64`, unit see meaning): any f64 value; units follow the quantity. Limits: none.

- **Result:** `Self`. The nearest value in the target type; a value too large for f32 becomes infinity.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = <f32 as Float>::from_f64(0.1);
  println!("{x}");
  ```

  Printed result:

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

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value; units follow the quantity. Limits: none.

- **Result:** `f64`. The value as f64, with no rounding loss.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::to_f64(1.5_f32);
  println!("{x}");
  ```

  Printed result:

  ```text
  1.5
  ```

- **Method:** Converts f32 exactly or keeps f64 unchanged.

### `abs`

- **In plain words:** Removes the minus sign from a number. Use it to compare the size of a temperature difference or an error.

- **Call:**

  ```rust
  fn abs(self) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value; units follow the quantity. Limits: none.

- **Result:** `Self`. The magnitude in the same unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::abs(-2.5_f64);
  println!("{x}");
  ```

  Printed result:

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

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value. Limits: none.
  - `other` (`Self` (`f32` or `f64`), unit see meaning): any Float value in the same unit. Limits: none.

- **Result:** `Self`. The smaller value, or `other` when the comparison is false, including a NaN input.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::min(1.0_f64, 2.0);
  println!("{x}");
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** Compares self with other and selects a value.

### `max`

- **In plain words:** Selects the larger of two numbers. Use it to choose the larger heat capacity rate.

- **Call:**

  ```rust
  fn max(self, other: Self) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value. Limits: none.
  - `other` (`Self` (`f32` or `f64`), unit see meaning): any Float value in the same unit. Limits: none.

- **Result:** `Self`. The larger value, or `other` when the comparison is false, including a NaN input.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::max(1.0_f64, 2.0);
  println!("{x}");
  ```

  Printed result:

  ```text
  2
  ```

- **Method:** Compares self with other and selects a value.

### `sqrt`

- **In plain words:** Finds the number whose square gives your input. Use it when a relation needs a square root.

- **Call:**

  ```rust
  fn sqrt(self) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value; a real square root needs a nonnegative value. Limits: none.

- **Result:** `Self`. The square root; its unit is the square root of the input unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::sqrt(2.0_f64);
  println!("{x:.6}");
  ```

  Printed result:

  ```text
  1.414214
  ```

- **Method:** Calls the libm square-root operation.

### `exp`

- **In plain words:** Finds the natural exponential of your number. Use it for changes that depend on the current temperature difference.

- **Call:**

  ```rust
  fn exp(self) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value, with no unit. Limits: none.

- **Result:** `Self`. The exponential, with no unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::exp(1.0_f64);
  println!("{x:.6}");
  ```

  Printed result:

  ```text
  2.718282
  ```

- **Method:** Calls the libm exponential operation.

### `exp_m1`

- **In plain words:** Finds the natural exponential less one. Use it when the input is small and subtracting one would lose accuracy.

- **Call:**

  ```rust
  fn exp_m1(self) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value, with no unit. Limits: none.

- **Result:** `Self`. The exponential less one, with no unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::exp_m1(1.0e-10_f64);
  println!("{x:e}");
  ```

  Printed result:

  ```text
  1.00000000005e-10
  ```

- **Method:** Calls the libm expm1 operation.

### `ln`

- **In plain words:** Finds the natural logarithm of a number. Use it to undo a natural exponential.

- **Call:**

  ```rust
  fn ln(self) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value, with no unit; a finite real result needs a value greater than 0. Limits: none.

- **Result:** `Self`. The natural logarithm, with no unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::ln(10.0_f64);
  println!("{x:.6}");
  ```

  Printed result:

  ```text
  2.302585
  ```

- **Method:** Calls the libm logarithm operation.

### `ln_1p`

- **In plain words:** Finds the natural logarithm after adding one to your number. Use it for small changes where adding one first would lose accuracy.

- **Call:**

  ```rust
  fn ln_1p(self) -> Self;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value, with no unit; a finite real result needs a value greater than -1. Limits: none.

- **Result:** `Self`. The natural logarithm of one plus the input, with no unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::ln_1p(1.0e-10_f64);
  println!("{x:e}");
  ```

  Printed result:

  ```text
  9.999999999500001e-11
  ```

- **Method:** Calls the libm log1p operation.

### `is_nan`

- **In plain words:** Checks whether a number marks an undefined result. Use it before using a result from a direct number operation.

- **Call:**

  ```rust
  fn is_nan(self) -> bool;
  ```

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value; any unit. Limits: none.

- **Result:** `bool`. True for NaN and false otherwise, with no unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::is_nan(f64::NAN);
  println!("{x}");
  ```

  Printed result:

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

  This is a method of the `Float` trait. Import the trait with `use ricemath_ht_hx::Float;`.

- **Inputs:**

  - `self` (`Self` (`f32` or `f64`), unit see meaning): any Float value; any unit. Limits: none.

- **Result:** `bool`. True when the number is neither infinity nor NaN, with no unit.

- **Errors:**

  - None. This function never gives an `Error`.

- **Example:**

  Put these lines in a function that returns `Result<(), ricemath_ht_hx::Error>`.

  ```rust
  use ricemath_ht_hx::Float;
  let x = Float::is_finite(f64::INFINITY);
  println!("{x}");
  ```

  Printed result:

  ```text
  false
  ```

- **Method:** Uses the number format finite-value check.

### correction_factor_u

**In plain words:** Same as `correction_factor`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`correction_factor`](#correction_factor) for the plain call. Use [`correction_factor_propagate`](#correction_factor_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for p and for r, in the same order; the arrangement stays plain.

**Result:** The correction factor with its std_dev and a near_limit warning when p or r is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### correction_factor_propagate

**In plain words:** Same as `correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`correction_factor_u`](#correction_factor_u) for one measured number for each input. Use [`correction_factor`](#correction_factor) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix; a root search uses the implicit derivative.

### crossflow_both_mixed_peak_u

**In plain words:** Same as `crossflow_both_mixed_peak`, and it also gives the uncertainty of the result.

**More detail:** The result keeps the value of the plain call and adds a standard deviation from the [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty). A warning shows when an input is within 2 standard deviations of its limit.

**How it fits:** Use [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak) for the plain call. Use [`crossflow_both_mixed_peak_propagate`](#crossflow_both_mixed_peak_propagate) for arrays and correlated inputs.

**Inputs:** One measured number (value, std_dev) for cr.

**Result:** The NTU and the effectiveness at the peak, each with its std_dev; an output with no finite single derivative is unavailable with a reason and the other stays normal.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### crossflow_both_mixed_peak_propagate

**In plain words:** Same as `crossflow_both_mixed_peak_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**More detail:** The result adds the full gradient to the result of the `_u` call. The [propagation of uncertainty](https://en.wikipedia.org/wiki/Propagation_of_uncertainty) uses the correlation matrix, which is the identity matrix when none is given.

**How it fits:** Use [`crossflow_both_mixed_peak_u`](#crossflow_both_mixed_peak_u) for one measured number for each input. Use [`crossflow_both_mixed_peak`](#crossflow_both_mixed_peak) for the plain call.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_peak_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix; a root search uses the implicit derivative.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Numbers with an uncertainty

If your inputs are measured, give each one a value and a standard deviation. The call gives the same value and adds the standard deviation of the result. The plain call does not change. The types `Measured`, `Uncertain` and `Warning` are shared by the ricemath libraries (`ricemath-core`), so a measured value goes from one ricemath library into another with no conversion.

```rust
use ricemath_ht_hx::uncertain::Measured;
use ricemath_ht_hx::uncertain_part3::counterflow_effectiveness_u;
let r = counterflow_effectiveness_u(Measured::new(2.0_f64, 0.01).unwrap(), Measured::exact(0.5)).unwrap();
println!("{r}"); // 0.7746003264394359 +/- 0.001381023432008865
```

The plain call is `counterflow_effectiveness(2.0, 0.5)`, and it gives `0.7746003264394359`. Read more in [Use numbers with an uncertainty](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/guide/numbers-with-an-uncertainty.md).

## Errors

Every function that can fail returns the non-exhaustive `Error` enum. The functions check the inputs in argument order.
Read the error with a `match`. Add a wildcard arm, because new variants can come later.
The [error type](https://github.com/ricemath/ricemath-ht-hx/blob/main/src/error.rs) gives the error details.

- `InvalidInput { name, reason }`: NaN, infinity or an input outside its domain. `name` is the input. NTU must be nonnegative. Cr and eps must be in [0, 1]. Both-unmixed crossflow also requires NTU <= 1e6. The number of shell passes must be at least 1.
- `NoValue { reason }`: the inputs are valid, but no finite result exists. An inverse rejects an effectiveness that it cannot reach or an infinite-NTU boundary. LMTD from four temperatures rejects end differences that are not positive. A correction factor rejects P at or above its limit. A result that overflows also gives this error.
- `NoConvergence { reason }`: an iterative inverse does not meet its stopping rule within its iteration limit.

For the direct log mean, both end differences must be finite and positive. If not, the function returns `InvalidInput`.
For a correction factor, P must be in [0, 1], and R must be finite and nonnegative.
For rating, the inlet temperatures must be finite, with hot >= cold. The capacity rates must be finite and positive. UA must be finite and nonnegative. Errors of the arrangement pass through.

## Number types

The sealed `Float` trait supports `f32` and `f64`. Select the type with an input suffix, for example `1.0_f32` or `1.0_f64`.
In the sections above, `T` means `f32` or `f64`. All inputs of one call have the same type.
The doc of each function gives its f32 rule. Most functions calculate in the number type of the caller.
Near `Cr * w = 1`, `crossflow_cmin_mixed_ntu` (and `ntu` and `size_ua` for `CminMixed`) calculates in `f64` and rounds once to `f32`.
Floating point is a computer number format with limited accuracy. `f64` has about 16 digits. `f32` has about 7 digits.

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/validation-report.json) has an entry for each function that has reference rows, for `f64` and for `f32` where the reference rows cover both. A function with no reference rows is not in it.
It records 3,107 `f64` rows (318 rows that expect an error, 2,734 rows that compare with numpy and scipy) and 3,017 `f32` rows (328 rows that expect an error, 2,638 rows that compare with numpy and scipy).
What was compared:

- Reference values from the mpmath library at 70 digits. Independent calculations check these values where they are available.
- Values from numpy and scipy in float64.
- Separate tests of bounds, limits, inverse round trips and energy balance.

The largest error is 16.5. It is the largest value of `error / (machine epsilon * row scale)`. Machine epsilon is the gap between 1 and the next number. It is not a relative error in percent. Each row sets its own tolerance factor.
These numbers are checks of the listed cases, not a universal accuracy bound. No comparison with printed tables or with an independent heat-exchanger package was made.

## Sources

The code is new. It follows the mathematical relations of heat exchangers:

- The effectiveness-NTU relations of two-stream heat exchangers.
- The energy balance of two streams.
- The LMTD and the P-R relation of the correction factor.
- The relation for one shell and the combination of equal shells in series.
- The series solution of the crossflow equations.

The authors did not read any book text or table for these formulas. The authors did not read, copy or run code of the Python package `ht` (MIT).
The mpmath library (BSD-3-Clause) supplies reference values. The numpy and scipy libraries (BSD-3-Clause) supply comparison values. The authors did not read the source code of scipy or numpy.
[PROVENANCE.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/PROVENANCE.md) gives the details and the table of citations with its "Read" column. [NOTICE](https://github.com/ricemath/ricemath-ht-hx/blob/main/NOTICE) records third-party material, including the `libm` dependency.

Licence: **MIT OR Apache-2.0**, as declared in [Cargo.toml](https://github.com/ricemath/ricemath-ht-hx/blob/main/Cargo.toml).
See [LICENSE-MIT](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT), [LICENSE-APACHE](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE) and [NOTICE](https://github.com/ricemath/ricemath-ht-hx/blob/main/NOTICE).

## TEMA F, J and X shells

These functions are available in Rust. Other language bindings are planned.

### shell_f_p

**Availability:** Rust only.

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

**Inputs:**

- `ntu1`: no unit; UA / Cs, shell-side heat capacity rate; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0 (may exceed 1).

**Result:** P, no unit, in [0, min(1, 1/r)].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow relation at ntu1 and r.

### shell_f_ntu1

**Availability:** Rust only.

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Inverse counterflow relation.

### shell_f_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit; always 1.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Checks the range, then returns 1.

### shell_j_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow half and parallel-flow half, each at ntu1 and r/2; shell outlets mixed.

### shell_j_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Bracketed root search on the increasing relation of shell_j_p.

### shell_j_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the J ntu1.

### shell_j2_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, in [0, 50], with ntu1 (1 + r) at most 60.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit. P rises with ntu1 to a peak, then falls.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Coupled balances of both shell halves and both tube passes, solved with a 3 by 3 matrix exponential.

### shell_j2_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Golden-section search for the peak of shell_j2_p, then a bracketed root search below it.

### shell_j2_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the J two-pass ntu1.

### shell_x_p

**Availability:** Rust only.

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

**Inputs:**

- `ntu1`: no unit; UA / Cs; finite, at least 0.
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** P, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** crossflow_unmixed_effectiveness at (ntu1, r) for r <= 1; at (ntu1 r, 1/r) divided by r above.

### shell_x_ntu1

**Availability:** Rust only.

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

**Inputs:**

- `p`: no unit; requested P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** ntu1, no unit.

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** crossflow_unmixed_ntu with the same conversion.

### shell_x_correction_factor

**Availability:** Rust only.

**In plain words:** Gives the correction factor of a TEMA X shell.

**Inputs:**

- `p`: no unit; P; finite in [0, 1].
- `r`: no unit; Cs / Ct; finite, at least 0.

**Result:** F, no unit, in (0, 1].

**It fails when:** An input is outside its allowed range, or the result is not finite. An inverse fails when P is at or above the largest P of the arrangement.

**Method:** Counterflow ntu1 divided by the X ntu1.

### phase_change_ntu_u

**In plain words:** Same as `phase_change_ntu`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_ntu`, in the same order.

**Result:** The size needed when one stream stays at a fixed temperature, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### phase_change_ntu_propagate

**In plain words:** Same as `phase_change_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_max_p_u

**In plain words:** Same as `shell_tube_max_p`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_max_p`, in the same order.

**Result:** The largest heat share a shell-and-tube device can reach, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_max_p_propagate

**In plain words:** Same as `shell_tube_max_p_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_max_p_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_correction_factor_u

**In plain words:** Same as `shell_tube_correction_factor`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for a shell-and-tube device, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_correction_factor_propagate

**In plain words:** Same as `shell_tube_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### log_mean_temperature_difference_u

**In plain words:** Same as `log_mean_temperature_difference`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `log_mean_temperature_difference`, in the same order.

**Result:** The log mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### log_mean_temperature_difference_propagate

**In plain words:** Same as `log_mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `log_mean_temperature_difference_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### mean_temperature_difference_u

**In plain words:** Same as `mean_temperature_difference`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `mean_temperature_difference`, in the same order.

**Result:** The mean temperature difference, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### mean_temperature_difference_propagate

**In plain words:** Same as `mean_temperature_difference_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `mean_temperature_difference_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### p_and_r_u

**In plain words:** Same as `p_and_r`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `p_and_r`, in the same order.

**Result:** P and R, each with its std_dev; an output is unavailable, with a reason, where its slope has no single value.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### p_and_r_propagate

**In plain words:** Same as `p_and_r_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `p_and_r_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### ua_from_temperatures_u

**In plain words:** Same as `ua_from_temperatures`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `ua_from_temperatures`, in the same order.

**Result:** The UA value, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### ua_from_temperatures_propagate

**In plain words:** Same as `ua_from_temperatures_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ua_from_temperatures_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### crossflow_both_mixed_correction_factor_u

**In plain words:** Same as `crossflow_both_mixed_correction_factor`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `crossflow_both_mixed_correction_factor`, in the same order.

**Result:** The correction of the temperature difference for crossflow with both streams mixed, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### crossflow_both_mixed_correction_factor_propagate

**In plain words:** Same as `crossflow_both_mixed_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `crossflow_both_mixed_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_j2_correction_factor_u

**In plain words:** Same as `shell_j2_correction_factor`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_j2_correction_factor`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The correction of the temperature difference for the TEMA J shell with two shell-side passes, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_j2_correction_factor_propagate

**In plain words:** Same as `shell_j2_correction_factor_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_j2_correction_factor_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_effectiveness_u

**In plain words:** Same as `shell_tube_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a shell-and-tube exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_effectiveness_propagate

**In plain words:** Same as `shell_tube_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### shell_tube_ntu_u

**In plain words:** Same as `shell_tube_ntu`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `shell_tube_ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of a shell-and-tube exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### shell_tube_ntu_propagate

**In plain words:** Same as `shell_tube_ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `shell_tube_ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_counterflow_effectiveness_u

**In plain words:** Same as `series_counterflow_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_counterflow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of exchanger units in counterflow series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_counterflow_effectiveness_propagate

**In plain words:** Same as `series_counterflow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_counterflow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_counterflow_unit_effectiveness_u

**In plain words:** Same as `series_counterflow_unit_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_counterflow_unit_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of one unit of a counterflow series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_counterflow_unit_effectiveness_propagate

**In plain words:** Same as `series_counterflow_unit_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_counterflow_unit_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_parallel_effectiveness_u

**In plain words:** Same as `series_parallel_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_parallel_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of exchanger units in parallel series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_parallel_effectiveness_propagate

**In plain words:** Same as `series_parallel_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_parallel_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### series_parallel_unit_effectiveness_u

**In plain words:** Same as `series_parallel_unit_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `series_parallel_unit_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of one unit of a parallel series, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### series_parallel_unit_effectiveness_propagate

**In plain words:** Same as `series_parallel_unit_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `series_parallel_unit_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### counterflow_effectiveness_u

**In plain words:** Same as `counterflow_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `counterflow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a counterflow exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### counterflow_effectiveness_propagate

**In plain words:** Same as `counterflow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `counterflow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### parallel_flow_effectiveness_u

**In plain words:** Same as `parallel_flow_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `parallel_flow_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of a parallel-flow exchanger, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### parallel_flow_effectiveness_propagate

**In plain words:** Same as `parallel_flow_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `parallel_flow_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### phase_change_effectiveness_u

**In plain words:** Same as `phase_change_effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `phase_change_effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of an exchanger with a phase change, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### phase_change_effectiveness_propagate

**In plain words:** Same as `phase_change_effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `phase_change_effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### counterflow_temperatures_at_u

**In plain words:** Same as `counterflow_temperatures_at`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `counterflow_temperatures_at`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the two stream temperatures at a position of a counterflow exchanger), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### counterflow_temperatures_at_propagate

**In plain words:** Same as `counterflow_temperatures_at_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `counterflow_temperatures_at_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### parallel_flow_temperatures_at_u

**In plain words:** Same as `parallel_flow_temperatures_at`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `parallel_flow_temperatures_at`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the two stream temperatures at a position of a parallel-flow exchanger), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### parallel_flow_temperatures_at_propagate

**In plain words:** Same as `parallel_flow_temperatures_at_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `parallel_flow_temperatures_at_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### effectiveness_u

**In plain words:** Same as `effectiveness`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `effectiveness`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The effectiveness of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### effectiveness_propagate

**In plain words:** Same as `effectiveness_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `effectiveness_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### ntu_u

**In plain words:** Same as `ntu`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `ntu`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The number of transfer units of the chosen arrangement, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### ntu_propagate

**In plain words:** Same as `ntu_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `ntu_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### rate_u

**In plain words:** Same as `rate`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `rate`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** Each output (the duty and the two outlet temperatures), with its std_dev and a near_limit warning when an input is close to its limit, or unavailable with a reason.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### rate_propagate

**In plain words:** Same as `rate_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `rate_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

### size_ua_u

**In plain words:** Same as `size_ua`, and it also gives the uncertainty of the result.

**Inputs:** One measured number (value, std_dev) for each real input of `size_ua`, in the same order. An arrangement, a shell count or a unit count stays a plain value.

**Result:** The UA that gives a duty, with its std_dev and a near_limit warning when an input is close to its limit.

**It fails when:** A std_dev is negative, infinite or NaN, or the plain call fails.

**Method:** Propagates the exact derivatives with the input std_dev values.

### size_ua_propagate

**In plain words:** Same as `size_ua_u`, with arrays of values, std_dev values and an optional correlation matrix; it also gives the gradient.

**Inputs:** Arrays of value and std_dev, and an optional correlation matrix.

**Result:** The result of `size_ua_u` and the full gradient.

**It fails when:** A std_dev or the correlation matrix is not valid, or the plain call fails.

**Method:** Propagates the exact derivatives with the correlation matrix.

## Release notes

Newest first. The [full CHANGELOG.md](https://github.com/ricemath/ricemath-ht-hx/blob/main/CHANGELOG.md) lists the releases of all languages.

### Rust 0.1.1 — 2026-12-08

- Install `ricemath-ht-hx` version 0.1.1 from crates.io.
- Use the heat-exchanger calculations described on this page with `f32` or `f64` numbers.

### Rust 0.1.0 — 2026-12-08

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

The repository also has a C library and bindings for Perl, MATLAB and Octave, and Excel.
Build these from a checkout; they have no package-registry release.
Install the Go module with `go get ricemath.com/ht-hx@latest`. Its package page is https://pkg.go.dev/ricemath.com/ht-hx.
See [the Go build instructions](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/go.md).

## Help

Report a problem or ask a question on the [issues page](https://github.com/ricemath/ricemath-ht-hx/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
