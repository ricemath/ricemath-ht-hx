I will fix the mirror refactor post-check findings within the assigned checkout.
I will preserve arithmetic order and fixture behavior while correcting NumPy typing.
I will reduce added helper functions to the stated budget, then run focused checks and the gate.
Reproduced six Pyright errors at np.finfo(D); Ruff already passes. Consolidating four private wrappers/helpers to reduce function count while keeping formulas local and independent of the oracle.
