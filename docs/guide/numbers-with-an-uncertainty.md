# Use numbers with an uncertainty

Use this page when your inputs are measured and you want to know how much the result can vary. If you only need the value, use the plain call: you do not need this page.

## When to use it

Give each input a measured number: a value and a standard deviation (`std_dev`). The call gives the same value as the plain call, and adds the `std_dev` of the result.

- `std_dev` is one standard deviation of the input, in the unit of the input. For a temperature it is a difference.
- `std_dev` of 0 means the input is exact. If all inputs are exact, the result has `std_dev` 0.
- A `std_dev` that is negative, infinite or NaN gives an error that names `std_dev`.

## Without uncertainty nothing changes

The plain call has the same name, arguments, type, error messages and speed as before. It takes no new argument. You install nothing more. A program that does not use uncertainty does not need to change.

## Plain call and uncertain call side by side

The function is `counterflow_effectiveness`. In Rust the uncertain form has the suffix `_u`, and the example checks its output.

```rust
fn main() {
    use ricemath_ht_hx::counterflow_effectiveness;
    use ricemath_ht_hx::uncertain::Measured;
    use ricemath_ht_hx::uncertain_part3::counterflow_effectiveness_u;
    // Plain call.
    let plain = counterflow_effectiveness(2.0_f64, 0.5).unwrap();
    // Uncertain call: one measured number (value, std_dev) for each input, in the same order.
    let ntu = Measured::new(2.0_f64, 0.01).unwrap();
    let cr = Measured::exact(0.5_f64);
    let result = counterflow_effectiveness_u(ntu, cr).unwrap();
    assert_eq!(result.value, plain); // the same bits as the plain call
    println!("{plain}"); // 0.7746003264394359
    println!("{result}"); // 0.7746003264394359 +/- 0.001381023432008865
    // A warning: ntu of 0.01 with std_dev 0.01 is within 2 standard deviations of its limit 0.
    let near = counterflow_effectiveness_u(Measured::new(0.01_f64, 0.01).unwrap(), cr).unwrap();
    println!("{near}"); // 0.00992553778839195 +/- 0.009851609514676063 (warning: near_limit: ntu)
    // A bad std_dev.
    let bad = Measured::new(2.0_f64, -1.0).unwrap_err();
    println!("{bad}"); // std_dev is negative, infinite or NaN
}
```

| Plain call | Uncertain call |
|---|---|
| `counterflow_effectiveness(ntu, cr)` gives a number | `counterflow_effectiveness_u(Measured, Measured)` gives the value, the `std_dev` and a warning |

The same call in the other languages (see each language page for the full text):

| Language | Plain call | Uncertain call |
|---|---|---|
| Python | `hx.counterflow_effectiveness(2.0, 0.5)` | `hx.counterflow_effectiveness(ntu_u, 0.5)`, with `ntu_u` a number that has `nominal` and `std_dev` |
| JavaScript | `m.f64.counterflowEffectiveness(2, 0.5)` | `m.f64.counterflowEffectiveness({ value: 2, stdDev: 0.01 }, 0.5)` |
| Java | `Hthx.counterflowEffectiveness(2.0, 0.5)` | `Hthx.counterflowEffectiveness(new Measured(2.0, 0.01), new Measured(0.5, 0.0))` |
| C# | `Hthx.CounterflowEffectiveness(2.0, 0.5)` | `Hthx.CounterflowEffectiveness(new Measured(2.0, 0.01), Measured.Exact(0.5))`, which gives an `UncertainResult` with `Value`, `StdDev`, `Gradient` and `Warnings` |

For JavaScript, Perl and MATLAB the inputs count as independent. Pass a correlation matrix when they are linked (see below).

## Warnings

If an input plus or minus 2 `std_dev` leaves its range, you get the full result and a warning `near_limit` that names the input. It is not a failure. A nominal value outside the range is an error, as in the plain call. In Rust the warning is in the `warning` field and in the printed text. In Python and JavaScript it is in the `warnings` list.

At a corner (a place where the formula changes, within 2 standard deviations of the nominal point, with a small step in the value) the larger `std_dev` of the sides is given, with the `near_limit` warning.

## An output that is unavailable

At a jump (the same place with a large step) that output is unavailable, and you get the reason instead of a wrong `+/-`. The other outputs of the call are normal. If the function has one output, or no output is left, the call gives an error. Move the nominal value away from the jump, or use the plain call.

## Correlated inputs

Inputs are independent by default. If two inputs are linked, for example two temperatures that share one offset, pass a correlation matrix to the `_propagate` call (Rust) or as the last argument (other languages). The variance of the result is the sum over i and j of `g[i] g[j] u[i] u[j] r[i][j]`, with `g` the partial derivatives, `u` the standard deviations and `r` the correlation matrix.

## The method is first order

The `std_dev` comes from the first derivatives at the nominal point. It is a good guide when the `std_dev` of the inputs is small compared with the scale on which the function bends. For large `std_dev` the real spread can differ.

## One type for all ricemath libraries

`Measured`, `Uncertain` and `Warning` are the shared types of `ricemath-core` (`ricemath_core::measured`). A `Measured` value that you make for one ricemath library goes into this library with no conversion. `Measured::from_fraction` makes an input with no uncertainty from an exact fraction.

## Related

- [Functions](../pages/functions.md): the uncertain form of each function, with its limits, corners and jumps.
- [Compute effectiveness from NTU](effectiveness-from-ntu.md)
