# Methods of src/crossflow_inverse.rs

## crossflow_unmixed_ntu

Calculates: the NTU of crossflow with both fluids unmixed, for a given effectiveness `v`.

Equation: the root `n` of `crossflow_unmixed_effectiveness(n, Cr) = v`.

Steps in the code: check `effectiveness` then `cr`. `v = 0` gives 0. `cr = 0`: `v = 1` gives `NoValue`, else `-ln_1p(-v)`.
`v >= f(1e6)` gives `NoValue`, with `f(n) = crossflow_unmixed_effectiveness(min(n, 1e6), cr)`. Else the root is found with the
monotone solver (`crate::solve::solve_monotone`, start 1, growing upward). The result goes through `value`.

Range and errors: `0 <= v < 1`, and `v` below the value at NTU `1e6`.

Derivation: `eps(NTU, Cr)` of crossflow_unmixed_effectiveness is solved for NTU numerically with the monotone solver; the equation solved is the derived series and no other formula enters.
That `eps` increases with NTU at fixed `Cr` is checked by the oracle fixtures, not proved here.
