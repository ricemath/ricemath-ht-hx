# Methods of src/flow.rs

Symbols: `NTU = UA / Cmin` (no unit), `Cr = Cmin / Cmax` (no unit, in [0, 1]), `eps` effectiveness (no unit),
`s = 1 + Cr`, `d = 1 - Cr`. Inputs outside the domain give `Error::InvalidInput` (name `ntu` or `cr`); a
non-finite result gives `Error::NoValue`. The three effectiveness functions share one derivation, given
once under counterflow_effectiveness.

## counterflow_effectiveness

Calculates: the effectiveness of two streams in opposite directions.

Equation: `eps = (1 - exp(-NTU d)) / (1 - Cr exp(-NTU d))`; at `Cr = 1`, `eps = NTU / (1 + NTU)`.

Steps in the code: check `ntu` (finite, at least 0), then `cr` (finite, in [0, 1]). Let `e = exp_m1(-(NTU d))`.
The result is `-e / (d - Cr e)`. At `Cr = 1` the code returns `NTU / (1 + NTU)`. The `exp_m1` form keeps
the digits at a small NTU and at `Cr` near 1; the denominator is a sum of two values that are not negative.

Range and errors: `ntu >= 0`, `0 <= cr <= 1`; `Cr = 1` and `ntu = 0` are valid.

Derivation: start from (1) the energy balance of each stream over a length element, `dq = U' dx (Th - Tc)`,
with `Ch dTh = -dq` for the hot stream and `Cc dTc = -dq` for the cold stream when `x` runs along the hot
stream (the cold stream flows against `x`, so its temperature falls as `x` grows), and (2) constant `U`,
`Ch`, `Cc`. For `D = Th - Tc`, `dD/dx = -U' (1/Ch - 1/Cc) D`, so over the whole area `D_L = D_0 exp(-UA (1/Ch - 1/Cc))`.
Let the hot stream be the `Cmin` stream (the other case is the same with the names swapped), so
`UA (1/Ch - 1/Cc) = NTU (1 - Cr)`. Write `E = exp(-NTU d)` and `dT = Thi - Tci`. At the hot inlet
`D_0 = Thi - Tco = dT (1 - eps Cr)`, since `Tco - Tci = eps Cr dT` by the energy balance; at the hot outlet
`D_L = Tho - Tci = dT (1 - eps)`. Then `1 - eps = E (1 - eps Cr)`, so `eps = (1 - E) / (1 - Cr E)`.
For `Cr = 1`, `D` is constant, `eps Cmin dT = UA (1 - eps) dT`, so `eps = NTU / (1 + NTU)`.
The `exp_m1` form is the same value written to avoid cancellation.

## parallel_flow_effectiveness

Calculates: the effectiveness of two streams in the same direction.

Equation: `eps = (1 - exp(-NTU s)) / s`.

Steps in the code: check inputs as above; `eps = -exp_m1(-(NTU s)) / s` with `s = 1 + Cr`.

Range and errors: `ntu >= 0`, `0 <= cr <= 1`.

Derivation: with the same balances and both streams flowing along `x`, `dD/dx = -U' (1/Ch + 1/Cc) D`, so
`D_L = D_0 exp(-NTU s)`. Here `D_0 = dT` and `D_L = Tho - Tco = dT (1 - eps - eps Cr) = dT (1 - eps s)`.
Hence `1 - eps s = exp(-NTU s)` and `eps = (1 - exp(-NTU s)) / s`.

## phase_change_effectiveness

Calculates: the effectiveness when one stream changes phase (`Cr = 0`).

Equation: `eps = 1 - exp(-NTU)`.

Steps in the code: check `ntu`; the result is `-exp_m1(-NTU)`.

Range and errors: `ntu >= 0`; errors as above.

Derivation: put `Cr = 0` in the counterflow (or the parallel-flow) result: `d = s = 1`, so `eps = 1 - exp(-NTU)`.
The stream that changes phase has a constant temperature (`C` is infinite), so the other stream obeys
`C dT = U' (Tsat - T) dx`, which integrates to the same value.

## counterflow_temperatures_at

Calculates: the hot and cold stream temperatures at the fraction `z` of the area from the hot inlet.

Equation: with `a = UA (1/Ch - 1/Cc)` and `phi(x) = (1 - exp(-x)) / x` (`phi(0) = 1`):
for `a >= 0`, `q = (Thi - Tco) UA z phi(a z)`, `Th = Thi - q / Ch`, `Tc = Tco - q / Cc`;
for `a < 0`, `w = 1 - z`, `q = (Tho - Tci) UA w phi(-a w)`, `Th = Tho + q / Ch`, `Tc = Tci + q / Cc`.

Steps in the code: call `rate` for the counterflow end temperatures (its checks apply), check `z` is finite
and in [0, 1] (`InvalidInput` name `z`), choose the branch by the sign of `a`, evaluate `phi` (for `s = 0`
it is 1, else `-exp_m1(-s) / s`), and pass each result through `value`.

Range and errors: as `rate`, plus `0 <= z <= 1`.

Source: the profile follows from the same balances as counterflow_effectiveness; the full derivation is not
yet written here, so the function stays in the gap list.

## parallel_flow_temperatures_at

Calculates: the hot and cold stream temperatures at the fraction `z` of the area from the inlets.

Equation: `b = UA (1/Ch + 1/Cc)`, `q = (Thi - Tci) UA z phi(b z)`, `Th = Thi - q / Ch`, `Tc = Tci + q / Cc`.

Steps in the code: call `rate` (parallel flow) for its checks, check `z` in [0, 1], then the formula above
through `value`.

Range and errors: as `rate`, plus `0 <= z <= 1`.

Source: the full derivation is not yet written here, so the function stays in the gap list.
