# Compute log mean temperature difference (LMTD)

The log mean temperature difference (LMTD, logarithmic mean ΔT, in K) of a heat exchanger is `(ΔTa - ΔTb) / ln(ΔTa / ΔTb)`, from the temperature differences at its two ends, or from the four end temperatures in counterflow or parallel flow.

## Compute LMTD from end differences or four temperatures

Temperatures here are in degrees C, so each result is in K. The body runs in `tests/doc_examples.rs::log_mean_temperature_difference_block_1`.

```rust
use ricemath_ht_hx::{counterflow_lmtd, log_mean_temperature_difference, parallel_flow_lmtd};
fn main() -> Result<(), ricemath_ht_hx::Error> {
    let direct = log_mean_temperature_difference(60.0_f64, 30.0)?; // K, K
    // Order: hot in, hot out, cold in, cold out (degrees C).
    let counter = counterflow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
    let parallel = parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 50.0)?;
    println!("end differences {direct:.4} K");
    println!("counterflow     {counter:.4} K");
    println!("parallel flow   {parallel:.4} K");
    Ok(())
}
```

It prints:

```text
end differences 43.2809 K
counterflow     44.8142 K
parallel flow   33.6629 K
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `dt_a`, `dt_b` | K (temperature differences) | finite, `> 0` | `InvalidInput` with the name |
| `t_hot_in`, `t_hot_out`, `t_cold_in`, `t_cold_out` | degrees C or K, one scale | finite | `InvalidInput` with the name |
| counterflow ends: `t_hot_in - t_cold_out`, `t_hot_out - t_cold_in` | K | finite, `> 0` | `NoValue` |
| parallel ends: `t_hot_in - t_cold_in`, `t_hot_out - t_cold_out` | K | finite, `> 0` | `NoValue` |

## Handle a temperature cross

An end difference that is zero or negative gives `NoValue` from the four-temperature functions, and `InvalidInput` from `log_mean_temperature_difference`. Body: `log_mean_temperature_difference_block_2`.

```rust
use ricemath_ht_hx::{parallel_flow_lmtd, Error};
fn main() {
    // The cold outlet is hotter than the hot outlet.
    match parallel_flow_lmtd(100.0_f64, 60.0, 20.0, 70.0) {
        Ok(lmtd) => println!("{lmtd} K"),
        Err(Error::NoValue { reason }) => println!("no LMTD: {reason}"),
        Err(other) => println!("{other}"),
    }
}
```

## Accuracy

From the [validation report](../validation-report.json): largest `error / (machine epsilon * row scale)` against 70-digit mpmath values. For the four-temperature functions the scale includes the rounding of the inputs. These are fixture checks, not a bound for every input.

| Function | worst f64 (rows) | worst f32 (rows) |
|---|---|---|
| `log_mean_temperature_difference` | 0.989 (81) | 0.859 (81) |
| `counterflow_lmtd` | 0.203 (22) | 0.009 (22) |
| `parallel_flow_lmtd` | 0.054 (20) | 0.023 (20) |

## Pitfalls

- Pass differences, not absolute temperatures, to `log_mean_temperature_difference`.
- Use one scale for all four temperatures; do not mix degrees C, K or degrees F.
- Equal end differences are valid and give that difference.
- When end temperatures are close, subtraction loses digits of the inputs, especially in `f32`.
- Shell-and-tube exchangers need a correction factor F on the counterflow LMTD: `Q = UA F LMTD`.

## Related

- `shell_tube_correction_factor` (the factor F): [source](../../src/correction.rs)
- [Compute shell-and-tube effectiveness](shell-and-tube-effectiveness.md)
- [Compute effectiveness from NTU](effectiveness-from-ntu.md)
- Formulas and citations: [spec/lmtd.yaml](../../spec/lmtd.yaml)
