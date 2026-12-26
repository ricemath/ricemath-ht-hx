# Methods of src/shell_tube.rs

Symbols: `N` shells in counterflow series (`shell_passes`), `s = sqrt(1 + Cr^2)`, `d = 1 - Cr`, `e1` the
effectiveness of one shell. Checks in the order of the arguments, then `shell_passes` (at least 1).

## shell_tube_effectiveness

Calculates: the effectiveness of `N` shells, each with 1 shell pass and 2, 4, ... tube passes.

Equation: one shell `e1 = 2 / (1 + Cr + s coth(n1 s / 2))`, `n1 = NTU / N`; N shells
`eps = (rho^N - 1) / (rho^N - Cr)`, `rho = (1 - e1 Cr) / (1 - e1)`.

Steps in the code: `ntu = 0` gives 0; `cr = 0` gives `-exp_m1(-ntu)`. `e = exp_m1(-(n1 s))`,
`e1 = (-2 e) / (s (2 + e) - (1 + Cr) e)`. `N = 1` returns `e1`. Else `w = e1 / (1 - e1)`; at `d = 0` the result is
`(N w) / (N w + 1)`; else `g = exp_m1(N ln_1p(w d))` and the result is `1 / (1 + d / g)`.

Range and errors: `ntu >= 0`, `0 <= cr <= 1`, `shell_passes >= 1`.

Source: A Heat Transfer Textbook (Lienhard IV and Lienhard V, version 6.00, 2024), Table 3.1, p. 125 (PDF page 139); the planner read that place on 2026-12-26. The code agrees with both printed relations: one shell with two tube passes,
`eps = 2 / (1 + R + S coth(G / 2))`, `S = sqrt(1 + R^2)`, `G = NTU S` (with the NTU of one shell, `NTU / N`), and `N` shells,
`eps = (rho^N - 1) / (rho^N - R)`, `rho = (1 - e R) / (1 - e)`. The code form `e1 = -2 w1 / (S (2 + w1) - (1 + R) w1)`, `w1 = exp(-G) - 1`, equals
the printed one: with `w = exp(-G)`, `coth(G / 2) = (1 + w) / (1 - w)`, so `2 / (1 + R + S (1 + w) / (1 - w)) = 2 (1 - w) / ((1 + R)(1 - w) + S (1 + w))`, and `1 - w = -w1`, `1 + w = 2 + w1`.

## shell_tube_ntu

Calculates: the NTU for an effectiveness, by closed-form inversion.

Steps in the code: `v = 0` gives 0, `v = 1` gives `NoValue`, `cr = 0` gives `-ln_1p(-v)`. The shell effectiveness
`e1` is found from `v` (`N = 1`: `v`; `d = 0`: `v / (N - (N - 1) v)`; else `h = exp_m1(ln_1p(v d / (1 - v)) / N)`,
`e1 = h / (h + d)`). Then `q = (2 / e1 - (1 + Cr)) / s`; `q <= 1` gives `NoValue`; `NTU = N ln_1p(2 / (q - 1)) / s`.

Range and errors: `0 <= v < 1`, and `v` below the largest value of the arrangement.

Source: A Heat Transfer Textbook (Lienhard IV and Lienhard V, version 6.00, 2024), Table 3.1, p. 125 (PDF page 139); the planner read that place on 2026-12-26. The code inverts the printed relations: from the `N`-shell equation, `rho^N = 1 + v d / (1 - v)`
(`d = 1 - R`), so `e1 = (rho - 1) / (rho - R)`; then the one-shell equation gives `coth(G / 2) = (2 / e1 - 1 - R) / S`, and
`coth(G / 2) = (1 + w) / (1 - w) = q` gives `w = (q - 1) / (q + 1)`, `G = -ln w = ln((q + 1) / (q - 1)) = ln_1p(2 / (q - 1))`. The total
`NTU` is `N G / S`. `q <= 1` has no value.

## series_counterflow_effectiveness

Calculates: the effectiveness of `units` equal counterflow units in series, from the effectiveness of one unit.

Equation: `eps = (rho^N - 1) / (rho^N - Cr)`, `rho = (1 - e_u Cr) / (1 - e_u)`; at `Cr = 1`, `eps = N e_u / (1 + (N - 1) e_u)`.

Steps in the code: check (`unit_effectiveness` in [0, 1], `cr` in [0, 1], `units >= 1`). For `units = 1`, or `e_u` 0 or 1,
return `e_u`. `w = e_u / (1 - e_u)`, `d = 1 - Cr`; at `d = 0` return `(N w) / (N w + 1)`; else
`g = exp_m1(N ln_1p(w d))` and `1 / (1 + d / g)`.

Range and errors: as the checks above; `InvalidInput` names `unit_effectiveness`, `cr` or `units`.

Derivation: for one counterflow unit `D_out / D_in = (1 - e_u) / (1 - Cr e_u) = 1 / rho` (flow.md, counterflow_effectiveness).
Units in series pass the same two streams, so `D` multiplies: `E = rho^-N`. For the whole group the same relation as for one
exchanger holds, `eps = (1 - E) / (1 - Cr E)`, which is `(rho^N - 1) / (rho^N - Cr)`. With `rho = 1 + w d`, `w = e_u / (1 - e_u)`,
`rho^N - 1 = g` and `eps = g / (g + d) = 1 / (1 + d / g)`. As `d -> 0`, `g ~ N w d`, so `eps -> N w / (N w + 1)`,
which is `N e_u / (1 + (N - 1) e_u)`.

## series_counterflow_unit_effectiveness

Calculates: the effectiveness of one unit that gives a target effectiveness for `units` equal counterflow units.

Steps in the code: same checks, with `effectiveness` as the name. `units = 1` or `v` 0 or 1 return `v`. At `d = 0`:
`v / (N - (N - 1) v)`. Else `h = exp_m1(ln_1p(v d / (1 - v)) / N)` and `h / (h + d)`.

Range and errors: as above.

Derivation: solve `v = (rho^N - 1) / (rho^N - Cr)` (series_counterflow_effectiveness) for `rho`: `rho^N = 1 + v d / (1 - v)`,
so `rho = exp(ln_1p(v d / (1 - v)) / N)`, `h = rho - 1`, and `e_u = (rho - 1) / (rho - Cr) = h / (h + d)`. At `d = 0`
solve `v = N e_u / (1 + (N - 1) e_u)` for `e_u`.

## series_parallel_effectiveness

Calculates: the effectiveness of `units` equal parallel-flow units in series.

Equation: `eps = (1 - (1 - e_u s)^N) / s`, `s = 1 + Cr`.

Steps in the code: check; `e_u >= 1 / s` gives `NoValue`; `units = 1` or `e_u = 0` return `e_u`; else
`-exp_m1(N ln_1p(-e_u s)) / s`.

Range and errors: `e_u < 1 / (1 + Cr)`; checks as above.

Derivation: one parallel-flow unit has `D_out / D_in = 1 - e_u s` (flow.md, parallel_flow_effectiveness). `D` multiplies over
`N` units, so `1 - eps s = (1 - e_u s)^N`; solve for `eps`.

## series_parallel_unit_effectiveness

Calculates: the unit effectiveness that gives a target effectiveness for `units` parallel-flow units.

Equation: `e_u = (1 - (1 - v s)^(1/N)) / s`.

Steps in the code: check; `v >= 1 / s` gives `NoValue`; `units = 1` or `v = 0` return `v`; else
`-exp_m1(ln_1p(-v s) / N) / s`.

Range and errors: `v < 1 / (1 + Cr)`.

Derivation: take the `N`-th root of `1 - v s = (1 - e_u s)^N` (series_parallel_effectiveness).
