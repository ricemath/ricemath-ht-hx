# Methods of src/correction.rs

Symbols: `P` temperature effectiveness of one stream (its temperature change over the difference of the inlets), `R` the
ratio of its capacity rate to that of the other stream (may be above 1), `F` the factor in `Q = U A F LMTD_counterflow`.

## shell_tube_correction_factor

Calculates: `F` for `N` shells with 2, 4, ... tube passes.

Equation: the 1-2 relation `F = S ln((1 - P) / (1 - P R)) / ((R - 1) ln((2 - P (R + 1 - S)) / (2 - P (R + 1 + S))))`,
`S = sqrt(R^2 + 1)`, at the `P` of one shell.

Steps in the code: `p = 0` or `r = 0` gives 1. `p >= 1` or `p r >= 1` gives `NoValue`. The `P` of one shell `p1` is `p` for `N = 1`;
else (`d = 1 - r`) `p / (N - (N - 1) p)` at `d = 0`, `h / (h + d)` with `h = exp_m1(ln_1p(p d / (1 - p)) / N)`. `s = sqrt(1 + r^2)`,
`lo = 2 - p1 (r + 1 + s)`; `lo <= 0` gives `NoValue`. Numerator and denominator use `ln_1p` forms with no 0/0 near `R = 1`:
`F = s num / den`.

Range and errors: `0 <= p <= 1`, `r >= 0`, `shell_passes >= 1`.

Derivation: `F` is defined by `Q = U A F LMTD_counterflow`, so at the same `P` and `R`, `F = NTU_counterflow(P, R) / NTU_arrangement(P, R)`.
Counterflow: `P = (1 - exp(-(1 - R) NTU)) / (1 - R exp(-(1 - R) NTU))` gives `NTU_c = ln((1 - P) / (1 - P R)) / (R - 1)`.
One shell: put `w = exp(-S NTU)`, `S = sqrt(1 + R^2)`, in `P = 2 / (1 + R + S (1 + w) / (1 - w))`. Then
`S (1 + w) / (1 - w) = 2 / P - 1 - R`, so `S (1 + w) = (2 / P - 1 - R)(1 - w)` and `w = (2 - P (1 + R + S)) / (2 - P (1 + R - S))`.
So `NTU = ln((2 - P (R + 1 - S)) / (2 - P (R + 1 + S))) / S`, and
`F = S ln((1 - P) / (1 - P R)) / ((R - 1) ln((2 - P (R + 1 - S)) / (2 - P (R + 1 + S))))`. This is the code form with `num = ln((1 - P) / (1 - P R)) / (R - 1)`
(written with `ln_1p`) and `den = ln_1p(2 P S / lo)`, `lo = 2 - P (R + 1 + S)`, because `(2 - P (R + 1 - S)) / lo = 1 + 2 P S / lo`.
For `N` shells in counterflow series the counterflow NTU adds over the shells (`rho^N`, see series_counterflow_effectiveness), as does the
shell NTU, so `F` of `N` shells at `P` equals `F` of one shell at its `p1`; the code uses `p1`. At `R = 1` the limit of `num` is `P / (1 - P)`.

## shell_tube_max_p

Calculates: the largest `P` that has a value of `F` (the limit at an infinite NTU).

Steps in the code: `r = 0` gives 1. `s = sqrt(1 + r^2)`, `p1 = 2 / (1 + r + s)`. `N = 1` returns `p1`. Else `w = p1 / (1 - p1)`;
at `d = 0`, `(N w) / (N w + 1)`; else `g = exp_m1(N ln_1p(w d))` and `1 / (1 + d / g)`.

Range and errors: `r >= 0`, `shell_passes >= 1`.

Derivation: for one shell, `P = 2 / (1 + R + S (1 + w) / (1 - w))`, `w = exp(-S NTU)`, grows as `w` falls, that is as NTU grows, and
at `NTU -> infinity`, `w = 0` and `P = 2 / (1 + R + S)`, `S = sqrt(1 + R^2)`. For `N` shells in counterflow series, apply the `N`-shell equation of
shell_tube_effectiveness with this `p1` as `e`: `rho = (1 - p1 R) / (1 - p1) = 1 + w d`, `w = p1 / (1 - p1)`, `d = 1 - R`, and
`P_max = (rho^N - 1) / (rho^N - R)`; at `d = 0`, `P_max = N w / (N w + 1)`. At `R = 0`, `P_max = 1`.

## correction_factor

Calculates: `F` for any arrangement.

Equation: `F = NTU_counterflow(v, cr) / NTU_arrangement(v, cr)` with `v`, `cr` set from `P`, `R` as in crossflow_both_mixed_correction_factor.

Steps in the code: check `p` and `r`. `ShellTube` calls `shell_tube_correction_factor`; `CrossflowBothMixed` is an error
(`InvalidInput`, name `arrangement`); `Counterflow` gives 1; `p = 0` gives 1. Else `v >= 1` gives `NoValue`; the NTU of the arrangement
comes from the inverse function of that arrangement and the result is `ntu_c / ntu_a`.

Range and errors: `0 <= p <= 1`, `r >= 0`.

Derivation: `Q = U A F LMTD_counterflow` and `Q = Cmin eps (Th_in - Tc_in)`, `U A = Cmin NTU` give, for the same `P` and `R`,
`F = NTU_counterflow / NTU_arrangement`. The code calls the inverse NTU function of the arrangement and the counterflow inverse, and
divides. `p = 0` gives 1 (no duty, the limit of the ratio); `Counterflow` gives 1 by definition; `ShellTube` uses the closed form of
shell_tube_correction_factor; `CrossflowBothMixed` is `InvalidInput` here (it has its own function).
