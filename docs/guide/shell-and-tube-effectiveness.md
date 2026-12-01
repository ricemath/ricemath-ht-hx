# Compute shell-and-tube heat exchanger effectiveness

Shell-and-tube effectiveness (ε-NTU method, 1-2, 2-4 and other multi-pass exchangers) comes from `NTU = UA / Cmin`, `Cr = Cmin / Cmax` and the number of shell passes `N`; each shell has 1 shell pass and 2, 4, ... tube passes, and the `N` equal shells are in counterflow series. All values have no unit.

## Compute effectiveness for N shells, and NTU from effectiveness

`ntu` is for the whole exchanger, not one shell. The body runs in `tests/doc_examples.rs::shell_and_tube_effectiveness_block_1`.

```rust
use ricemath_ht_hx::{shell_tube_effectiveness, shell_tube_ntu};
fn main() -> Result<(), ricemath_ht_hx::Error> {
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max);
    for shells in [1_u32, 2, 4] {
        let eps = shell_tube_effectiveness(ntu, cr, shells)?;
        let back = shell_tube_ntu(eps, cr, shells)?;
        println!("{shells} shell(s): effectiveness {eps:.4}, NTU {back:.4}");
    }
    Ok(())
}
```

It prints:

```text
1 shell(s): effectiveness 0.6385, NTU 1.5000
2 shell(s): effectiveness 0.6768, NTU 1.5000
4 shell(s): effectiveness 0.6872, NTU 1.5000
```

## Inputs

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `ntu` (forward) | none | finite, `>= 0` | `InvalidInput` `"ntu"` |
| `effectiveness` (inverse) | none | finite, `0 <= effectiveness <= 1` | `InvalidInput` `"effectiveness"` |
| `effectiveness` (inverse) | none | below the limit for this `cr` and `N` | at or above gives `NoValue` |
| `cr` | none | finite, `0 <= cr <= 1` | `InvalidInput` `"cr"` |
| `shell_passes` | count of shells | `>= 1` | `InvalidInput` `"shell_passes"` |

## Handle a target that the shells cannot reach

For one shell the limit is `2 / (1 + Cr + sqrt(1 + Cr^2))`. Try more shells. Body: `shell_and_tube_effectiveness_block_2`.

```rust
use ricemath_ht_hx::{shell_tube_ntu, Error};
fn main() {
    for shells in [1_u32, 2] {
        match shell_tube_ntu(0.8_f64, 0.5, shells) {
            Ok(ntu) => println!("{shells} shell(s): NTU {ntu:.4}"),
            Err(Error::NoValue { reason }) => println!("{shells} shell(s): {reason}"),
            Err(other) => println!("{other}"),
        }
    }
}
```

## Accuracy

From the [validation report](../validation-report.json). `worst` is the largest `error / (machine epsilon * row scale)` against 70-digit mpmath values; for the inverse the scale includes the condition of the root. The fixtures cover `N` = 1, 2 and 4; they are not a bound for every input.

| Function | worst f64 (rows) | worst f32 (rows) |
|---|---|---|
| `shell_tube_effectiveness` | 2.235 (440) | 1.813 (440) |
| `shell_tube_ntu` | 0.916 (392) | 0.766 (353) |

## Pitfalls

- `shell_passes` counts shells, not tube passes: a 1-4 exchanger is `shell_passes = 1`.
- The one-shell relation is the 1-2 exchanger relation, used as the usual model for 4, 6, ... tube passes.
- Do not pass NTU per shell.
- Near the limit, NTU is very sensitive to effectiveness, more so in `f32`.

## Related

- [Compute effectiveness from NTU](effectiveness-from-ntu.md) (counterflow, which more shells approach)
- [Find NTU from effectiveness](ntu-from-effectiveness.md)
- `shell_tube_correction_factor` and `shell_tube_max_p` (LMTD correction factor F): [source](../../src/correction.rs)
- [Compute log mean temperature difference](log-mean-temperature-difference.md)
- Formulas and citations: [spec/shell_tube.yaml](../../spec/shell_tube.yaml)
