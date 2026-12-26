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

Source: textbook 1-2 relation; nobody read the source; gap.

## shell_tube_max_p

Calculates: the largest `P` that has a value of `F` (the limit at an infinite NTU).

Steps in the code: `r = 0` gives 1. `s = sqrt(1 + r^2)`, `p1 = 2 / (1 + r + s)`. `N = 1` returns `p1`. Else `w = p1 / (1 - p1)`;
at `d = 0`, `(N w) / (N w + 1)`; else `g = exp_m1(N ln_1p(w d))` and `1 / (1 + d / g)`.

Range and errors: `r >= 0`, `shell_passes >= 1`.

Source: derivation of the limit is not written here; gap.

## correction_factor

Calculates: `F` for any arrangement.

Equation: `F = NTU_counterflow(v, cr) / NTU_arrangement(v, cr)` with `v`, `cr` set from `P`, `R` as in crossflow_both_mixed_correction_factor.

Steps in the code: check `p` and `r`. `ShellTube` calls `shell_tube_correction_factor`; `CrossflowBothMixed` is an error
(`InvalidInput`, name `arrangement`); `Counterflow` gives 1; `p = 0` gives 1. Else `v >= 1` gives `NoValue`; the NTU of the arrangement
comes from the inverse function of that arrangement and the result is `ntu_c / ntu_a`.

Range and errors: `0 <= p <= 1`, `r >= 0`.

Source: the ratio follows from `Q = U A F LMTD`, but the `ShellTube` branch uses a gap function, so this function stays in the gap list.
