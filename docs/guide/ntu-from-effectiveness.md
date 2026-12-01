# Find NTU from heat exchanger effectiveness

To size a heat exchanger, compute the number of transfer units `NTU` from the required effectiveness (epsilon, inverse ε-NTU method) and `Cr = Cmin / Cmax`, then take `UA = NTU * Cmin`. This page covers counterflow, parallel flow and phase change (condenser or evaporator, `Cr = 0`).

## Size a counterflow, parallel-flow or condensing exchanger (effectiveness = `Q / (Cmin (Th,in - Tc,in))`)

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Error, counterflow_ntu, parallel_flow_ntu, phase_change_ntu};
    let (eps, cr, c_min) = (0.6_f64, 0.5, 1000.0); // c_min in W/K
    let ntu = counterflow_ntu(eps, cr)?;
    println!("counterflow   NTU {ntu:.4}, UA {:.1} W/K", ntu * c_min); // 1.1192, 1119.2
    println!("parallel flow NTU {:.4}", parallel_flow_ntu(eps, cr)?); // 1.5351
    println!("phase change  NTU {:.4}", phase_change_ntu(eps)?); // 0.9163
    // Unattainable: the parallel-flow limit at cr = 0.5 is 1 / 1.5.
    if let Err(Error::NoValue { reason }) = parallel_flow_ntu(0.8, cr) {
        println!("no NTU: {reason}");
    }
    Ok(())
}
```

## Inputs and errors

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `effectiveness` | none | finite, `0 <= effectiveness <= 1` | `InvalidInput` `"effectiveness"` |
| `effectiveness`, counterflow and phase change | none | below 1 | 1 gives `NoValue` |
| `effectiveness`, parallel flow | none | below `1 / (1 + cr)` | at or above gives `NoValue` |
| `cr` (not for phase change) | none | finite, `0 <= cr <= 1` | `InvalidInput` `"cr"` |

`NoValue` means that no finite NTU gives the target: choose another arrangement or a lower target.
For `InvalidInput`, correct the named input; check that `cr` is the smaller capacity rate divided by the larger.

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest `error / (machine epsilon * row scale)` against 70-digit mpmath values. For an inverse, the row scale includes the condition of the root, so it is not a relative error. These are fixture checks, not a bound for every input.

| Function | worst f64 (rows) | worst f32 (rows) |
|---|---|---|
| `counterflow_ntu` | 0.435 (131) | 0.444 (123) |
| `parallel_flow_ntu` | 0.493 (128) | 0.383 (115) |
| `phase_change_ntu` | 0.000 (17) | 0.162 (15) |

## Pitfalls

- Near the limit, a small change in effectiveness makes a large change in NTU; this is worse in `f32`.
- The parallel-flow limit is below 1, although the input check accepts values up to 1.
- Do not use `phase_change_ntu` when `Cr` is not 0, or the parallel-flow inverse for counterflow.
- The result is `UA / Cmin`: multiply by `Cmin`, not `Cmax`, to get `UA`.

## Related

- [Compute effectiveness from NTU](effectiveness-from-ntu.md)
- [Compute shell-and-tube effectiveness](shell-and-tube-effectiveness.md) (includes `shell_tube_ntu`)
- [Compute crossflow effectiveness](crossflow-effectiveness.md) (includes the crossflow inverses)
- Formulas and citations: [source](../../src/flow_inverse.rs), [spec/flow_inverse.yaml](../../spec/flow_inverse.yaml)
