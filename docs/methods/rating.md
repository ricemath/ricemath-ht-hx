# Methods of src/rating.rs

## effectiveness

Calculates: the effectiveness of any arrangement.

Equation: the effectiveness relation of the arrangement (see flow.md, shell_tube.md, crossflow_unmixed.md, crossflow_mixed.md).

Steps in the code: a `match` on `Arrangement` calls `counterflow_effectiveness`, `parallel_flow_effectiveness`,
`shell_tube_effectiveness`, `crossflow_unmixed_effectiveness`, `crossflow_cmax_mixed_effectiveness`,
`crossflow_cmin_mixed_effectiveness` or `crossflow_both_mixed_effectiveness`; the errors pass unchanged.

Range and errors: those of the called function.

Definition: a dispatch to the named function; it adds no formula.

## rate

Calculates: the duty and the outlet temperatures of an exchanger of known `UA`.

Equation: `cmin = min(Ch, Cc)`, `Cr = cmin / cmax`, `NTU = UA / cmin`, `eps = effectiveness(arrangement, NTU, Cr)`;
`Q = eps cmin (Thi - Tci)`, `Tho = Thi - Q / Ch`, `Tco = Tci + Q / Cc`.

Steps in the code: check `t_hot_in` finite; `t_cold_in` finite and at most `t_hot_in`; `c_hot`, `c_cold` finite and greater than 0;
`ua` finite and at least 0. `e = effectiveness(...)`, `dt = t_hot_in - t_cold_in`, `duty = (e cmin) dt`,
`t_hot_out = t_hot_in - (e (cmin / c_hot)) dt`, `t_cold_out = t_cold_in + (e (cmin / c_cold)) dt`; each result through `value`.

Range and errors: as above; an NTU outside the domain gives the error of `effectiveness` (name `ntu`).

Definition: the effectiveness is defined as `Q / (cmin (Thi - Tci))`, and the outlet temperatures follow from the energy balance of each stream.

## ntu

Calculates: the NTU of any arrangement from the effectiveness.

Steps in the code: a `match` on `Arrangement` calls `counterflow_ntu`, `parallel_flow_ntu`, `shell_tube_ntu`,
`crossflow_unmixed_ntu`, `crossflow_cmax_mixed_ntu` or `crossflow_cmin_mixed_ntu`; `CrossflowBothMixed` gives `InvalidInput` (name `arrangement`).

Range and errors: those of the called function.

Definition: a dispatch to the named function; it adds no formula.

## size_ua

Calculates: the `UA` that gives a stated duty.

Equation: `eps = duty / (cmin (Thi - Tci))`, `UA = ntu(arrangement, eps, cmin / cmax) cmin`.

Steps in the code: the checks of `rate` and `duty >= 0`. `dt = 0`: duty 0 gives 0, else `NoValue`. `eps = value(duty / (cmin dt))`,
`units = ntu(...)`, result `value(units cmin)`.

Range and errors: as above.

Definition: the inverse of `rate`: the effectiveness is `Q / (cmin dT)` and `UA = NTU cmin`.
