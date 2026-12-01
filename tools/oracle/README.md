# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (system Python is enough; no
virtual environment). The gate does not run them; it checks their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The only Python text of the oracle: route O (the closed form of each relation in mpmath at 70 digits, the crossflow series with exact Poisson tails, and an mpmath bracketing solver for the inverse functions), route S (an independent mpmath calculation: quadrature of the ODE solutions, the matrix exponential of the 1-2 shell ODEs, the gamma-function form and the double integral of the crossflow series, the NTU ratio for `F`, closed forms or Newton steps for the inverse functions) and route X (numpy float64 of the textbook forms, scipy for the crossflow series and its inverse). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each forward fixture row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror gives no finite value where the oracle has one, or when a row cannot be computed. |

Run from the repository root (about 2 minutes):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.

The option `--density K` (integer, default 1) writes fixtures with K times the grid points and sampled rows (today's points stay in the set) and states the density in each file header. For K above 1 the option `--out DIR` is required, the files go to DIR (no `MANIFEST`) and `tests/fixtures/` is never touched; with K = 1 the output is the same as without the option.
