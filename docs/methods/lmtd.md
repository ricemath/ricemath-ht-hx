# Methods of src/lmtd.rs

Temperatures in any one unit (the same unit for all of them); results in that unit.

## log_mean_temperature_difference

Calculates: the log mean of two end temperature differences.

Equation: `(a - b) / ln(a / b)`; `a` when `a = b`.

Steps in the code: check `dt_a`, `dt_b` finite and greater than 0. `lo = min`, `hi = max`; `hi = lo` gives `hi`. `r = hi / lo`.
`r <= 2`: `(hi - lo) / ln_1p((hi - lo) / lo)`; `r` finite: `(hi - lo) / ln(r)`; else `(hi - lo) / (ln(hi) - ln(lo))`.
The `ln_1p` form is exact where the textbook form is 0/0.

Range and errors: both inputs greater than 0 (`InvalidInput`); a non-finite result gives `NoValue`.

Definition: the LMTD is defined by this expression; no source is needed for a definition.

## counterflow_lmtd

Calculates: the LMTD of a counterflow exchanger.

Equation: `a = Thi - Tco`, `b = Tho - Tci`; the log mean of `a` and `b`.

Steps in the code: each temperature finite; `a`, `b` finite and greater than 0, else `NoValue` (a temperature cross); then the log mean.

Range and errors: as above.

Definition: the end differences of the counterflow arrangement and the log mean above.

## parallel_flow_lmtd

Calculates: the LMTD of a parallel-flow exchanger.

Equation: `a = Thi - Tci`, `b = Tho - Tco`; the log mean of `a` and `b`.

Steps in the code: as counterflow_lmtd with these end differences.

Range and errors: as above.

Definition: the end differences of the parallel-flow arrangement and the log mean above.

## p_and_r

Calculates: `P` and `R` of a stream from four temperatures.

Equation: `P = (t_out - t_in) / (t_other_in - t_in)`, `R = (t_other_in - t_other_out) / (t_out - t_in)`.

Steps in the code: each temperature finite; compute the three differences, `p`, `r`; if any is not finite, or `p` is outside [0, 1], or
`r < 0`, return `NoValue`; else `[p, r]`.

Range and errors: as above.

Definition: `P` and `R` are defined by these two quotients.

## mean_temperature_difference

Calculates: the corrected mean temperature difference `F LMTD_counterflow`.

Equation: `F(P, R) LMTD_counterflow`.

Steps in the code: check the four temperatures; `[p, r] = p_and_r(t_cold_in, t_cold_out, t_hot_in, t_hot_out)`;
`f = correction_factor(arrangement, p, r)`; result `f counterflow_lmtd(...)` through `value`.

Range and errors: the errors of `p_and_r`, `correction_factor` and `counterflow_lmtd`.

Definition: the mean difference is `F` times the counterflow LMTD by the definition of `F` (correction.md).

## ua_from_temperatures

Calculates: `UA` from the duty and the four end temperatures.

Equation: `UA = duty / (F LMTD_counterflow)`.

Steps in the code: check the temperatures and `duty >= 0`; divide by `mean_temperature_difference` through `value`.

Range and errors: as `mean_temperature_difference`, and `duty >= 0`.

Definition: `Q = UA` times the mean difference.
