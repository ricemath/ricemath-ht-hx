# ricemath-ht-hx for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-ht-hx/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-ht-hx/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-ht-hx/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-ht-hx/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-ht-hx/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-ht-hx/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-ht-hx/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-ht-hx/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-ht-hx/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-ht-hx/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-ht-hx/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-ht-hx/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-ht-hx/blob/main/cobol/README.md)

<!-- functions:begin (written by tools/gen_kotlin.py) -->

| Function | Inputs, with units | Result, with unit | Forms |
|---|---|---|---|
| `Hx.correctionFactor` | `arrangement` no unit; `p` no unit; `r` no unit | Correction factor F, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.counterflowEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.counterflowLmtd` | `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit | LMTD in K or °C difference. | `Double`, `Float`, `Measured` |
| `Hx.counterflowNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.counterflowTemperaturesAt` | `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `ua` W/K; `z` no unit | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedCorrectionFactor` | `p` no unit; `r` no unit | Correction factor F, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.crossflowBothMixedPeak` | `cr` no unit | A pair `[ntu_at_peak, effectiveness_at_peak]`, both with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowCmaxMixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowCmaxMixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.crossflowCminMixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowCminMixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.crossflowUnmixedEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowUnmixedEffectivenessApprox` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.crossflowUnmixedNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.effectiveness` | `arrangement` no unit; `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.logMeanTemperatureDifference` | `dtA` K or °C difference; `dtB` same difference unit | The log mean temperature difference, in the input difference unit. | `Double`, `Float`, `Measured` |
| `Hx.meanTemperatureDifference` | `a` no unit; `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit | The corrected mean temperature difference in K or °C difference. | `Double`, `Float`, `Measured` |
| `Hx.ntu` | `arrangement` no unit; `effectiveness` no unit; `cr` no unit | NTU, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.pAndR` | `tIn` °C or K; `tOut` same temperature unit; `tOtherIn` same temperature unit; `tOtherOut` same temperature unit | A pair `[p, r]`, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowEffectiveness` | `ntu` no unit; `cr` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowLmtd` | `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit | LMTD in K or °C difference. | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowNtu` | `effectiveness` no unit; `cr` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.parallelFlowTemperaturesAt` | `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `ua` W/K; `z` no unit | A pair `[hot_temperature, cold_temperature]` in the input temperature unit. | `Double`, `Float`, `Measured` |
| `Hx.phaseChangeEffectiveness` | `ntu` no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.phaseChangeNtu` | `effectiveness` no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.rate` | `arrangement` no unit; `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `ua` W/K | A `Rating` with `duty` in W and `t_hot_out` and `t_cold_out` in the input temperature unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesCounterflowEffectiveness` | `unitEffectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of the group, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesCounterflowUnitEffectiveness` | `effectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of one unit, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesParallelEffectiveness` | `unitEffectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of the group, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.seriesParallelUnitEffectiveness` | `effectiveness` no unit; `cr` no unit; `units` count, no unit | Effectiveness of one unit, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellFCorrectionFactor` | `p` no unit; `r` no unit | F, no unit | `Double`, `Float`, `Measured` |
| `Hx.shellFNtu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellFP` | `ntu1` no unit; `r` no unit | P, no unit, in [0, min(1, 1/r)]. | `Double`, `Float`, `Measured` |
| `Hx.shellJ2CorrectionFactor` | `p` no unit; `r` no unit | F, no unit, in (0, 1]. | `Double`, `Float`, `Measured` |
| `Hx.shellJ2Ntu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellJ2P` | `ntu1` no unit; `r` no unit | P, no unit. P rises with ntu1 to a peak, then falls. | `Double`, `Float`, `Measured` |
| `Hx.shellJCorrectionFactor` | `p` no unit; `r` no unit | F, no unit, in (0, 1]. | `Double`, `Float`, `Measured` |
| `Hx.shellJNtu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellJP` | `ntu1` no unit; `r` no unit | P, no unit, in [0, 2/(2+r)] for r <= 2, else [0, 1/r]. | `Double`, `Float`, `Measured` |
| `Hx.shellTubeCorrectionFactor` | `p` no unit; `r` no unit; `shellPasses` count, no unit | Correction factor F, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellTubeEffectiveness` | `ntu` no unit; `cr` no unit; `shellPasses` count, no unit | Effectiveness, with no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellTubeMaxP` | `r` no unit; `shellPasses` count, no unit | The limiting P, with no unit | `Double`, `Float`, `Measured` |
| `Hx.shellTubeNtu` | `effectiveness` no unit; `cr` no unit; `shellPasses` count, no unit | NTU, with no unit | `Double`, `Float`, `Measured` |
| `Hx.shellXCorrectionFactor` | `p` no unit; `r` no unit | F, no unit, in (0, 1]. | `Double`, `Float`, `Measured` |
| `Hx.shellXNtu1` | `p` no unit; `r` no unit | ntu1, no unit. | `Double`, `Float`, `Measured` |
| `Hx.shellXP` | `ntu1` no unit; `r` no unit | P, no unit. | `Double`, `Float`, `Measured` |
| `Hx.sizeUa` | `arrangement` no unit; `tHotIn` °C or K; `tColdIn` same temperature unit; `cHot` W/K; `cCold` W/K; `duty` W | Conductance in W/K. | `Double`, `Float`, `Measured` |
| `Hx.uaFromTemperatures` | `a` no unit; `tHotIn` °C or K; `tHotOut` same temperature unit; `tColdIn` same temperature unit; `tColdOut` same temperature unit; `duty` W | Conductance in W/K. | `Double`, `Float`, `Measured` |
| `Hx.version` | none | see the section | `Double` |

Not in this language: abs, correction_factor_propagate, correction_factor_u, crossflow_both_mixed_correction_factor_propagate, crossflow_both_mixed_correction_factor_u, crossflow_both_mixed_peak_propagate, crossflow_both_mixed_peak_u, effectiveness_propagate, effectiveness_u, exp, exp_m1, from_f64, is_finite, is_nan, ln, ln_1p, log_mean_temperature_difference_propagate, log_mean_temperature_difference_u, max, mean_temperature_difference_propagate, mean_temperature_difference_u, min, ntu_propagate, ntu_u, p_and_r_batch, p_and_r_propagate, p_and_r_u, phase_change_effectiveness_propagate, phase_change_effectiveness_u, phase_change_ntu_propagate, phase_change_ntu_u, rate_propagate, rate_u, shell_tube_correction_factor_propagate, shell_tube_correction_factor_u, shell_tube_max_p_propagate, shell_tube_max_p_u, size_ua_propagate, size_ua_u, sqrt, to_f64, ua_from_temperatures_propagate, ua_from_temperatures_u

### correctionFactor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for a selected flow arrangement. Use it when you want one function for several device types.

### counterflowEffectiveness

**In plain words:** Tells you what share of the possible heat a device moves when the streams travel in opposite directions. Use it when you know the device size and both flow capacities.

### counterflowLmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in opposite directions.

### counterflowNtu

**In plain words:** Finds the size needed for a requested heat share when streams travel in opposite directions. Use it before choosing conductance.

### counterflowTemperaturesAt

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for opposite flow directions.

### crossflowBothMixedCorrectionFactor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for crossflow with both fluids mixed. Call `crossflow_both_mixed_correction_factor(p, r)`; it has no options. It is in the module `crossflow_both_mixed_f`.

### crossflowBothMixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when both crossing streams can mix across their widths. A larger device can give a smaller share in this model.

### crossflowBothMixedNtu

**In plain words:** Finds the smaller size that gives a requested heat share when both crossing streams can mix. Use it for the part of the size range where heat share rises with size.

### crossflowBothMixedPeak

**In plain words:** Finds the size that moves the largest heat share when both crossing streams can mix. Use it to locate the point beyond which a larger device gives a smaller heat share.

### crossflowCmaxMixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the larger heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

### crossflowCmaxMixedNtu

**In plain words:** Finds the size needed when the crossing stream with the larger heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

### crossflowCminMixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when the crossing stream with the smaller heat capacity rate can mix across its width. Use it when the other stream stays in separate channels.

### crossflowCminMixedNtu

**In plain words:** Finds the size needed when the crossing stream with the smaller heat capacity rate can mix. Use it to see whether a requested heat share can be reached.

### crossflowUnmixedEffectiveness

**In plain words:** Tells you what share of the possible heat moves when the streams cross and each stays in separate channels. Use it when neither stream can mix across its width.

### crossflowUnmixedEffectivenessApprox

**In plain words:** Estimates what share of the possible heat moves when both crossing streams stay in separate channels. Use it when a quick estimate is sufficient.

### crossflowUnmixedNtu

**In plain words:** Finds the size needed when both crossing streams stay in separate channels. Use it for a requested heat share with neither stream mixed.

### effectiveness

**In plain words:** Finds what share of the possible heat a device moves for the flow arrangement you select. Use it when your program chooses the device type while it runs.

### logMeanTemperatureDifference

**In plain words:** Finds one mean temperature difference from the differences at the two ends. Use it when you know how much warmer one stream is at each end.

### meanTemperatureDifference

**In plain words:** Finds the mean temperature difference that drives heat through the selected device. Use it when you know all four end temperatures.

### ntu

**In plain words:** Finds the size needed for a requested heat share with the flow arrangement you select. Use it when the device type can change while your program runs.

### pAndR

**In plain words:** Turns four stream temperatures into the two ratios used to correct the mean temperature difference. Choose either stream as the reference and keep that choice for all four inputs.

### parallelFlowEffectiveness

**In plain words:** Tells you what share of the possible heat a device moves when both streams travel in the same direction. Use it to assess a device of known size.

### parallelFlowLmtd

**In plain words:** Finds the mean temperature difference from the four temperatures at the ends. Use it when the streams move in the same direction.

### parallelFlowNtu

**In plain words:** Finds the size needed for a requested heat share when both streams travel in the same direction. Use it to check whether that share is possible.

### parallelFlowTemperaturesAt

**In plain words:** Finds how warm both streams are at a chosen position inside the device. Use it to inspect temperatures between the inlet and outlet for the same flow direction.

### phaseChangeEffectiveness

**In plain words:** Tells you what share of the possible heat moves when one stream stays at a fixed temperature as it boils or condenses. Use it when the capacity ratio is zero.

### phaseChangeNtu

**In plain words:** Finds the size needed when one stream boils or condenses at a fixed temperature. Use it for a requested heat share at zero capacity ratio.

### rate

**In plain words:** Finds how much heat a device moves and how warm both streams will be when they leave. Use it when you know the inlet conditions and conductance.

### seriesCounterflowEffectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in opposite order.

### seriesCounterflowUnitEffectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in opposite order.

### seriesParallelEffectiveness

**In plain words:** Finds the heat share of a group from the heat share of one equal unit. Use it when the two streams pass through the units in the same order.

### seriesParallelUnitEffectiveness

**In plain words:** Finds the heat share each equal unit must provide to reach the requested share for the whole group. Use it when the two streams pass through the units in the same order.

### shellFCorrectionFactor

**In plain words:** Gives the correction factor of a TEMA F shell with two tube passes. It is 1.

### shellFNtu1

**In plain words:** Finds the size ntu1 = UA / Cs of a TEMA F shell for a requested P.

### shellFP

**In plain words:** Finds the share of the largest temperature drop of the shell fluid in a TEMA F shell with two tube passes. It is a counterflow exchanger.

### shellJ2CorrectionFactor

**In plain words:** Gives the correction factor of a TEMA J shell, two tube passes.

### shellJ2Ntu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, two tube passes, for a requested P, on the rising branch.

### shellJ2P

**In plain words:** Finds P of a TEMA J shell, divided flow, two tube passes, shell inlet at the middle nozzle.

### shellJCorrectionFactor

**In plain words:** Gives the correction factor of a TEMA J shell, one tube pass.

### shellJNtu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA J shell, one tube pass, for a requested P.

### shellJP

**In plain words:** Finds P of a TEMA J shell, divided flow, one tube pass, shell inlet at the middle nozzle.

### shellTubeCorrectionFactor

**In plain words:** Finds how much to adjust the counterflow mean temperature difference for shell-and-tube casings. Use it when the end temperatures and number of casings are known.

### shellTubeEffectiveness

**In plain words:** Tells you what share of the possible heat moves through equal shell-and-tube casings connected in turn. Use it when each casing has one shell pass and an even number of tube passes.

### shellTubeMaxP

**In plain words:** Finds the upper limit of the chosen stream temperature ratio for a shell-and-tube device. Use it to check whether your target temperatures can be reached.

### shellTubeNtu

**In plain words:** Finds the total size needed across equal shell-and-tube casings. Use it to reach a requested heat share with a known number of casings.

### shellXCorrectionFactor

**In plain words:** Gives the correction factor of a TEMA X shell.

### shellXNtu1

**In plain words:** Finds ntu1 = UA / Cs of a TEMA X shell for a requested P.

### shellXP

**In plain words:** Finds P of a TEMA X shell, pure crossflow with both fluids unmixed. It equals crossflow_unmixed_effectiveness.

### sizeUa

**In plain words:** Finds the conductance needed to move a requested heat duty. Use it when you know the inlet temperatures and flow capacities and need to choose a device size.

### uaFromTemperatures

**In plain words:** Finds the conductance needed to move a known heat duty between known end temperatures. Use it to assess a device from measured inlet and outlet temperatures.

C functions with no Kotlin call (the file `kotlin/not-in-this-package.tsv` gives the reason for each): `rm_hx_error_kind`, `rm_hx_error_kind_name`, `rm_ht_hx_note_text`, `rm_hx_correction_factor_propagate_f32`, `rm_hx_counterflow_effectiveness_propagate_f32`, `rm_hx_counterflow_lmtd_propagate_f32`, `rm_hx_counterflow_ntu_propagate_f32`, `rm_hx_counterflow_temperatures_at_propagate_f32`, `rm_hx_crossflow_both_mixed_correction_factor_propagate_f32`, `rm_hx_crossflow_both_mixed_effectiveness_propagate_f32`, `rm_hx_crossflow_both_mixed_ntu_propagate_f32`, `rm_hx_crossflow_both_mixed_peak_propagate_f32`, `rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32`, `rm_hx_crossflow_cmax_mixed_ntu_propagate_f32`, `rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32`, `rm_hx_crossflow_cmin_mixed_ntu_propagate_f32`, `rm_hx_crossflow_unmixed_effectiveness_propagate_f32`, `rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32`, `rm_hx_crossflow_unmixed_ntu_propagate_f32`, `rm_hx_effectiveness_propagate_f32`, `rm_hx_log_mean_temperature_difference_propagate_f32`, `rm_hx_mean_temperature_difference_propagate_f32`, `rm_hx_ntu_propagate_f32`, `rm_hx_p_and_r_propagate_f32`, `rm_hx_parallel_flow_effectiveness_propagate_f32`, `rm_hx_parallel_flow_lmtd_propagate_f32`, `rm_hx_parallel_flow_ntu_propagate_f32`, `rm_hx_parallel_flow_temperatures_at_propagate_f32`, `rm_hx_phase_change_effectiveness_propagate_f32`, `rm_hx_phase_change_ntu_propagate_f32`, `rm_hx_rate_propagate_f32`, `rm_hx_series_counterflow_effectiveness_propagate_f32`, `rm_hx_series_counterflow_unit_effectiveness_propagate_f32`, `rm_hx_series_parallel_effectiveness_propagate_f32`, `rm_hx_series_parallel_unit_effectiveness_propagate_f32`, `rm_hx_shell_f_correction_factor_propagate_f32`, `rm_hx_shell_f_ntu1_propagate_f32`, `rm_hx_shell_f_p_propagate_f32`, `rm_hx_shell_j2_correction_factor_propagate_f32`, `rm_hx_shell_j2_ntu1_propagate_f32`, `rm_hx_shell_j2_p_propagate_f32`, `rm_hx_shell_j_correction_factor_propagate_f32`, `rm_hx_shell_j_ntu1_propagate_f32`, `rm_hx_shell_j_p_propagate_f32`, `rm_hx_shell_tube_correction_factor_propagate_f32`, `rm_hx_shell_tube_effectiveness_propagate_f32`, `rm_hx_shell_tube_max_p_propagate_f32`, `rm_hx_shell_tube_ntu_propagate_f32`, `rm_hx_shell_x_correction_factor_propagate_f32`, `rm_hx_shell_x_ntu1_propagate_f32`, `rm_hx_shell_x_p_propagate_f32`, `rm_hx_size_ua_propagate_f32`, `rm_hx_ua_from_temperatures_propagate_f32`, `rm_ht_hx_correction_factor_u`, `rm_ht_hx_correction_factor_f32_u`, `rm_ht_hx_counterflow_effectiveness_u`, `rm_ht_hx_counterflow_effectiveness_f32_u`, `rm_ht_hx_counterflow_lmtd_u`, `rm_ht_hx_counterflow_lmtd_f32_u`, `rm_ht_hx_counterflow_ntu_u`, `rm_ht_hx_counterflow_ntu_f32_u`, `rm_ht_hx_counterflow_temperatures_at_u`, `rm_ht_hx_counterflow_temperatures_at_f32_u`, `rm_ht_hx_crossflow_both_mixed_correction_factor_u`, `rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u`, `rm_ht_hx_crossflow_both_mixed_effectiveness_u`, `rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_both_mixed_ntu_u`, `rm_ht_hx_crossflow_both_mixed_ntu_f32_u`, `rm_ht_hx_crossflow_both_mixed_peak_u`, `rm_ht_hx_crossflow_both_mixed_peak_f32_u`, `rm_ht_hx_crossflow_cmax_mixed_effectiveness_u`, `rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_cmax_mixed_ntu_u`, `rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u`, `rm_ht_hx_crossflow_cmin_mixed_effectiveness_u`, `rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_cmin_mixed_ntu_u`, `rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_f32_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_approx_u`, `rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u`, `rm_ht_hx_crossflow_unmixed_ntu_u`, `rm_ht_hx_crossflow_unmixed_ntu_f32_u`, `rm_ht_hx_effectiveness_u`, `rm_ht_hx_effectiveness_f32_u`, `rm_ht_hx_log_mean_temperature_difference_u`, `rm_ht_hx_log_mean_temperature_difference_f32_u`, `rm_ht_hx_mean_temperature_difference_u`, `rm_ht_hx_mean_temperature_difference_f32_u`, `rm_ht_hx_ntu_u`, `rm_ht_hx_ntu_f32_u`, `rm_ht_hx_p_and_r_u`, `rm_ht_hx_p_and_r_f32_u`, `rm_ht_hx_parallel_flow_effectiveness_u`, `rm_ht_hx_parallel_flow_effectiveness_f32_u`, `rm_ht_hx_parallel_flow_lmtd_u`, `rm_ht_hx_parallel_flow_lmtd_f32_u`, `rm_ht_hx_parallel_flow_ntu_u`, `rm_ht_hx_parallel_flow_ntu_f32_u`, `rm_ht_hx_parallel_flow_temperatures_at_u`, `rm_ht_hx_parallel_flow_temperatures_at_f32_u`, `rm_ht_hx_phase_change_effectiveness_u`, `rm_ht_hx_phase_change_effectiveness_f32_u`, `rm_ht_hx_phase_change_ntu_u`, `rm_ht_hx_phase_change_ntu_f32_u`, `rm_ht_hx_rate_u`, `rm_ht_hx_rate_f32_u`, `rm_ht_hx_series_counterflow_effectiveness_u`, `rm_ht_hx_series_counterflow_effectiveness_f32_u`, `rm_ht_hx_series_counterflow_unit_effectiveness_u`, `rm_ht_hx_series_counterflow_unit_effectiveness_f32_u`, `rm_ht_hx_series_parallel_effectiveness_u`, `rm_ht_hx_series_parallel_effectiveness_f32_u`, `rm_ht_hx_series_parallel_unit_effectiveness_u`, `rm_ht_hx_series_parallel_unit_effectiveness_f32_u`, `rm_ht_hx_shell_f_correction_factor_u`, `rm_ht_hx_shell_f_correction_factor_f32_u`, `rm_ht_hx_shell_f_ntu1_u`, `rm_ht_hx_shell_f_ntu1_f32_u`, `rm_ht_hx_shell_f_p_u`, `rm_ht_hx_shell_f_p_f32_u`, `rm_ht_hx_shell_j2_correction_factor_u`, `rm_ht_hx_shell_j2_correction_factor_f32_u`, `rm_ht_hx_shell_j2_ntu1_u`, `rm_ht_hx_shell_j2_ntu1_f32_u`, `rm_ht_hx_shell_j2_p_u`, `rm_ht_hx_shell_j2_p_f32_u`, `rm_ht_hx_shell_j_correction_factor_u`, `rm_ht_hx_shell_j_correction_factor_f32_u`, `rm_ht_hx_shell_j_ntu1_u`, `rm_ht_hx_shell_j_ntu1_f32_u`, `rm_ht_hx_shell_j_p_u`, `rm_ht_hx_shell_j_p_f32_u`, `rm_ht_hx_shell_tube_correction_factor_u`, `rm_ht_hx_shell_tube_correction_factor_f32_u`, `rm_ht_hx_shell_tube_effectiveness_u`, `rm_ht_hx_shell_tube_effectiveness_f32_u`, `rm_ht_hx_shell_tube_max_p_u`, `rm_ht_hx_shell_tube_max_p_f32_u`, `rm_ht_hx_shell_tube_ntu_u`, `rm_ht_hx_shell_tube_ntu_f32_u`, `rm_ht_hx_shell_x_correction_factor_u`, `rm_ht_hx_shell_x_correction_factor_f32_u`, `rm_ht_hx_shell_x_ntu1_u`, `rm_ht_hx_shell_x_ntu1_f32_u`, `rm_ht_hx_shell_x_p_u`, `rm_ht_hx_shell_x_p_f32_u`, `rm_ht_hx_size_ua_u`, `rm_ht_hx_size_ua_f32_u`, `rm_ht_hx_ua_from_temperatures_u`, `rm_ht_hx_ua_from_temperatures_f32_u`.

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-ht-hx/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
