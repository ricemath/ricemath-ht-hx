# Methods of src/crossflow_unmixed.rs

Symbols: `NTU = x`, `y = Cr x`, `P(n + 1, z)` the regularized lower incomplete gamma function (the probability
that a Poisson variable with mean `z` is above `n`).

## crossflow_unmixed_effectiveness

Calculates: the effectiveness of crossflow with both fluids unmixed.

Equation: `eps = (1 / y) sum over n >= 0 of P(n + 1, x) P(n + 1, y)`. Every term is positive.

Steps in the code: check `ntu` (finite, at least 0, at most 1e6) and `cr`. `ntu = 0` gives 0; `cr = 0` gives `-exp_m1(-ntu)`.
Else two windows of Poisson weights are summed around the mode of each (`x` and `y`): the weights are relative to the mode,
so nothing underflows; the sums stop when a weight is at most `f64::EPSILON^2`. The tails are summed from the top down
(`tx`, `ty`), each term is `(tx / tot_x) (ty / tot_y)`, the terms below the lowest window are 1 each, and `eps = s / y`.
Where `eps` is above one half a complement form of the same series is used. Both float types compute in `f64` and round.
The loop runs at most about `24 sqrt(NTU) + 100` times.

Range and errors: `0 <= ntu <= 1e6`, `0 <= cr <= 1`; a result that is not finite gives `NoValue`.

Source: the series was derived in an earlier session from the crossflow equations and checked against its double integral
in the oracle. The derivation is not written in this section and no source was read, so the function stays in the gap list.

## crossflow_unmixed_effectiveness_approx

Calculates: a closed-form approximation of the same effectiveness.

Equation: `eps = 1 - exp((NTU^0.22 / Cr) (exp(-Cr NTU^0.78) - 1))`; `1 - exp(-NTU)` at `Cr = 0`. The exponents 0.22 and 0.78 are
fitted constants of the textbook form; they cannot be derived.

Steps in the code: check `ntu`, `cr`; `ntu = 0` gives 0. Compute in `f64`: `p22 = exp(0.22 ln n)`, `p78 = exp(0.78 ln n)`,
`inner = p22 exp_m1(-(c p78)) / c` (or `-n` at `c = 0`), result `-exp_m1(inner)` rounded to the float type, through `value`.

Range and errors: as the exact function.

Source: nobody read a source for the form; the function stays in the gap list.
