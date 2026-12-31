# Worked examples

These examples show daily calculations with the library.
Each example gives the situation, the code and the printed result.

## Find how well a counterflow exchanger transfers heat

A counterflow exchanger has a transfer-unit count (NTU) of 2.0 and a capacity ratio (Cr) of 0.5.
Both values are dimensionless.
The result is the effectiveness: the share of the highest possible heat transfer that the exchanger reaches.

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::counterflow_effectiveness;

    let ntu = 2.0_f64; // NTU, no unit.
    let cr = 0.5_f64; // Cmin / Cmax, no unit.
    let effectiveness = counterflow_effectiveness(ntu, cr)?;
    println!("effectiveness: {effectiveness:.6}");
    Ok(())
}
```

```python
import pyrmathhthx as hx

effectiveness = hx.counterflow_effectiveness(2.0, 0.5)
print(f"effectiveness: {effectiveness:.6f}")
```

<!-- expected output of example-1 -->
```text
effectiveness: 0.774600
```

This result means that the exchanger reaches about 77 % of the highest possible heat transfer.

## Find the NTU that a counterflow exchanger needs

A design needs an effectiveness of 0.6 from a counterflow exchanger with a capacity ratio (Cr) of 0.5.
Both values are dimensionless.
The result is the NTU: the heat transfer area times the overall heat transfer coefficient, divided by the smaller capacity rate.

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::counterflow_ntu;

    let effectiveness = 0.6_f64; // Share of the highest possible heat transfer, no unit.
    let cr = 0.5_f64; // Cmin / Cmax, no unit.
    let ntu = counterflow_ntu(effectiveness, cr)?;
    println!("NTU: {ntu:.6}");
    Ok(())
}
```

```python
import pyrmathhthx as hx

ntu = hx.counterflow_ntu(0.6, 0.5)
print(f"NTU: {ntu:.6f}")
```

<!-- expected output of example-2 -->
```text
NTU: 1.119232
```

This result means that the exchanger needs an NTU of about 1.12 to reach an effectiveness of 0.6.

## Find the average temperature difference of a counterflow exchanger

Hot water cools from 100 °C to 80 °C.
Cold water warms from 20 °C to 40 °C.
The result is the log mean temperature difference (LMTD) in °C.

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::counterflow_lmtd;

    // Temperatures in degrees C.
    let lmtd = counterflow_lmtd(100.0_f64, 80.0, 20.0, 40.0)?;
    println!("LMTD: {lmtd:.6} C");
    Ok(())
}
```

```python
import pyrmathhthx as hx

lmtd = hx.counterflow_lmtd(100.0, 80.0, 20.0, 40.0)
print(f"LMTD: {lmtd:.6f} C")
```

<!-- expected output of example-3 -->
```text
LMTD: 60.000000 C
```

This result means that both ends of the exchanger have a temperature difference of 60 °C, so the average difference is 60 °C.

## Find the effectiveness of a shell-and-tube exchanger with two shell passes

A shell-and-tube exchanger has an NTU of 2.0 and a capacity ratio (Cr) of 0.5.
It has two shell passes.
Both values are dimensionless.
The result is the effectiveness of the exchanger.

```rust
fn main() -> Result<(), ricemath_ht_hx::Error> {
    use ricemath_ht_hx::shell_tube_effectiveness;

    let ntu = 2.0_f64; // NTU, no unit.
    let cr = 0.5_f64; // Cmin / Cmax, no unit.
    let effectiveness = shell_tube_effectiveness(ntu, cr, 2)?;
    println!("effectiveness: {effectiveness:.6}");
    Ok(())
}
```

```python
import pyrmathhthx as hx

effectiveness = hx.shell_tube_effectiveness(2.0, 0.5, 2)
print(f"effectiveness: {effectiveness:.6f}")
```

<!-- expected output of example-4 -->
```text
effectiveness: 0.752227
```

This result means that this exchanger reaches about 75 % of the highest possible heat transfer for this NTU and Cr.
