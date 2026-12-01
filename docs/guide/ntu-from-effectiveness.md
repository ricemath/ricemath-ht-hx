# Find NTU from heat exchanger effectiveness

To size a heat exchanger, compute the number of transfer units `NTU` from the required effectiveness (epsilon, inverse ε-NTU method) and `Cr = Cmin / Cmax`, then take `UA = NTU * Cmin`. This page covers counterflow, parallel flow and phase change (condenser or evaporator, `Cr = 0`).

## Size a counterflow, parallel-flow or condensing exchanger

Effectiveness is `Q / (Cmin (Th,in - Tc,in))`. The body runs in `tests/doc_examples.rs::ntu_from_effectiveness_block_1`.

```rust
use ricemath_ht_hx::{counterflow_ntu, parallel_flow_ntu, phase_change_ntu};
fn main() -> Result<(), ricemath_ht_hx::Error> {
    let (eps, cr, c_min) = (0.6_f64, 0.5, 1000.0); // c_min in W/K
    let ntu = counterflow_ntu(eps, cr)?;
    println!("counterflow   NTU {ntu:.4}, UA {:.1} W/K", ntu * c_min);
    println!("parallel flow NTU {:.4}", parallel_flow_ntu(eps, cr)?);
    println!("phase change  NTU {:.4}", phase_change_ntu(eps)?);
    Ok(())
}
```

It prints:

```text
counterflow   NTU 1.1192, UA 1119.2 W/K
parallel flow NTU 1.5351
phase change  NTU 0.9163
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `effectiveness` | none | finite, `0 <= effectiveness <= 1` | `InvalidInput` `"effectiveness"` |
| `effectiveness`, counterflow and phase change | none | below 1 | 1 gives `NoValue` |
| `effectiveness`, parallel flow | none | below `1 / (1 + cr)` | at or above gives `NoValue` |
| `cr` (not for phase change) | none | finite, `0 <= cr <= 1` | `InvalidInput` `"cr"` |

## Handle an unattainable effectiveness

`NoValue` means that no finite NTU gives the target: choose another arrangement or a lower target. Body: `ntu_from_effectiveness_block_2`.

```rust
use ricemath_ht_hx::{parallel_flow_ntu, Error};
fn main() {
    // The parallel-flow limit at cr = 0.5 is 1 / 1.5.
    match parallel_flow_ntu(0.8_f64, 0.5) {
        Ok(ntu) => println!("NTU {ntu}"),
        Err(Error::NoValue { reason }) => println!("no NTU: {reason}"),
        Err(other) => println!("{other}"),
    }
}
```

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
