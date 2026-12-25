# Methods of src/shell_f_h.rs

Convention: the shell fluid is side 1. `ntu1 = UA / Cs`, `r = Cs / Ct`, `P = (Ts_in - Ts_out) / (Ts_in - Tt_in)`. The helpers
`counter_p` and `counter_ntu_p` are the counterflow `P` and its inverse with `n = ntu1` and `r' = r`.

## shell_f_p

Calculates: `P` of the TEMA F shell (two shell passes, a longitudinal baffle, two tube passes).

Equation: `P = (1 - E) / (1 - r E)`, `E = exp(-ntu1 (1 - r))`.

Steps in the code: check `ntu1` and `r`; return `counter_p(ntu1, r)` through `value`. With `ng = ntu1 g(ntu1 |1 - r|)`, where `g` is the helper of the module, `counter_p` is `ng / (1 + r ng)` for `r <= 1` and `ng / (1 + ng)` for `r > 1`; both are the closed form above written to avoid cancellation.

Range and errors: `ntu1`, `r` finite, at least 0 (see `check_ntu1_r`).

Derivation: a segment with shell flow `c_s` and tube flow `c_t` obeys `c_t dTt/dx = U' (Ts - Tt)` and `c_s dTs/dx = -+ U' (Ts - Tt)`
(counterflow: the shell fluid flows against `x`). With `n = UA_seg / c_s` and `r' = c_s / c_t`, the difference `D = Ts - Tt` obeys
`dD/dx = -U' (1/c_s - 1/c_t) D` and the counterflow derivation of flow.md gives `P = (1 - E) / (1 - r' E)`, `E = exp(-n (1 - r'))`.
In the ideal F shell (no heat through the baffle, no leak past it) the shell fluid passes half A, turns, and passes half B; the tube
fluid meets half B first and half A second. Each pass is in counterflow with its half, and the joined balances are those of one counterflow
exchanger of area `UA`: the shell stream after half A and the tube stream after half B have the temperatures of the middle of a single
counterflow exchanger. So `P_F(ntu1, r) = P_counterflow(ntu1, r)`.

## shell_f_ntu1

Calculates: `ntu1` for a given `P`.

Equation: `ntu1 = ln((1 - r P) / (1 - P)) / (1 - r)`; `P / (1 - P)` at `r = 1`.

Steps in the code: check `p` and `r`; return `counter_ntu_p(p, r)`: at `r = 1`, `p / (1 - p)`; else `z = d p / (1 - r p)`, `d = 1 - r`, and `-ln_1p(-z) / d`.

Range and errors: `p >= 0`, `r >= 0`; `p = 0` gives 0; `p >= 1` or `r p >= 1` gives `NoValue`.

Derivation: solve `P = (1 - E) / (1 - r E)` of shell_f_p for `E`: `E = (1 - P) / (1 - r P)`, then take the logarithm.

## shell_f_correction_factor

Calculates: the LMTD correction factor `F` of the F shell.

Equation: `F = 1`.

Steps in the code: check `p`, `r`; call `counter_ntu_p(p, r)` for its errors (a `P` with no `ntu1` is an error); return 1.

Range and errors: as shell_f_ntu1.

Derivation: the F shell has the `P`-`NTU` relation of counterflow (shell_f_p), so the same `P` and `R` need the same NTU as counterflow,
and `F = NTU_counterflow / NTU = 1` (correction.md, correction_factor).
