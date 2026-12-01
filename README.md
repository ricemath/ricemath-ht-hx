# ricemath-ht-hx

Heat exchanger relations in Rust for `f32` and `f64`: the effectiveness-NTU relations of counterflow,
parallel-flow, shell-and-tube (`N` shells, 2, 4, ... tube passes) and crossflow exchangers (both fluids
unmixed, one fluid mixed, both mixed) and of `Cr = 0`, with the NTU from the effectiveness; the log mean
temperature difference and the correction factor `F` of shell-and-tube exchangers; and the rating of an
exchanger (duty and outlet temperatures). `no_std`, no allocation, no unsafe code, results bit-identical on
every platform (all transcendental math through `libm`).

## Status: release 0.1 is ready for the owner

Release 0.1 is ready for the owner. Nothing is on crates.io yet. The crate has `publish = false`; the
owner does the first publish (`docs/release-checklist-0.1.md`).

Every function is checked against an mpmath oracle at 70 digits (two independent calculations that must
agree), against numpy or scipy in float64, and by properties (bounds, the rise with NTU, the limits at
`Cr = 0` and `Cr = 1`, round trips of the inverse functions). Each tolerance is measured for the stated
method and is tight enough that the textbook forms fail where they cancel (a small NTU, `Cr` near 1, `R`
near 1). There is no comparison with another heat-exchanger package or with printed tables yet.

```rust
use ricemath_ht_hx::{counterflow_effectiveness, parallel_flow_effectiveness, rate, Arrangement};

let cf = counterflow_effectiveness(2.0_f64, 0.5).unwrap(); // 0.7746...
let pf = parallel_flow_effectiveness(2.0_f64, 0.5).unwrap(); // 0.6335...

let rated = rate(
    Arrangement::ShellTube { shell_passes: 2 },
    100.0_f64,
    20.0,
    2.0,
    2.0,
    2.0,
)
.unwrap();
// duty about 78.38; outlets about 60.81 and 59.19
let _ = (rated.duty, rated.t_hot_out, rated.t_cold_out);
```

The crate is unit-neutral: give all temperatures in one unit, and capacity rates, `UA` and duty in one
consistent set of units (for example W/K, W/K and W). NTU is `UA / Cmin`, `Cr` is `Cmin / Cmax`; NTU,
`Cr`, the effectiveness, `P`, `R` and `F` have no unit.

## Functions

One row for each of the 22 public functions. "What it gives" is the spec field `summary` (the clause for that function). "Stated range" is the spec field `range_note`, in short form. The route O columns are the `worst` field of `docs/validation-report.json`: the largest `|y - o| / (eps * scale)` on the route O rows.

| Function | What it gives | Stated range | Route O f64 | Route O f32 |
|---|---|---|---|---|
| `shell_tube_correction_factor` | the LMTD correction factor `F` of a shell-and-tube exchanger with `N` shells from `P` and `R` | `p` in `[0, 1]`; `r` >= 0; `shell_passes` >= 1; `NoValue` when `P R` >= 1 or `P` is at or above the largest `P` | 1.527e0 | 1.447e0 |
| `shell_tube_max_p` | the largest `P` that has an `F` | `r` >= 0; `shell_passes` >= 1 | 7.852e-1 | 7.310e-1 |
| `crossflow_unmixed_ntu` | the NTU of a crossflow exchanger with both fluids unmixed, from the effectiveness | effectiveness in `[0, 1]`; `cr` in `[0, 1]`; `NoValue` at or above the effectiveness at NTU = 1e6 | 6.544e0 | 7.814e0 |
| `crossflow_cmax_mixed_effectiveness` | the effectiveness of a crossflow exchanger with the `Cmax` stream mixed | `ntu` >= 0; `cr` in `[0, 1]`; `NoValue` at or above `(1 - exp(-Cr)) / Cr` | 1.570e0 | 7.095e-1 |
| `crossflow_cmin_mixed_effectiveness` | the effectiveness of a crossflow exchanger with the `Cmin` stream mixed | `ntu` >= 0; `cr` in `[0, 1]`; `NoValue` at or above 1 | 8.515e-1 | 8.984e-1 |
| `crossflow_both_mixed_effectiveness` | the effectiveness of a crossflow exchanger with both streams mixed | `ntu` >= 0; `cr` in `[0, 1]`; a maximum in NTU; no inverse in 0.1 | 1.157e0 | 1.089e0 |
| `crossflow_cmax_mixed_ntu` | the NTU of the one-mixed case with the `Cmax` stream mixed | effectiveness in `[0, 1]`; `cr` in `[0, 1]`; `NoValue` at or above `(1 - exp(-Cr)) / Cr` | 6.971e-1 | 6.292e-1 |
| `crossflow_cmin_mixed_ntu` | the NTU of the one-mixed case with the `Cmin` stream mixed | effectiveness in `[0, 1]`; `cr` in `[0, 1]`; `NoValue` at or above 1 | 1.790e0 | 4.128e-1 |
| `crossflow_unmixed_effectiveness` | the effectiveness of a crossflow exchanger with both fluids unmixed, by its exact series | `ntu` finite, >= 0 and <= 1e6; `cr` in `[0, 1]` | 1.650e1 | 1.000e1 |
| `counterflow_effectiveness` | the effectiveness of a counterflow exchanger from NTU and `Cr` | `ntu` >= 0; `cr` in `[0, 1]` | 9.754e-1 | 1.252e0 |
| `parallel_flow_effectiveness` | the effectiveness of a parallel-flow exchanger from NTU and `Cr` | `ntu` >= 0; `cr` in `[0, 1]` | 1.000e0 | 6.978e-1 |
| `phase_change_effectiveness` | the effectiveness of any exchanger at `Cr = 0` | `ntu` >= 0 | 0.000e0 | 3.311e-1 |
| `counterflow_ntu` | the NTU of a counterflow exchanger from the effectiveness | effectiveness in `[0, 1]`; `cr` in `[0, 1]`; `NoValue` at or above 1 | 4.353e-1 | 4.437e-1 |
| `parallel_flow_ntu` | the NTU of a parallel-flow exchanger from the effectiveness | effectiveness in `[0, 1]`; `cr` in `[0, 1]`; `NoValue` at or above `1 / (1 + Cr)` | 4.930e-1 | 3.829e-1 |
| `phase_change_ntu` | the NTU at `Cr = 0` from the effectiveness | effectiveness in `[0, 1]`; `NoValue` at or above 1 | 0.000e0 | 1.620e-1 |
| `log_mean_temperature_difference` | the log mean temperature difference of two end differences | `dt_a`, `dt_b` finite and > 0 | 9.891e-1 | 8.588e-1 |
| `counterflow_lmtd` | the log mean temperature difference of a counterflow exchanger from its end temperatures | temperatures finite; `NoValue` when an end difference is not > 0 | 2.029e-1 | 9.455e-3 |
| `parallel_flow_lmtd` | the log mean temperature difference of a parallel-flow exchanger from its end temperatures | temperatures finite; `NoValue` when an end difference is not > 0 | 5.365e-2 | 2.307e-2 |
| `effectiveness` | the effectiveness of any arrangement | `ntu` and `cr` as the arrangement function; `shell_passes` >= 1 for shell-and-tube | 6.077e0 | 3.294e0 |
| `rate` | the duty and the outlet temperatures from the inlet temperatures, the capacity rates and `UA` | `t_hot_in` finite; `t_cold_in` <= `t_hot_in`; `c_hot`, `c_cold` > 0; `ua` >= 0 | 1.120e1 | 8.000e0 |
| `shell_tube_effectiveness` | the effectiveness of a shell-and-tube exchanger with `N` shells (1 shell pass, 2, 4, ... tube passes each) from NTU and `Cr` | `ntu` >= 0; `cr` in `[0, 1]`; `shell_passes` >= 1 | 2.235e0 | 1.813e0 |
| `shell_tube_ntu` | the NTU of that shell-and-tube exchanger from the effectiveness | effectiveness in `[0, 1]`; `cr` in `[0, 1]`; `shell_passes` >= 1; `NoValue` at or above the limit of the arrangement | 9.155e-1 | 7.658e-1 |

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
