# ricemath-ht-hx

Heat exchanger relations in Rust for `f32` and `f64`: the effectiveness-NTU relations of counterflow,
parallel-flow, shell-and-tube (`N` shells, 2, 4, ... tube passes) and crossflow exchangers (both fluids
unmixed, one fluid mixed, both mixed) and of `Cr = 0`, with the NTU from the effectiveness; the log mean
temperature difference and the correction factor `F` of shell-and-tube exchangers; and the rating of an
exchanger (duty and outlet temperatures). `no_std`, no allocation, no unsafe code, results bit-identical on
every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API, the private solver, the counterflow, parallel-flow and `Cr = 0`
effectiveness, the oracle fixtures of every planned function and the gate. The SkyBuild factory writes the
other functions row by row (`PLAN.md`). Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), against numpy or scipy in float64, and by properties (bounds, the rise with NTU, the limits at
`Cr = 0` and `Cr = 1`, round trips of the inverse functions). Each tolerance is measured for the stated
method and is tight enough that the textbook forms fail where they cancel (a small NTU, `Cr` near 1, `R`
near 1). There is no comparison with another heat-exchanger package or with printed tables yet.

```rust
use ricemath_ht_hx::{counterflow_effectiveness, parallel_flow_effectiveness};

let cf = counterflow_effectiveness(2.0_f64, 0.5).unwrap(); // 0.7746...
let pf = parallel_flow_effectiveness(2.0_f64, 0.5).unwrap(); // 0.6335...
```

The crate is unit-neutral: give all temperatures in one unit, and capacity rates, `UA` and duty in one
consistent set of units (for example W/K, W/K and W). NTU is `UA / Cmin`, `Cr` is `Cmin / Cmax`; NTU,
`Cr`, the effectiveness, `P`, `R` and `F` have no unit.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
