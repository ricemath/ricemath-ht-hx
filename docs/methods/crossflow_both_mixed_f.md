# Methods of src/crossflow_both_mixed_f.rs

## crossflow_both_mixed_correction_factor

Calculates: the LMTD correction factor `F` of crossflow with both fluids mixed.

Equation: `F = NTU_counterflow(v, cr) / NTU_both_mixed(v, cr)` with `v = P`, `cr = R` for `R <= 1`, and `v = P R`, `cr = 1 / R` above.

Steps in the code: check `p` in [0, 1] and `r >= 0`. `p = 0` gives 1. Set `v`, `cr` as above; `v >= 1` gives `NoValue`.
`F = counterflow_ntu(v, cr) / crossflow_both_mixed_ntu(v, cr)`.

Range and errors: `v` must be at most the peak of the both-mixed effectiveness, else `NoValue`.

Source: the ratio follows from the definition of `F` (see correction.md, correction_factor), but it needs the published
both-mixed effectiveness, which nobody read; gap.
