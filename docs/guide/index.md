# Choose a heat exchanger calculation

Find a heat exchanger function for effectiveness-NTU sizing, log mean temperature difference (LMTD), shell-and-tube correction factor F, heat duty or outlet temperatures.

## What you can compute

These guides follow the task groups in the [README](../../README.md).
Each page gives a runnable example, input units and domains, errors, validation results and pitfalls.

- [Compute effectiveness from NTU](effectiveness-from-ntu.md): Calculate dimensionless effectiveness for counterflow, parallel flow or phase change.
- [Find NTU from effectiveness](ntu-from-effectiveness.md): Size counterflow, parallel-flow or phase-change exchangers, then obtain UA from NTU and Cmin.
- [Compute shell-and-tube effectiveness](shell-and-tube-effectiveness.md): Calculate effectiveness or invert it for N shells in counterflow series.
- [Compute crossflow effectiveness](crossflow-effectiveness.md): Choose the unmixed or mixed-stream relation and find the supported inverses.
- [Compute log mean temperature difference](log-mean-temperature-difference.md): Calculate LMTD from end differences or four temperatures.
- [Compute the shell-and-tube LMTD correction factor](shell-and-tube-lmtd-correction-factor.md): Find F and the limiting temperature effectiveness P from P, R and shell count.
- [Compute heat duty and outlet temperatures](heat-exchanger-duty-and-outlet-temperatures.md): Rate an exchanger from inlet conditions, capacity rates and UA.
- [Use numbers with an uncertainty](numbers-with-an-uncertainty.md): Give a value and a standard deviation for each input and get the standard deviation of the result.

## Which function do I need?

| Question or search term | Public function(s) | Guide |
|---|---|---|
| What fraction of the maximum heat transfer occurs? epsilon, ε-NTU, countercurrent, cocurrent | `counterflow_effectiveness`, `parallel_flow_effectiveness` | [Effectiveness from NTU](effectiveness-from-ntu.md) |
| How do I model a condenser or evaporator? phase change, Cr = 0 | `phase_change_effectiveness`, `phase_change_ntu` | [Phase-change effectiveness](effectiveness-from-ntu.md) |
| What UA meets my target duty? inverse effectiveness, number of transfer units, sizing | `counterflow_ntu`, `parallel_flow_ntu`, `phase_change_ntu` | [NTU from effectiveness](ntu-from-effectiveness.md) |
| How do I model a 1-2 or multi-pass shell-and-tube exchanger? shells in series | `shell_tube_effectiveness`, `shell_tube_ntu` | [Shell-and-tube effectiveness](shell-and-tube-effectiveness.md) |
| Which crossflow mixing case applies? both unmixed, Cmax mixed, Cmin mixed, both mixed | `crossflow_unmixed_effectiveness`, `crossflow_cmax_mixed_effectiveness`, `crossflow_cmin_mixed_effectiveness`, `crossflow_both_mixed_effectiveness` | [Crossflow effectiveness](crossflow-effectiveness.md) |
| What NTU gives my crossflow effectiveness? inverse crossflow | `crossflow_unmixed_ntu`, `crossflow_cmax_mixed_ntu`, `crossflow_cmin_mixed_ntu` | [Crossflow inverses and limits](crossflow-effectiveness.md) |
| What is the logarithmic mean ΔT? LMTD, end temperature differences | `log_mean_temperature_difference`, `counterflow_lmtd`, `parallel_flow_lmtd` | [Log mean temperature difference](log-mean-temperature-difference.md) |
| How do I correct counterflow LMTD for shell-and-tube? F factor, P-R method, largest P | `shell_tube_correction_factor`, `shell_tube_max_p` | [LMTD correction factor](shell-and-tube-lmtd-correction-factor.md) |
| What heat load and discharge temperatures result from UA? duty, rating, outlet temperature | `rate` | [Duty and outlet temperatures](heat-exchanger-duty-and-outlet-temperatures.md) |
| How do I choose the flow arrangement at runtime? effectiveness dispatcher | `effectiveness` | [Rating and arrangement selection](heat-exchanger-duty-and-outlet-temperatures.md) |

| How much can my result vary when my inputs are measured? standard deviation, error bar, measured number | `counterflow_effectiveness_u` and the other `_u` functions | [Numbers with an uncertainty](numbers-with-an-uncertainty.md) |

Every README task group has a page. See [release scope](../../PLAN.md) for calculations outside this release.
For formulas and citation read states, follow each guide's specification links; [validation results](../validation-report.json) describe fixture checks.
