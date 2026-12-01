# Compute crossflow heat exchanger effectiveness

Crossflow effectiveness (ε-NTU method) comes from `NTU = UA / Cmin` and `Cr = Cmin / Cmax`, with a function for each mixing case: both fluids unmixed (exact series), `Cmax` mixed, `Cmin` mixed, and both mixed. All values have no unit.

## Compute unmixed, one-mixed and both-mixed effectiveness

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    // Name the mixed stream by its capacity rate, not by hot or cold.
    use ricemath_ht_hx::{Error, crossflow_unmixed_effectiveness, crossflow_unmixed_ntu};
    use ricemath_ht_hx::{crossflow_both_mixed_effectiveness, crossflow_cmax_mixed_effectiveness};
    use ricemath_ht_hx::{crossflow_cmax_mixed_ntu, crossflow_cmin_mixed_effectiveness};
    let (ua, c_min, c_max) = (1500.0_f64, 1000.0, 2000.0); // all W/K
    let (ntu, cr) = (ua / c_min, c_min / c_max);
    let unmixed = crossflow_unmixed_effectiveness(ntu, cr)?;
    println!("both unmixed {unmixed:.4}"); // 0.6597
    let larger_mixed = crossflow_cmax_mixed_effectiveness(ntu, cr)?;
    println!("Cmax mixed   {larger_mixed:.4}"); // 0.6438
    let smaller_mixed = crossflow_cmin_mixed_effectiveness(ntu, cr)?;
    println!("Cmin mixed   {smaller_mixed:.4}"); // 0.6519
    let both = crossflow_both_mixed_effectiveness(ntu, cr)?;
    println!("both mixed   {both:.4}"); // 0.6377
    println!("unmixed NTU  {:.4}", crossflow_unmixed_ntu(unmixed, cr)?); // 1.5000
    if let Err(Error::NoValue { reason }) = crossflow_cmax_mixed_ntu(0.9, cr) {
        println!("no NTU: {reason}"); // 0.9 is above the limit at cr = 0.5
    }
    Ok(())
}
```

## Inputs and errors

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `ntu` | none | finite, `>= 0` | `InvalidInput` `"ntu"` |
| `ntu`, both unmixed | none | at most `1e6` | `InvalidInput` `"ntu"` |
| `cr` | none | finite, `0 <= cr <= 1` | `InvalidInput` `"cr"` |
| `effectiveness` (inverses) | none | finite in `[0, 1]`, below the arrangement limit | `InvalidInput`, or `NoValue` at the limit |

For `InvalidInput`, check units and the named input. For `NoValue`, lower the target or change the mixing arrangement.
The one-mixed inverse limits are `(1 - exp(-Cr)) / Cr` for `Cmax` mixed and `1 - exp(-1 / Cr)` for `Cmin` mixed; both are 1 at `Cr = 0`.
`crossflow_unmixed_ntu` solves numerically. If it returns `NoConvergence`, report the inputs and error; do not use a partial result.

## Accuracy

From the [validation report](../validation-report.json): largest `error / (machine epsilon * row scale)` against 70-digit mpmath values, with the number of fixture rows. These are not bounds for every input.

| Function | worst f64 (rows) | worst f32 (rows) |
|---|---|---|
| `crossflow_unmixed_effectiveness` | 16.50 (152) | 10.00 (152) |
| `crossflow_cmax_mixed_effectiveness` | 1.570 (151) | 0.710 (151) |
| `crossflow_cmin_mixed_effectiveness` | 0.852 (151) | 0.898 (151) |
| `crossflow_both_mixed_effectiveness` | 1.157 (151) | 1.089 (151) |
| `crossflow_unmixed_ntu` | 6.544 (61) | 7.814 (59) |
| `crossflow_cmax_mixed_ntu` | 0.697 (134) | 0.629 (116) |
| `crossflow_cmin_mixed_ntu` | 1.790 (132) | 0.413 (124) |

## Pitfalls

- Swapping the `Cmax`-mixed and `Cmin`-mixed functions gives a different result unless `cr` is 0 or 1.
- Both-mixed effectiveness has a maximum in NTU when `cr > 0`: a larger exchanger can give a lower value.
- For `crossflow_unmixed_ntu` with `cr > 0`, the target must be below the forward value at NTU `1e6`.
- Near a limit, prefer `f64`.

## Related

- [Compute effectiveness from NTU](effectiveness-from-ntu.md)
- [Find NTU from effectiveness](ntu-from-effectiveness.md)
- [Compute shell-and-tube effectiveness](shell-and-tube-effectiveness.md)
- Specs: [unmixed](../../spec/crossflow_unmixed.yaml), [mixed](../../spec/crossflow_mixed.yaml), [unmixed inverse](../../spec/crossflow_inverse.yaml)
