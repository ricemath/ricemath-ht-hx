# Compute heat exchanger duty and outlet temperatures

Heat exchanger rating computes heat duty Q (W) and hot and cold outlet temperatures (degrees C or K) from inlet temperatures, heat capacity rates and UA (W/K), using the effectiveness-NTU method for the selected flow arrangement.
The crate is unit-neutral; these units form one consistent example.

## Rate an exchanger from inlet conditions and UA

Use `rate` when the outlets are unknown. It computes `Cmin`, `Cr = Cmin / Cmax`, `NTU = UA / Cmin` and effectiveness for you.
Use `effectiveness` when only the dimensionless result is needed and the arrangement is selected at runtime.

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Arrangement, effectiveness, rate};
    let arrangement = Arrangement::Counterflow;
    let (hot_in, cold_in) = (100.0_f64, 20.0); // degrees C
    let (c_hot, c_cold, ua) = (2.0, 2.0, 2.0); // W/K
    let c_min = c_hot; // Equal capacity rates in this example.
    let eps = effectiveness(arrangement, ua / c_min, c_min / c_cold)?;
    let rated = rate(arrangement, hot_in, cold_in, c_hot, c_cold, ua)?;
    assert_eq!(eps, 0.5);
    assert_eq!(rated.duty, 80.0); // W
    assert_eq!((rated.t_hot_out, rated.t_cold_out), (60.0, 60.0)); // degrees C
    assert_eq!(c_hot * (hot_in - rated.t_hot_out), rated.duty);
    assert_eq!(c_cold * (rated.t_cold_out - cold_in), rated.duty);
    // Zero conductance gives no heat transfer.
    let idle = rate(arrangement, hot_in, cold_in, c_hot, c_cold, 0.0)?;
    assert_eq!(idle.duty, 0.0);
    assert_eq!((idle.t_hot_out, idle.t_cold_out), (hot_in, cold_in));
    Ok(())
}
```

Select `Counterflow`, `ParallelFlow`, `ShellTube { shell_passes }`, `CrossflowUnmixed`, `CrossflowCmaxMixed`, `CrossflowCminMixed` or `CrossflowBothMixed` from [Arrangement](../../src/arrangement.rs).
For a fixed arrangement, the direct functions in the [guide index](index.md) also compute effectiveness.

## Inputs and errors

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `t_hot_in` | degrees C or K | finite | `InvalidInput` `"t_hot_in"` |
| `t_cold_in` | same scale as hot inlet | finite, `<= t_hot_in` | `InvalidInput` `"t_cold_in"` |
| `c_hot`, `c_cold` | W/K, heat capacity rate `m cp` | finite, `> 0` | `InvalidInput` with the name |
| `ua` | W/K, overall conductance `U A` | finite, `>= 0` | `InvalidInput` `"ua"` |

Inputs are checked in argument order. Equal inlet temperatures are valid and give zero duty for valid arrangement inputs.
Arrangement errors pass through: shell count must be at least 1; both-unmixed crossflow requires derived NTU at most `1e6`.
For `effectiveness`, NTU must be finite and nonnegative, and Cr finite in `[0, 1]`.
A nonfinite derived NTU gives `InvalidInput` `"ntu"`; a nonfinite rating result gives `NoValue`.
Correct the named input and check units before retrying. Propagate other errors with `?`.

## Accuracy

From the [validation report](../validation-report.json): largest `error / (machine epsilon * row scale)` against 70-digit mpmath values.
The rating scale includes input rounding. These are fixture checks, not a universal relative-error bound.

| Function | worst f64 (rows) | worst f32 (rows) |
|---|---|---|
| `effectiveness` | 6.077 (105) | 3.294 (105) |
| `rate` | 11.20 (236) | 8.000 (236) |

## Pitfalls

- Capacity rate means mass flow rate times specific heat, not mass flow rate alone.
- Keep UA and both capacity rates in the same unit; do not mix W/K and kW/K.
- `ua` is conductance, not area. Rating does not choose a heat-transfer coefficient or a fouling resistance.
- A phase-change model uses [Cr = 0 effectiveness](effectiveness-from-ntu.md); `rate` requires two finite positive capacity rates.
- Both-mixed crossflow effectiveness can fall as NTU rises. Do not assume that more UA always increases duty for that arrangement.

## Related

- [Find NTU from effectiveness](ntu-from-effectiveness.md) to obtain UA from a target
- [Compute shell-and-tube effectiveness](shell-and-tube-effectiveness.md)
- [Compute crossflow effectiveness](crossflow-effectiveness.md)
- [Compute log mean temperature difference](log-mean-temperature-difference.md) when outlets are known
- Formulas, energy-balance properties and citation read states: [spec/rating.yaml](../../spec/rating.yaml)
