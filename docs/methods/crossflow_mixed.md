# Methods of src/crossflow_mixed.rs

Symbols: `ntu`, `cr` as in flow.md; `v` the effectiveness. Inputs: `ntu` or `effectiveness`, then `cr`. Each result goes
through `value`.

## crossflow_cmax_mixed_effectiveness

Calculates: crossflow with the `Cmax` fluid mixed and the `Cmin` fluid unmixed.

Equation: `eps = (1 - exp(-Cr (1 - exp(-NTU)))) / Cr`; `1 - exp(-NTU)` at `Cr = 0`.

Steps in the code: `a = -exp_m1(-ntu)`; `cr = 0` gives `a`; else `-exp_m1(-(cr a)) / cr`.

Range and errors: `ntu >= 0`, `0 <= cr <= 1`.

Source: A Heat Transfer Textbook (Lienhard IV and Lienhard V, version 6.00, 2024), Table 3.1, p. 125 (PDF page 139); the planner read that place on 2026-12-26. The code agrees with the printed form (`Cmax` mixed, `Cmin` unmixed).

## crossflow_cmin_mixed_effectiveness

Calculates: crossflow with the `Cmin` fluid mixed and the `Cmax` fluid unmixed.

Equation: `eps = 1 - exp(-(1 - exp(-Cr NTU)) / Cr)`.

Steps in the code: `cr = 0` gives `-exp_m1(-ntu)`; else `b = -exp_m1(-(cr ntu))` and `-exp_m1(-(b / cr))`.

Range and errors: as above.

Source: A Heat Transfer Textbook (Lienhard IV and Lienhard V, version 6.00, 2024), Table 3.1, p. 125 (PDF page 139); the planner read that place on 2026-12-26. The code agrees with the printed form (`Cmin` mixed, `Cmax` unmixed).

## crossflow_both_mixed_effectiveness

Calculates: crossflow with both fluids mixed.

Equation: `eps = 1 / (1 / (1 - exp(-NTU)) + Cr / (1 - exp(-Cr NTU)) - 1 / NTU)`.

Steps in the code: `ntu = 0` gives 0. `y = Cr NTU`; `c = 1 / ntu` if `y = 0`, else `Cr / (-exp_m1(-y))`.
`h = 1 / (1 - exp(-t)) - 1 / t` is a Bernoulli series for `t < 1/8` (terms 1/12, 1/720, 1/30240, 1/1209600, 1/47900160),
else `1 / (-exp_m1(-t)) - 1 / t`. `eps = 1 / (h + c)`.

Range and errors: as above. The function is not monotonic in NTU.

Derivation: both streams are mixed across their flow, so the hot temperature `Th(x)` depends only on its path `x` and the cold
temperature `Tc(y)` only on `y`, both in 0..1. Let `m_c` be the mean of `Tc` over `y` and `m_h` the mean of `Th` over `x`. Hot stream:
`Ch dTh/dx = -UA (Th - m_c)`, so `Th - m_c` falls by the factor `exp(-n_h)`, `n_h = UA / Ch`; the mean of this exponential approach gives
`Th_in - Th_out = (1 - exp(-n_h)) (Th_in - m_c)`. Cold stream, in the same way with `n_c = UA / Cc`:
`Tc_out - Tc_in = (1 - exp(-n_c)) (m_h - Tc_in)`. The duty is `Q = Ch (Th_in - Th_out) = Cc (Tc_out - Tc_in) = UA (m_h - m_c)`.
Write `Th_in - m_c = Q / (Ch (1 - exp(-n_h)))` and `m_h - Tc_in = Q / (Cc (1 - exp(-n_c)))`; then
`Th_in - Tc_in = (Th_in - m_c) + (m_c - m_h) + (m_h - Tc_in) = Q (1 / (Ch (1 - exp(-n_h))) + 1 / (Cc (1 - exp(-n_c))) - 1 / UA)`.
With `eps = Q / (Cmin (Th_in - Tc_in))`, `NTU = UA / Cmin`, `Cr = Cmin / Cmax` and `Cmin` = the smaller capacity this gives
`1 / eps = 1 / (1 - exp(-NTU)) + Cr / (1 - exp(-Cr NTU)) - 1 / NTU`, which is the form the code sums (`h + c`).

## crossflow_cmax_mixed_ntu

Calculates: NTU from the effectiveness for the `Cmax`-mixed case.

Equation: `NTU = -ln(1 + ln(1 - Cr v) / Cr)`; `-ln(1 - v)` at `Cr = 0`.

Steps in the code: `v = 0` gives 0. `a = v` if `cr = 0`, else `-ln_1p(-(cr v)) / cr`; `a >= 1` gives `NoValue`; `NTU = -ln_1p(-a)`.

Range and errors: `0 <= v`, and `a < 1`.

Source: A Heat Transfer Textbook (Lienhard IV and Lienhard V, version 6.00, 2024), Table 3.1, p. 125 (PDF page 139); the planner read that place on 2026-12-26. The printed relation `eps = (1 - exp(-Cr (1 - exp(-NTU)))) / Cr` gives
`Cr eps = 1 - exp(-Cr a)` with `a = 1 - exp(-NTU)`, so `a = -ln(1 - Cr eps) / Cr` and `NTU = -ln(1 - a) = -ln(1 + ln(1 - Cr eps) / Cr)`;
`a >= 1` has no NTU.

## crossflow_cmin_mixed_ntu

Calculates: NTU from the effectiveness for the `Cmin`-mixed case.

Equation: `NTU = -ln(1 + Cr ln(1 - v)) / Cr`.

Steps in the code: `v = 0` gives 0, `v = 1` gives `NoValue`; `cr = 0` gives `-ln_1p(-v)`; `b = -(cr ln_1p(-v))`;
`b >= 1` gives `NoValue`; `NTU = -ln_1p(-b) / cr`.

Range and errors: as above.

Source: A Heat Transfer Textbook (Lienhard IV and Lienhard V, version 6.00, 2024), Table 3.1, p. 125 (PDF page 139); the planner read that place on 2026-12-26. The printed relation `eps = 1 - exp(-(1 - exp(-Cr NTU)) / Cr)` gives
`ln(1 - eps) = -(1 - exp(-Cr NTU)) / Cr`, so `exp(-Cr NTU) = 1 + Cr ln(1 - eps)` and `NTU = -ln(1 + Cr ln(1 - eps)) / Cr`;
a non-positive argument of the log has no NTU.

## crossflow_both_mixed_peak

Calculates: the maximum of the both-mixed effectiveness, as `[ntu, effectiveness]`.

Equation: `[NTU*, eps(NTU*, Cr)]` where `NTU*` maximizes the both-mixed effectiveness over NTU.

Steps in the code: a numerical search for the maximum of the both-mixed effectiveness; see `src/crossflow_mixed.rs`.

Range and errors: `0 < cr <= 1`; an invalid `cr` gives `InvalidInput`, `cr = 0` gives `NoValue`.

Derivation: the effectiveness `eps(NTU)` of crossflow_both_mixed_effectiveness is zero at `NTU = 0`, rises, and then falls
slowly, because `1 / eps = g(NTU)` with `g(NTU) = 1 / (1 - exp(-NTU)) + Cr / (1 - exp(-Cr NTU)) - 1 / NTU` and `g` has a minimum.
The peak is the zero of `g'(NTU)`, which is the zero of `d eps / d NTU` (`eps' = -g' / g^2`). The code finds that zero by a numerical
search; the peak value is `eps(NTU*) = 1 / g(NTU*)`.

## crossflow_both_mixed_ntu

Calculates: NTU from the effectiveness on the rising branch of the both-mixed effectiveness.

Steps in the code: inversion below `crossflow_both_mixed_peak` with the monotone solver; a `v` above the peak gives `NoValue`.

Range and errors: `0 <= v`, and `v` at most the peak value.

Derivation: `eps(NTU)` of crossflow_both_mixed_effectiveness rises up to the peak `NTU*` of crossflow_both_mixed_peak and then falls
(see there), so on `[0, NTU*]` it is strictly increasing and `eps(NTU) = v` has one root. The code solves that root with the monotone
solver below `NTU*`; a `v` above the peak value has no root and gives `NoValue`.
