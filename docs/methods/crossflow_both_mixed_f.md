# Methods of src/crossflow_both_mixed_f.rs

## crossflow_both_mixed_correction_factor

Calculates: the LMTD correction factor `F` of crossflow with both fluids mixed.

Equation: `F = NTU_counterflow(v, cr) / NTU_both_mixed(v, cr)` with `v = P`, `cr = R` for `R <= 1`, and `v = P R`, `cr = 1 / R` above.

Steps in the code: check `p` in [0, 1] and `r >= 0`. `p = 0` gives 1. Set `v`, `cr` as above; `v >= 1` gives `NoValue`.
`F = counterflow_ntu(v, cr) / crossflow_both_mixed_ntu(v, cr)`.

Range and errors: `v` must be at most the peak of the both-mixed effectiveness, else `NoValue`.

Derivation: `Q = U A F LMTD_counterflow` defines `F`. For the same `P`, `R` and the same duty, `U A = Cmin NTU`, so
`F = NTU_counterflow(v, cr) / NTU_both_mixed(v, cr)` at equal `v` and `cr`, the NTU of the counterflow exchanger that gives the same `eps` over the NTU of the arrangement.
For `R <= 1` the stream of `P` has the smaller capacity, so `v = P`, `cr = R`. For `R > 1` the other stream has the smaller capacity:
`v = P R` (`eps = Q / (Cmin dT) = P R`), `cr = 1 / R`, and `NTU` is measured on that `Cmin`, the same for both NTU in the ratio. `v` at or
above 1 has no counterflow NTU (`NoValue`); a `v` above the peak of the both-mixed effectiveness has no NTU of the arrangement.
