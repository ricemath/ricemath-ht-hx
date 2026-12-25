# Methods of src/crossflow_mixed.rs

Symbols: `ntu`, `cr` as in flow.md; `v` the effectiveness. Inputs: `ntu` or `effectiveness`, then `cr`. Each result goes
through `value`.

## crossflow_cmax_mixed_effectiveness

Calculates: crossflow with the `Cmax` fluid mixed and the `Cmin` fluid unmixed.

Equation: `eps = (1 - exp(-Cr (1 - exp(-NTU)))) / Cr`; `1 - exp(-NTU)` at `Cr = 0`.

Steps in the code: `a = -exp_m1(-ntu)`; `cr = 0` gives `a`; else `-exp_m1(-(cr a)) / cr`.

Range and errors: `ntu >= 0`, `0 <= cr <= 1`.

Source: published relation, nobody read the source; gap.

## crossflow_cmin_mixed_effectiveness

Calculates: crossflow with the `Cmin` fluid mixed and the `Cmax` fluid unmixed.

Equation: `eps = 1 - exp(-(1 - exp(-Cr NTU)) / Cr)`.

Steps in the code: `cr = 0` gives `-exp_m1(-ntu)`; else `b = -exp_m1(-(cr ntu))` and `-exp_m1(-(b / cr))`.

Range and errors: as above.

Source: published relation, nobody read the source; gap.

## crossflow_both_mixed_effectiveness

Calculates: crossflow with both fluids mixed.

Equation: `eps = 1 / (1 / (1 - exp(-NTU)) + Cr / (1 - exp(-Cr NTU)) - 1 / NTU)`.

Steps in the code: `ntu = 0` gives 0. `y = Cr NTU`; `c = 1 / ntu` if `y = 0`, else `Cr / (-exp_m1(-y))`.
`h = 1 / (1 - exp(-t)) - 1 / t` is a Bernoulli series for `t < 1/8` (terms 1/12, 1/720, 1/30240, 1/1209600, 1/47900160),
else `1 / (-exp_m1(-t)) - 1 / t`. `eps = 1 / (h + c)`.

Range and errors: as above. The function is not monotonic in NTU.

Source: published relation, nobody read the source; gap.

## crossflow_cmax_mixed_ntu

Calculates: NTU from the effectiveness for the `Cmax`-mixed case.

Equation: `NTU = -ln(1 + ln(1 - Cr v) / Cr)`; `-ln(1 - v)` at `Cr = 0`.

Steps in the code: `v = 0` gives 0. `a = v` if `cr = 0`, else `-ln_1p(-(cr v)) / cr`; `a >= 1` gives `NoValue`; `NTU = -ln_1p(-a)`.

Range and errors: `0 <= v`, and `a < 1`.

Source: closed-form inverse of a published relation; gap.

## crossflow_cmin_mixed_ntu

Calculates: NTU from the effectiveness for the `Cmin`-mixed case.

Equation: `NTU = -ln(1 + Cr ln(1 - v)) / Cr`.

Steps in the code: `v = 0` gives 0, `v = 1` gives `NoValue`; `cr = 0` gives `-ln_1p(-v)`; `b = -(cr ln_1p(-v))`;
`b >= 1` gives `NoValue`; `NTU = -ln_1p(-b) / cr`.

Range and errors: as above.

Source: closed-form inverse of a published relation; gap.

## crossflow_both_mixed_peak

Calculates: the maximum of the both-mixed effectiveness, as `[ntu, effectiveness]`.

Equation: `[NTU*, eps(NTU*, Cr)]` where `NTU*` maximizes the both-mixed effectiveness over NTU.

Steps in the code: a numerical search for the maximum of the both-mixed effectiveness; see `src/crossflow_mixed.rs`.

Range and errors: `0 < cr <= 1`; an invalid `cr` gives `InvalidInput`, `cr = 0` gives `NoValue`.

Source: no source was read; gap.

## crossflow_both_mixed_ntu

Calculates: NTU from the effectiveness on the rising branch of the both-mixed effectiveness.

Steps in the code: inversion below `crossflow_both_mixed_peak` with the monotone solver; a `v` above the peak gives `NoValue`.

Range and errors: `0 <= v`, and `v` at most the peak value.

Source: no source was read; gap.
