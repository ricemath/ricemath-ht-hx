# Compute heat exchanger effectiveness from NTU

Heat exchanger effectiveness (epsilon, ε-NTU method) comes from the number of transfer units `NTU = UA / Cmin` and the capacity rate ratio `Cr = Cmin / Cmax`; all three have no unit. This page covers counterflow, parallel flow (cocurrent) and phase change (condenser or evaporator, `Cr = 0`).

## Compute counterflow, parallel-flow and condenser effectiveness

The body runs in `tests/doc_examples.rs::effectiveness_from_ntu_block_1`.

```rust
use ricemath_ht_hx::{counterflow_effectiveness, parallel_flow_effectiveness, phase_change_effectiveness};
fn main() -> Result<(), ricemath_ht_hx::Error> {
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max); // 1.5 and 0.5
    println!("counterflow   {:.4}", counterflow_effectiveness(ntu, cr)?);
    println!("parallel flow {:.4}", parallel_flow_effectiveness(ntu, cr)?);
    println!("phase change  {:.4}", phase_change_effectiveness(ntu)?);
    Ok(())
}
```

It prints:

```text
counterflow   0.6908
parallel flow 0.5964
phase change  0.7769
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `ntu` | none (`UA` and `Cmin` in one unit, e.g. W/K) | finite, `>= 0` | `InvalidInput` `"ntu"` |
| `cr` (not for phase change) | none | finite, `0 <= cr <= 1` | `InvalidInput` `"cr"` |

## Handle invalid input

Inputs are checked in argument order. A result that is not finite gives `NoValue`. `Error` is non-exhaustive, so keep a wildcard arm. Body: `effectiveness_from_ntu_block_2`.

```rust
use ricemath_ht_hx::{counterflow_effectiveness, Error};
fn main() {
    // Cmax / Cmin = 2 supplied by mistake.
    match counterflow_effectiveness(1.5_f64, 2.0) {
        Ok(eps) => println!("effectiveness {eps}"),
        Err(Error::InvalidInput { name, reason }) => println!("bad {name}: {reason}"),
        Err(other) => println!("{other}"),
    }
}
```

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest `error / (machine epsilon * row scale)` against 70-digit mpmath values; it is not a percentage. These are fixture checks (NTU 0 to 1e4), not a bound for every input.

| Function | worst f64 | worst f32 | rows (each type) |
|---|---|---|---|
| `counterflow_effectiveness` | 0.975 | 1.252 | 151 |
| `parallel_flow_effectiveness` | 1.000 | 0.698 | 151 |
| `phase_change_effectiveness` | 0.000 | 0.331 | 19 |

## Pitfalls

- `cr` is `Cmin / Cmax`, never `Cmax / Cmin` and never hot over cold without sorting.
- `ntu` uses `Cmin`. `UA` in W/K needs capacity rates `m cp` in W/K, not mass flow rates.
- Parallel flow cannot exceed `1 / (1 + cr)`, however large `ntu` is.
- `cr = 1` (balanced counterflow) is valid and gives `NTU / (1 + NTU)`.
- With `f32` the result carries single precision only; use `f64` when small differences matter.

## Related

- [Find NTU from effectiveness](ntu-from-effectiveness.md)
- [Compute shell-and-tube effectiveness](shell-and-tube-effectiveness.md)
- [Compute crossflow effectiveness](crossflow-effectiveness.md)
- `effectiveness` (choose the [arrangement](../../src/arrangement.rs) at run time) and `rate` (duty and outlet temperatures), in [rating](../../src/rating.rs)
- Formulas and citations: [spec/flow.yaml](../../spec/flow.yaml)
