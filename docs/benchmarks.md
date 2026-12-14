# Batch candidate audit

The scalar source defines the batch results. This audit checks the operations in each
public relation function. It does not measure runtime or claim a speed increase.

Exactly one function qualifies over its full domain: `lmtd::p_and_r`. It uses
subtraction, division and finite and range checks. It has no iterative solver and
calls no transcendental function.

The packet requires 2 to 5 functions. Its stop case covers zero qualifying functions.
It does not cover one qualifying function. No batch API is added pending an owner
decision on that case. The table gives the selection reason for every candidate.

| Module | Function | Finding |
|---|---|---|
| `lmtd` | `p_and_r` | Qualifies: fixed subtraction and division, with finite and range checks. |
| `lmtd` | `log_mean_temperature_difference` | Leave out: unequal differences require `ln_1p` or `ln`. |
| `lmtd` | `counterflow_lmtd` | Leave out: calls the logarithmic mean for unequal end differences. |
| `lmtd` | `parallel_flow_lmtd` | Leave out: calls the logarithmic mean for unequal end differences. |
| `lmtd` | `mean_temperature_difference` | Leave out: calls LMTD and an arrangement correction factor. |
| `lmtd` | `ua_from_temperatures` | Leave out: calls the corrected mean temperature difference. |
| `flow` | `counterflow_effectiveness` | Leave out: general capacity ratios call `exp_m1`; only the balanced branch is arithmetic. |
| `flow` | `parallel_flow_effectiveness` | Leave out: calls `exp_m1`. |
| `flow` | `phase_change_effectiveness` | Leave out: calls `exp_m1`. |
| `flow` | `counterflow_temperatures_at` | Leave out: calls rating and the exponential profile helper. |
| `flow` | `parallel_flow_temperatures_at` | Leave out: calls rating and the exponential profile helper. |
| `flow_inverse` | `counterflow_ntu` | Leave out: general capacity ratios call `ln_1p`; only the balanced branch is arithmetic. |
| `flow_inverse` | `parallel_flow_ntu` | Leave out: calls `ln_1p`. |
| `flow_inverse` | `phase_change_ntu` | Leave out: calls `ln_1p`. |
| `shell_tube` | `shell_tube_effectiveness` | Leave out: calls `exp_m1`, with `ln_1p` for general shell combinations. |
| `shell_tube` | `shell_tube_ntu` | Leave out: calls `ln_1p`, with `exp_m1` for general shell combinations. |
| `shell_tube` | `series_counterflow_effectiveness` | Leave out: general unit counts and capacity ratios call `ln_1p` and `exp_m1`. |
| `shell_tube` | `series_counterflow_unit_effectiveness` | Leave out: general unit counts and capacity ratios call `ln_1p` and `exp_m1`. |
| `shell_tube` | `series_parallel_effectiveness` | Leave out: general unit counts call `ln_1p` and `exp_m1`. |
| `shell_tube` | `series_parallel_unit_effectiveness` | Leave out: general unit counts call `ln_1p` and `exp_m1`. |
| `crossflow_mixed` | `crossflow_cmax_mixed_effectiveness` | Leave out: calls `exp_m1`. |
| `crossflow_mixed` | `crossflow_cmin_mixed_effectiveness` | Leave out: calls `exp_m1`. |
| `crossflow_mixed` | `crossflow_both_mixed_effectiveness` | Leave out: the small-NTU polynomial still has an exponential capacity term in general; larger NTU also calls `exp_m1`. |
| `crossflow_mixed` | `crossflow_cmax_mixed_ntu` | Leave out: calls `ln_1p`. |
| `crossflow_mixed` | `crossflow_cmin_mixed_ntu` | Leave out: calls `ln_1p`, with extra limit handling near a rounded product of one. |
| `crossflow_mixed` | `crossflow_both_mixed_peak` | Leave out: uses an iterative solver and transcendental functions. |
| `crossflow_mixed` | `crossflow_both_mixed_ntu` | Leave out: finds the peak and uses an iterative solver. |
| `crossflow_unmixed` | `crossflow_unmixed_effectiveness` | Leave out: evaluates a series with input-dependent windows and termination. |
| `crossflow_unmixed` | `crossflow_unmixed_effectiveness_approx` | Leave out: calls logarithms and exponentials for fractional powers. |
| `crossflow_inverse` | `crossflow_unmixed_ntu` | Leave out: uses an iterative solver over the forward series. |
| `correction` | `shell_tube_correction_factor` | Leave out: calls `ln_1p`, with `exp_m1` for general shell combinations. |
| `correction` | `shell_tube_max_p` | Leave out over the full domain: one shell uses arithmetic and a square root, but general multiple shells call `ln_1p` and `exp_m1`. |
| `correction` | `correction_factor` | Leave out: general arrangements call logarithmic or iterative inverse functions. |
| `rating` | `effectiveness` | Leave out: dispatches to exponential or series functions. |
| `rating` | `rate` | Leave out: calls the arrangement effectiveness function. |
| `rating` | `ntu` | Leave out: dispatches to logarithmic or iterative inverse functions. |
| `rating` | `size_ua` | Leave out: calls the inverse dispatcher. |

A single-function batch API would keep the arithmetic selection rule. A two-function
API could include `shell_tube_max_p` if the owner permits scalar transcendental
fallbacks for multiple shells. Either choice needs a change to the packet requirements.
The arithmetic branches of other functions do not make their full domains qualify.
