# Methods of src/flow_inverse.rs

Symbols as in flow.md. `e` is the effectiveness. Checks: `effectiveness` (finite, in [0, 1]), then `cr`
(finite, in [0, 1]). `e = 0` gives 0. An `e` at or above the largest value of the arrangement gives
`Error::NoValue`; each result goes through `value`.

## counterflow_ntu

Calculates: the NTU of a counterflow exchanger for a given effectiveness.

Equation: `NTU = ln((1 - e Cr) / (1 - e)) / (1 - Cr)`; `NTU = e / (1 - e)` at `Cr = 1`.

Steps in the code: `e = 1` gives `NoValue`. `w = e / (1 - e)`, `d = 1 - Cr`. If `d = 0`, `NTU = w`; else
`NTU = ln_1p(w d) / d`. This is the textbook form with `(1 - e Cr)/(1 - e) - 1 = w d`, which has no 0/0 near `Cr = 1`.

Range and errors: `0 <= e < 1`.

Derivation: from `1 - e = E (1 - Cr e)` with `E = exp(-NTU d)` (derivation in flow.md, counterflow_effectiveness),
`NTU d = ln((1 - Cr e) / (1 - e))`. For `Cr = 1`, `e = NTU / (1 + NTU)` gives `NTU = e / (1 - e)`.

## parallel_flow_ntu

Calculates: the NTU of a parallel-flow exchanger for a given effectiveness.

Equation: `NTU = -ln(1 - e s) / s`, `s = 1 + Cr`.

Steps in the code: `u = e s`; `u >= 1` gives `NoValue`; `NTU = -ln_1p(-u) / s`.

Range and errors: `0 <= e < 1 / (1 + Cr)`.

Derivation: from `1 - e s = exp(-NTU s)` (flow.md, parallel_flow_effectiveness), take the logarithm.

## phase_change_ntu

Calculates: the NTU when one stream changes phase.

Equation: `NTU = -ln(1 - e)`.

Steps in the code: check `effectiveness`; `e = 0` gives 0, `e = 1` gives `NoValue`, else `-ln_1p(-e)`.

Range and errors: `0 <= e < 1`.

Derivation: invert `e = 1 - exp(-NTU)` (flow.md, phase_change_effectiveness).
