# Methods of src/shell_j_x.rs

Convention as in shell_f_h.md: shell fluid is side 1, `ntu1 = UA / Cs`, `r = Cs / Ct`, `P = (Ts_in - Ts_out) / (Ts_in - Tt_in)`.
`counter_p` and `parallel_p` are the segment relations; `counter_ntu_p` is the counterflow inverse. A `P` of 0 gives `ntu1 = 0`;
a `P` above the largest value gives `NoValue`.

## shell_j_p

Calculates: `P` of the TEMA J shell (divided flow, one tube pass).

Equation: `P = (Pc + Pp (1 - (r/2) Pc)) / 2`, `Pc = P_counter(ntu1, r/2)`, `Pp = P_parallel(ntu1, r/2)`.

Steps in the code: check `ntu1`, `r` (finite, at least 0); `rh = r / 2`; `pc = counter_p(ntu1, rh)`, `pp = parallel_p(ntu1, rh)`;
return `(pc + pp (1 - rh pc)) / 2` through `value`.

Range and errors: `ntu1 >= 0`, `r >= 0`. The largest `P` is `2 / (2 + r)` for `r < 2` and `1 / r` above.

Derivation: the shell fluid enters at the middle nozzle and splits into two equal streams. In one half it flows against the tube fluid
(counterflow) and in the other half with it (parallel flow); the outlet temperature is the mean of the two. Each half has area `UA / 2`
and shell flow `Cs / 2`, so `n = ntu1` and `r' = r / 2`. With shell inlet 1 and tube inlet 0, the counterflow half gives
`Pc = P_counter(ntu1, r/2)` (flow.md, counterflow_effectiveness, relation shown in shell_f_h.md) and the tube fluid leaves it at
`(r/2) Pc`. The parallel-flow half then sees the tube inlet `(r/2) Pc`, so its shell-side change is `Pp (1 - (r/2) Pc)`, with
`Pp = (1 - exp(-n (1 + r'))) / (1 + r')`. The mean of the two shell streams gives the formula.

## shell_j_ntu1

Calculates: `ntu1` of the J shell for a given `P`.

Steps in the code: `p = 0` gives 0; `p >= j_pmax(r)` gives `NoValue`; else the monotone solver finds the root of `shell_j_p(x, r) = p`
(start 1, growing upward).

Range and errors: as above.

Source: a numerical inversion of shell_j_p; no source was read for the solver; gap.

## shell_j_correction_factor

Calculates: the LMTD correction factor `F` of the J shell.

Equation: `F = counter_ntu_p(P, R) / ntu1(P, R)`.

Steps in the code: check `p`, `r`; `p = 0` gives 1; else `counter_ntu_p(p, r) / j_ntu1(p, r)` through `value`.

Range and errors: as shell_j_ntu1.

Source: it needs shell_j_ntu1, which is a gap; so the function stays in the gap list.

## shell_x_p

Calculates: `P` of the TEMA X shell (pure crossflow, both fluids unmixed).

Equation: `P = eps(ntu1, r)` for `r <= 1`; `P = eps(ntu1 r, 1 / r) / r` for `r > 1`, with `eps` the unmixed crossflow effectiveness.

Steps in the code: check `ntu1`, `r`; `x_p` calls `crossflow_unmixed_effectiveness` as written above.

Range and errors: as crossflow_unmixed_effectiveness.

Derivation: the TEMA X shell is the unmixed crossflow exchanger of crossflow_unmixed_effectiveness. For `R <= 1` the stream of `P` has the smaller
capacity, so `P = eps(ntu1, R)`. For `R > 1` exchange the streams: `eps = P R` at `NTU' = ntu1 R` and `Cr' = 1 / R`; `Q = Cmin eps dT` gives `P = eps(ntu1 R, 1 / R) / R`.

## shell_x_ntu1

Calculates: `ntu1` of the X shell for a given `P`.

Steps in the code: `r <= 1`: `crossflow_unmixed_ntu(p, r)`; `r > 1`: `p r > 1` gives `NoValue`, else `crossflow_unmixed_ntu(p r, 1 / r) / r`.

Range and errors: as crossflow_unmixed_ntu.

Derivation: invert shell_x_p. For `R <= 1`, `ntu1 = NTU(P, R)` of crossflow_unmixed_ntu. For `R > 1`, `eps = P R` must be below 1, and
`NTU' = ntu1 R` at `Cr' = 1 / R`, so `ntu1 = crossflow_unmixed_ntu(P R, 1 / R) / R`.

## shell_x_correction_factor

Calculates: `F` of the X shell.

Equation: `F = counter_ntu_p(P, R) / ntu1(P, R)`.

Steps in the code: `p = 0` gives 1; else `counter_ntu_p(p, r) / x_ntu1(p, r)` through `value`.

Range and errors: as shell_x_ntu1.

Derivation: `F = NTU_counterflow(P, R) / ntu1(P, R)` by the definition of `F` (correction.md, correction_factor), with `ntu1` of shell_x_ntu1. At `P = 0`, `F = 1`.

## shell_j2_p

Calculates: `P` of the J shell with two tube passes.

Steps in the code: check the inputs (`ntu1` also at most 50 in the module); the coupled balances of the two shell halves and the two tube
passes are solved with a 3 by 3 matrix exponential (`expm3`, scaling and squaring, with a stiffness limit of 60).

Range and errors: see `j2_check` in `src/shell_j_x.rs`.

Source: the balances are not written out in this section; gap.

## shell_j2_ntu1

Calculates: `ntu1` of the two-pass J shell for a given `P`.

Steps in the code: `p = 0` gives 0; `p >= p_peak(r)` gives `NoValue`; else the monotone solver on `[0, x_peak]` finds the root of `shell_j2_p(x, r) = p`.

Range and errors: as above.

Source: numerical inversion; gap.

## shell_j2_correction_factor

Calculates: `F` of the two-pass J shell.

Equation: `F = counter_ntu_p(P, R) / ntu1(P, R)`.

Steps in the code: `p = 0` gives 1; else `counter_ntu_p(p, r) / j2_ntu1(p, r)` through `value`.

Range and errors: as shell_j2_ntu1.

Source: it uses a gap function; gap.
