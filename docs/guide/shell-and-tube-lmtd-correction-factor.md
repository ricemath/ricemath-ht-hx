# Compute the shell-and-tube LMTD correction factor

The shell-and-tube LMTD correction factor F (dimensionless, P-R method) converts counterflow log mean temperature difference into the driving temperature difference for `Q = UA F LMTD_counterflow`.
Use it for N shells in counterflow series, each with one shell pass and an even number of tube passes.

## Compute F from P and R, then find UA

Choose one stream and keep that choice for both ratios.
For the cold stream, `P = (Tc,out - Tc,in) / (Th,in - Tc,in)` and `R = Ccold / Chot`.
For the hot stream, `P = (Th,in - Th,out) / (Th,in - Tc,in)` and `R = Chot / Ccold`.
The [specification](../../spec/correction.yaml) gives the P-R relation; the [source](../../src/correction.rs) defines the stream convention.

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::{Error, counterflow_lmtd};
    use ricemath_ht_hx::{shell_tube_correction_factor, shell_tube_max_p};
    let (hot_in, hot_out, cold_in, cold_out) = (100.0_f64, 60.0, 20.0, 60.0); // degrees C
    let (c_hot, c_cold) = (2.0, 2.0); // W/K
    let p = (cold_out - cold_in) / (hot_in - cold_in);
    let r = c_cold / c_hot;
    let shells = 1;
    let limit = shell_tube_max_p(r, shells)?;
    assert!(p < limit);
    let f = shell_tube_correction_factor(p, r, shells)?;
    assert!(f > 0.0 && f <= 1.0);
    let lmtd = counterflow_lmtd(hot_in, hot_out, cold_in, cold_out)?; // K
    let duty = c_cold * (cold_out - cold_in); // W
    let ua = duty / (f * lmtd); // W/K
    println!("F {f}, limiting P {limit}, required UA {ua} W/K");
    assert!(matches!(
        shell_tube_correction_factor(1.0_f64, r, shells),
        Err(Error::NoValue { .. })
    ));
    Ok(())
}
```

## Inputs and errors

| Name | Unit | Valid range | Outside the range |
|---|---|---|---|
| `p` | none | finite, in `[0, 1]` | `InvalidInput` `"p"` |
| `r` | none | finite, `>= 0`; may exceed 1 | `InvalidInput` `"r"` |
| `shell_passes` | count of shells | `>= 1` | `InvalidInput` `"shell_passes"` |

For positive R, P must also be below `shell_tube_max_p(r, shell_passes)` and `P R < 1`; otherwise F gives `NoValue`.
At P = 0 or R = 0 the function returns F = 1, after validating all arguments.
A nonfinite computed result gives `NoValue`.
For `InvalidInput`, correct the named input. For `NoValue`, check the stream convention and temperatures; the chosen shell count may not support the target P.

## Accuracy

From the [validation report](../validation-report.json): largest `error / (machine epsilon * row scale)` against 70-digit mpmath values.
These are fixture checks, not a bound for every input. The [specification](../../spec/correction.yaml) covers N = 1, 2, 4 and R from 0 to 4, including values near R = 1.

| Function | worst f64 (rows) | worst f32 (rows) |
|---|---|---|
| `shell_tube_correction_factor` | 1.527 (248) | 1.447 (248) |
| `shell_tube_max_p` | 0.7852 (34) | 0.7310 (34) |

## Pitfalls

- R uses the chosen stream, unlike `Cr = Cmin / Cmax`; do not sort the capacity rates here.
- The limiting P is a boundary, not an admissible design point for positive R. F approaches zero there.
- R = 1 is supported; do not perturb balanced capacity rates to avoid it.
- `shell_passes` counts shells, not tube passes. Other shell arrangements and crossflow F are outside [release scope](../../PLAN.md).
- Multiply the counterflow LMTD by F, not the parallel-flow LMTD.

## Related

- [Compute log mean temperature difference](log-mean-temperature-difference.md)
- [Compute shell-and-tube effectiveness](shell-and-tube-effectiveness.md)
- [Compute heat duty and outlet temperatures](heat-exchanger-duty-and-outlet-temperatures.md)
- [Choose a guide by question](index.md)
- Formulas and citation read states: [spec/correction.yaml](../../spec/correction.yaml)
