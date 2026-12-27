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

Derivation: use the coordinates `x` in `0..n` along the hot path and `y` in `0..c` along the cold path, `n = NTU`, `c = Cr NTU`, and
temperatures scaled so that the hot inlet is 1 and the cold inlet is 0: `dT/dx = -(T - t)`, `dt/dy = T - t`, `T(0, y) = 1`, `t(x, 0) = 0`.
With `p_k(x) = exp(-x) x^k / k!` and `P(k + 1, x) = 1 - sum over j <= k of p_j(x)`, take `1 - T = sum over k of p_k(y) P(k + 1, x)` and
`t = T - sum over k of p_k(y) p_k(x)`. Check: `d/dx P(k + 1, x) = p_k(x)`, so `dT/dx = -sum p_k(y) p_k(x) = -(T - t)`. With `d/dy p_k = p_(k-1) - p_k`
(`p_(-1) = 0`), `dT/dy = -sum over k of (p_(k-1)(y) - p_k(y)) P(k + 1, x)`; collecting by `p_k(y)` and using `P(k + 1, x) - P(k + 2, x) = p_(k+1)(x)`
gives `dT/dy = sum p_k(y) p_(k+1)(x)`, and `dt/dy = dT/dy - sum (p_(k-1)(y) - p_k(y)) p_k(x) = sum p_k(y) p_k(x) = T - t`. Boundaries: `T(0, y) = 1` as `P(k + 1, 0) = 0`;
`p_k(0)` is 1 for `k = 0` and 0 otherwise, so `T(x, 0) = 1 - P(1, x) = exp(-x)` and `t(x, 0) = exp(-x) - p_0(x) = 0`.
The hot-stream outlet mean is `1 - eps` with `eps = (1 / c) integral over y of (1 - T(n, y)) dy`, and `integral over 0..c of p_k(y) dy = P(k + 1, c)`, so
`eps = (1 / c) sum over k >= 0 of P(k + 1, n) P(k + 1, c)`. All terms are positive. This is the hot stream with the smaller capacity (`Cr <= 1`);
`tests/citation_values.rs` checks the starting equations by central differences.

## crossflow_unmixed_effectiveness_approx

Calculates: a closed-form approximation of the same effectiveness.

Equation: `eps = 1 - exp((NTU^0.22 / Cr) (exp(-Cr NTU^0.78) - 1))`; `1 - exp(-NTU)` at `Cr = 0`. The exponents 0.22 and 0.78 are
fitted constants of the textbook form; they cannot be derived.

Steps in the code: check `ntu`, `cr`; `ntu = 0` gives 0. Compute in `f64`: `p22 = exp(0.22 ln n)`, `p78 = exp(0.78 ln n)`,
`inner = p22 exp_m1(-(c p78)) / c` (or `-n` at `c = 0`), result `-exp_m1(inner)` rounded to the float type, through `value`.

Range and errors: as the exact function.

Source: nobody read a source for the form; the function stays in the gap list.
