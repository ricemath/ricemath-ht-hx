import { call, engine } from "./engine.ts";

/**
 * Effectiveness of crossflow with only the larger-capacity stream mixed.
 * @customfunction CROSSFLOW_CMAX_MIXED_EFFECTIVENESS
 * @param ntu Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function crossflow_cmax_mixed_effectiveness(ntu: number, cr: number): number {
  return call(() => engine().f64.crossflowCmaxMixedEffectiveness(ntu, cr));
}

/**
 * Effectiveness of crossflow with only the smaller-capacity stream mixed.
 * @customfunction CROSSFLOW_CMIN_MIXED_EFFECTIVENESS
 * @param ntu Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function crossflow_cmin_mixed_effectiveness(ntu: number, cr: number): number {
  return call(() => engine().f64.crossflowCminMixedEffectiveness(ntu, cr));
}

/**
 * Effectiveness of crossflow with both streams mixed; it can fall after its maximum.
 * @customfunction CROSSFLOW_BOTH_MIXED_EFFECTIVENESS
 * @param ntu Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function crossflow_both_mixed_effectiveness(ntu: number, cr: number): number {
  return call(() => engine().f64.crossflowBothMixedEffectiveness(ntu, cr));
}

/**
 * NTU of crossflow with only the larger-capacity stream mixed, from effectiveness.
 * @customfunction CROSSFLOW_CMAX_MIXED_NTU
 * @param effectiveness Dimensionless, finite in [0, 1], below (1-exp(-cr))/cr, or 1 at cr=0.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Number of transfer units UA/Cmin, dimensionless.
 */
export function crossflow_cmax_mixed_ntu(effectiveness: number, cr: number): number {
  return call(() => engine().f64.crossflowCmaxMixedNtu(effectiveness, cr));
}

/**
 * NTU with the smaller-capacity stream mixed; effectiveness below 1-exp(-1/cr).
 * @customfunction CROSSFLOW_CMIN_MIXED_NTU
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Number of transfer units UA/Cmin, dimensionless.
 */
export function crossflow_cmin_mixed_ntu(effectiveness: number, cr: number): number {
  return call(() => engine().f64.crossflowCminMixedNtu(effectiveness, cr));
}

/**
 * Maximum effectiveness and its NTU for crossflow with both streams mixed.
 * @customfunction CROSSFLOW_BOTH_MIXED_PEAK
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in (0, 1].
 * @returns One row: ntu, effectiveness; both dimensionless.
 */
export function crossflow_both_mixed_peak(cr: number): number[][] {
  return call(() => {
    const { ntu, effectiveness } = engine().f64.crossflowBothMixedPeak(cr);
    return [[ntu, effectiveness]];
  });
}

/**
 * Lower-branch NTU for both-mixed crossflow; effectiveness strictly below the peak.
 * @customfunction CROSSFLOW_BOTH_MIXED_NTU
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Number of transfer units UA/Cmin, dimensionless.
 */
export function crossflow_both_mixed_ntu(effectiveness: number, cr: number): number {
  return call(() => engine().f64.crossflowBothMixedNtu(effectiveness, cr));
}

/**
 * Exact effectiveness of crossflow with neither stream mixed.
 * @customfunction CROSSFLOW_UNMIXED_EFFECTIVENESS
 * @param ntu Number of transfer units UA/Cmin, dimensionless, finite in [0, 1e6].
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function crossflow_unmixed_effectiveness(ntu: number, cr: number): number {
  return call(() => engine().f64.crossflowUnmixedEffectiveness(ntu, cr));
}

/**
 * Approximate effectiveness of crossflow with neither stream mixed.
 * @customfunction CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX
 * @param ntu Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function crossflow_unmixed_effectiveness_approx(ntu: number, cr: number): number {
  return call(() => engine().f64.crossflowUnmixedEffectivenessApprox(ntu, cr));
}

/**
 * NTU of unmixed crossflow; target below the forward value at NTU 1e6 for cr>0.
 * @customfunction CROSSFLOW_UNMIXED_NTU
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Number of transfer units UA/Cmin, dimensionless.
 */
export function crossflow_unmixed_ntu(effectiveness: number, cr: number): number {
  return call(() => engine().f64.crossflowUnmixedNtu(effectiveness, cr));
}

/**
 * NTU of counterflow from effectiveness strictly below 1.
 * @customfunction COUNTERFLOW_NTU
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Number of transfer units UA/Cmin, dimensionless.
 */
export function counterflow_ntu(effectiveness: number, cr: number): number {
  return call(() => engine().f64.counterflowNtu(effectiveness, cr));
}

/**
 * NTU of parallel flow from effectiveness strictly below 1/(1+cr).
 * @customfunction PARALLEL_FLOW_NTU
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Number of transfer units UA/Cmin, dimensionless.
 */
export function parallel_flow_ntu(effectiveness: number, cr: number): number {
  return call(() => engine().f64.parallelFlowNtu(effectiveness, cr));
}

/**
 * NTU at zero capacity ratio from effectiveness strictly below 1.
 * @customfunction PHASE_CHANGE_NTU
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit.
 * @returns Number of transfer units UA/Cmin, dimensionless.
 */
export function phase_change_ntu(effectiveness: number): number {
  return call(() => engine().f64.phaseChangeNtu(effectiveness));
}

/**
 * Shell-and-tube LMTD correction below the maximum P and with P R below 1.
 * @customfunction SHELL_TUBE_CORRECTION_FACTOR
 * @param p Temperature effectiveness of the named stream, dimensionless, finite in [0, 1].
 * @param r Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.
 * @param shell_passes Shell count, dimensionless integer in [1, 4294967295].
 * @returns LMTD correction factor, dimensionless.
 */
export function shell_tube_correction_factor(p: number, r: number, shell_passes: number): number {
  return call(() => engine().f64.shellTubeCorrectionFactor(p, r, shell_passes));
}

/**
 * Largest temperature effectiveness P of shells in counterflow series.
 * @customfunction SHELL_TUBE_MAX_P
 * @param r Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.
 * @param shell_passes Shell count, dimensionless integer in [1, 4294967295].
 * @returns Maximum P, dimensionless; use P below this limit for positive R.
 */
export function shell_tube_max_p(r: number, shell_passes: number): number {
  return call(() => engine().f64.shellTubeMaxP(r, shell_passes));
}

/**
 * LMTD correction for an arrangement; both-mixed crossflow is unsupported.
 * @customfunction CORRECTION_FACTOR
 * @param arrangement Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.
 * @param shell_passes Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.
 * @param p Temperature effectiveness of the named stream, dimensionless, finite in [0, 1].
 * @param r Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.
 * @returns LMTD correction factor, dimensionless.
 */
export function correction_factor(
  arrangement: number,
  shell_passes: number,
  p: number,
  r: number,
): number {
  return call(() => engine().f64.correctionFactor(arrangement, shell_passes, p, r));
}

/**
 * Log mean of two positive end temperature differences.
 * @customfunction LOG_MEAN_TEMPERATURE_DIFFERENCE
 * @param dt_a Temperature interval in one common unit, finite and positive.
 * @param dt_b Temperature interval in one common unit, finite and positive.
 * @returns Temperature interval in the input interval unit.
 */
export function log_mean_temperature_difference(dt_a: number, dt_b: number): number {
  return call(() => engine().f64.logMeanTemperatureDifference(dt_a, dt_b));
}

/**
 * Counterflow LMTD; both counterflow end differences must be finite and positive.
 * @customfunction COUNTERFLOW_LMTD
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_hot_out Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param t_cold_out Temperature in one common scale, finite.
 * @returns Temperature interval in the input scale.
 */
export function counterflow_lmtd(
  t_hot_in: number,
  t_hot_out: number,
  t_cold_in: number,
  t_cold_out: number,
): number {
  return call(() => engine().f64.counterflowLmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out));
}

/**
 * Parallel-flow LMTD; both parallel end differences must be finite and positive.
 * @customfunction PARALLEL_FLOW_LMTD
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_hot_out Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param t_cold_out Temperature in one common scale, finite.
 * @returns Temperature interval in the input scale.
 */
export function parallel_flow_lmtd(
  t_hot_in: number,
  t_hot_out: number,
  t_cold_in: number,
  t_cold_out: number,
): number {
  return call(() => engine().f64.parallelFlowLmtd(t_hot_in, t_hot_out, t_cold_in, t_cold_out));
}

/**
 * Temperature effectiveness and capacity ratio; denominators must be nonzero.
 * @customfunction P_AND_R
 * @param t_in Temperature in one common scale, finite.
 * @param t_out Temperature in one common scale, finite.
 * @param t_other_in Temperature in one common scale, finite.
 * @param t_other_out Temperature in one common scale, finite.
 * @returns One row: p, r; dimensionless with p in [0, 1] and r nonnegative.
 */
export function p_and_r(
  t_in: number,
  t_out: number,
  t_other_in: number,
  t_other_out: number,
): number[][] {
  return call(() => {
    const { p, r } = engine().f64.pAndR(t_in, t_out, t_other_in, t_other_out);
    return [[p, r]];
  });
}

/**
 * Corrected mean temperature difference; both-mixed crossflow is unsupported.
 * @customfunction MEAN_TEMPERATURE_DIFFERENCE
 * @param a Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.
 * @param shell_passes Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_hot_out Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param t_cold_out Temperature in one common scale, finite.
 * @returns Temperature interval in the input scale.
 */
export function mean_temperature_difference(
  a: number,
  shell_passes: number,
  t_hot_in: number,
  t_hot_out: number,
  t_cold_in: number,
  t_cold_out: number,
): number {
  return call(() =>
    engine().f64.meanTemperatureDifference(
      a,
      shell_passes,
      t_hot_in,
      t_hot_out,
      t_cold_in,
      t_cold_out,
    ),
  );
}

/**
 * Conductance from duty and end temperatures; both-mixed crossflow is unsupported.
 * @customfunction UA_FROM_TEMPERATURES
 * @param a Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.
 * @param shell_passes Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_hot_out Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param t_cold_out Temperature in one common scale, finite.
 * @param duty Heat rate, W, finite and nonnegative.
 * @returns Conductance, W/K for duty in W and temperature intervals in K.
 */
export function ua_from_temperatures(
  a: number,
  shell_passes: number,
  t_hot_in: number,
  t_hot_out: number,
  t_cold_in: number,
  t_cold_out: number,
  duty: number,
): number {
  return call(() =>
    engine().f64.uaFromTemperatures(
      a,
      shell_passes,
      t_hot_in,
      t_hot_out,
      t_cold_in,
      t_cold_out,
      duty,
    ),
  );
}
/**
 * Effectiveness of equal shells in counterflow series, each with even tube passes.
 * @customfunction SHELL_TUBE_EFFECTIVENESS
 * @param ntu UA/Cmin, dimensionless, finite and nonnegative.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @param shell_passes Shell count, dimensionless integer in [1, 4294967295].
 * @returns Effectiveness, dimensionless.
 */
export function shell_tube_effectiveness(ntu: number, cr: number, shell_passes: number): number {
  return call(() => engine().f64.shellTubeEffectiveness(ntu, cr, shell_passes));
}
/**
 * Total NTU of equal shells in counterflow series from their effectiveness.
 * @customfunction SHELL_TUBE_NTU
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit for NTU.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @param shell_passes Shell count, dimensionless integer in [1, 4294967295].
 * @returns Total UA/Cmin, dimensionless.
 */
export function shell_tube_ntu(effectiveness: number, cr: number, shell_passes: number): number {
  return call(() => engine().f64.shellTubeNtu(effectiveness, cr, shell_passes));
}
/**
 * Combined effectiveness of equal units in counterflow series.
 * @customfunction SERIES_COUNTERFLOW_EFFECTIVENESS
 * @param unit_effectiveness Unit effectiveness, dimensionless, finite in [0, 1].
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @param units Unit count, dimensionless integer in [1, 4294967295].
 * @returns Effectiveness, dimensionless.
 */
export function series_counterflow_effectiveness(
  unit_effectiveness: number,
  cr: number,
  units: number,
): number {
  return call(() => engine().f64.seriesCounterflowEffectiveness(unit_effectiveness, cr, units));
}
/**
 * Unit effectiveness from the combined effectiveness of counterflow series.
 * @customfunction SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS
 * @param effectiveness Combined effectiveness, dimensionless, finite in [0, 1].
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @param units Unit count, dimensionless integer in [1, 4294967295].
 * @returns Unit effectiveness, dimensionless.
 */
export function series_counterflow_unit_effectiveness(
  effectiveness: number,
  cr: number,
  units: number,
): number {
  return call(() => engine().f64.seriesCounterflowUnitEffectiveness(effectiveness, cr, units));
}
/**
 * Combined effectiveness of parallel-flow series; unit effectiveness below 1/(1+cr).
 * @customfunction SERIES_PARALLEL_EFFECTIVENESS
 * @param unit_effectiveness Unit effectiveness, dimensionless, finite in [0, 1].
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @param units Unit count, dimensionless integer in [1, 4294967295].
 * @returns Effectiveness, dimensionless.
 */
export function series_parallel_effectiveness(
  unit_effectiveness: number,
  cr: number,
  units: number,
): number {
  return call(() => engine().f64.seriesParallelEffectiveness(unit_effectiveness, cr, units));
}
/**
 * Unit effectiveness of parallel-flow series; combined effectiveness below 1/(1+cr).
 * @customfunction SERIES_PARALLEL_UNIT_EFFECTIVENESS
 * @param effectiveness Combined effectiveness, dimensionless, finite in [0, 1].
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @param units Unit count, dimensionless integer in [1, 4294967295].
 * @returns Unit effectiveness, dimensionless.
 */
export function series_parallel_unit_effectiveness(
  effectiveness: number,
  cr: number,
  units: number,
): number {
  return call(() => engine().f64.seriesParallelUnitEffectiveness(effectiveness, cr, units));
}
/**
 * Effectiveness of streams flowing in opposite directions.
 * @customfunction COUNTERFLOW_EFFECTIVENESS
 * @param ntu UA/Cmin, dimensionless, finite and nonnegative.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function counterflow_effectiveness(ntu: number, cr: number): number {
  return call(() => engine().f64.counterflowEffectiveness(ntu, cr));
}
/**
 * Effectiveness of streams flowing in the same direction.
 * @customfunction PARALLEL_FLOW_EFFECTIVENESS
 * @param ntu UA/Cmin, dimensionless, finite and nonnegative.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function parallel_flow_effectiveness(ntu: number, cr: number): number {
  return call(() => engine().f64.parallelFlowEffectiveness(ntu, cr));
}
/**
 * Effectiveness at zero capacity ratio, with one stream changing phase.
 * @customfunction PHASE_CHANGE_EFFECTIVENESS
 * @param ntu UA/Cmin, dimensionless, finite and nonnegative.
 * @returns Effectiveness, dimensionless.
 */
export function phase_change_effectiveness(ntu: number): number {
  return call(() => engine().f64.phaseChangeEffectiveness(ntu));
}
/**
 * Counterflow stream temperatures at an area fraction; hot inlet at least cold inlet.
 * @customfunction COUNTERFLOW_TEMPERATURES_AT
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param c_hot Hot capacity rate, W/K, finite and positive.
 * @param c_cold Cold capacity rate, W/K, finite and positive.
 * @param ua Conductance, W/K, finite and nonnegative.
 * @param z Area fraction from the hot inlet, dimensionless, finite in [0, 1].
 * @returns One row: hot, cold; temperatures in the input scale.
 */
export function counterflow_temperatures_at(
  t_hot_in: number,
  t_cold_in: number,
  c_hot: number,
  c_cold: number,
  ua: number,
  z: number,
): number[][] {
  return call(() => {
    const { hot, cold } = engine().f64.counterflowTemperaturesAt(
      t_hot_in,
      t_cold_in,
      c_hot,
      c_cold,
      ua,
      z,
    );
    return [[hot, cold]];
  });
}
/**
 * Parallel stream temperatures at an area fraction; hot inlet at least cold inlet.
 * @customfunction PARALLEL_FLOW_TEMPERATURES_AT
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param c_hot Hot capacity rate, W/K, finite and positive.
 * @param c_cold Cold capacity rate, W/K, finite and positive.
 * @param ua Conductance, W/K, finite and nonnegative.
 * @param z Area fraction from the hot inlet, dimensionless, finite in [0, 1].
 * @returns One row: hot, cold; temperatures in the input scale.
 */
export function parallel_flow_temperatures_at(
  t_hot_in: number,
  t_cold_in: number,
  c_hot: number,
  c_cold: number,
  ua: number,
  z: number,
): number[][] {
  return call(() => {
    const { hot, cold } = engine().f64.parallelFlowTemperaturesAt(
      t_hot_in,
      t_cold_in,
      c_hot,
      c_cold,
      ua,
      z,
    );
    return [[hot, cold]];
  });
}
/**
 * Effectiveness for the selected exchanger arrangement.
 * @customfunction EFFECTIVENESS
 * @param arrangement Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.
 * @param shell_passes Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.
 * @param ntu Total UA/Cmin, dimensionless, finite and nonnegative; unmixed crossflow at most 1e6.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns Effectiveness, dimensionless.
 */
export function effectiveness(
  arrangement: number,
  shell_passes: number,
  ntu: number,
  cr: number,
): number {
  return call(() => engine().f64.effectiveness(arrangement, shell_passes, ntu, cr));
}
/**
 * Duty and outlets for an arrangement; hot inlet at least cold inlet.
 * @customfunction RATE
 * @param arrangement Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.
 * @param shell_passes Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param c_hot Hot capacity rate, W/K, finite and positive.
 * @param c_cold Cold capacity rate, W/K, finite and positive.
 * @param ua Conductance, W/K, finite and nonnegative; unmixed UA/Cmin at most 1e6.
 * @returns One row: duty in W, t_hot_out, t_cold_out in the input temperature scale.
 */
export function rate(
  arrangement: number,
  shell_passes: number,
  t_hot_in: number,
  t_cold_in: number,
  c_hot: number,
  c_cold: number,
  ua: number,
): number[][] {
  return call(() => {
    const { duty, t_hot_out, t_cold_out } = engine().f64.rate(
      arrangement,
      shell_passes,
      t_hot_in,
      t_cold_in,
      c_hot,
      c_cold,
      ua,
    );
    return [[duty, t_hot_out, t_cold_out]];
  });
}
/**
 * NTU from effectiveness; both-mixed crossflow has no inverse.
 * @customfunction NTU
 * @param arrangement Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.
 * @param shell_passes Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.
 * @param effectiveness Effectiveness, dimensionless, finite in [0, 1]; below the attainable limit for NTU.
 * @param cr Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].
 * @returns UA/Cmin, dimensionless.
 */
export function ntu(
  arrangement: number,
  shell_passes: number,
  effectiveness: number,
  cr: number,
): number {
  return call(() => engine().f64.ntu(arrangement, shell_passes, effectiveness, cr));
}
/**
 * Size conductance; hot inlet at least cold inlet; both-mixed crossflow unsupported.
 * @customfunction SIZE_UA
 * @param arrangement Code: 0 counterflow, 1 parallel, 2 shell-tube, 3 unmixed, 4 Cmax mixed, 5 Cmin mixed, 6 both mixed.
 * @param shell_passes Shell count, dimensionless integer: 1..4294967295 for code 2, otherwise 0.
 * @param t_hot_in Temperature in one common scale, finite.
 * @param t_cold_in Temperature in one common scale, finite.
 * @param c_hot Hot capacity rate, W/K, finite and positive.
 * @param c_cold Cold capacity rate, W/K, finite and positive.
 * @param duty Heat rate, W, finite and nonnegative; must be attainable.
 * @returns Conductance, W/K; equal inlets require zero duty.
 */
export function size_ua(
  arrangement: number,
  shell_passes: number,
  t_hot_in: number,
  t_cold_in: number,
  c_hot: number,
  c_cold: number,
  duty: number,
): number {
  return call(() =>
    engine().f64.sizeUa(arrangement, shell_passes, t_hot_in, t_cold_in, c_hot, c_cold, duty),
  );
}

/**
 * LMTD correction factor F for crossflow with both streams mixed.
 * @customfunction CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR
 * @param p Temperature effectiveness of the named stream, dimensionless, finite in [0, 1].
 * @param r Capacity rate ratio of the named stream, dimensionless, finite and nonnegative.
 * @returns LMTD correction factor, dimensionless.
 */
export function crossflow_both_mixed_correction_factor(p: number, r: number): number {
  return call(() => engine().f64.crossflowBothMixedCorrectionFactor(p, r));
}

/**
 * Shell-side effectiveness P of a TEMA F shell.
 * @customfunction SHELL_F_P
 * @param ntu1 Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Effectiveness P, dimensionless.
 */
export function shell_f_p(ntu1: number, r: number): number {
  return call(() => engine().f64.shellFP(ntu1, r));
}

/**
 * Shell-side NTU of a TEMA F shell, from P.
 * @customfunction SHELL_F_NTU1
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Number of transfer units UA/Cs, dimensionless.
 */
export function shell_f_ntu1(p: number, r: number): number {
  return call(() => engine().f64.shellFNtu1(p, r));
}

/**
 * LMTD correction factor F of a TEMA F shell.
 * @customfunction SHELL_F_CORRECTION_FACTOR
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns LMTD correction factor, dimensionless.
 */
export function shell_f_correction_factor(p: number, r: number): number {
  return call(() => engine().f64.shellFCorrectionFactor(p, r));
}

/**
 * Shell-side effectiveness P of a TEMA J shell.
 * @customfunction SHELL_J_P
 * @param ntu1 Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Effectiveness P, dimensionless.
 */
export function shell_j_p(ntu1: number, r: number): number {
  return call(() => engine().f64.shellJP(ntu1, r));
}

/**
 * Shell-side NTU of a TEMA J shell, from P.
 * @customfunction SHELL_J_NTU1
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Number of transfer units UA/Cs, dimensionless.
 */
export function shell_j_ntu1(p: number, r: number): number {
  return call(() => engine().f64.shellJNtu1(p, r));
}

/**
 * LMTD correction factor F of a TEMA J shell.
 * @customfunction SHELL_J_CORRECTION_FACTOR
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns LMTD correction factor, dimensionless.
 */
export function shell_j_correction_factor(p: number, r: number): number {
  return call(() => engine().f64.shellJCorrectionFactor(p, r));
}

/**
 * Shell-side effectiveness P of a TEMA X shell.
 * @customfunction SHELL_X_P
 * @param ntu1 Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Effectiveness P, dimensionless.
 */
export function shell_x_p(ntu1: number, r: number): number {
  return call(() => engine().f64.shellXP(ntu1, r));
}

/**
 * Shell-side NTU of a TEMA X shell, from P.
 * @customfunction SHELL_X_NTU1
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Number of transfer units UA/Cs, dimensionless.
 */
export function shell_x_ntu1(p: number, r: number): number {
  return call(() => engine().f64.shellXNtu1(p, r));
}

/**
 * LMTD correction factor F of a TEMA X shell.
 * @customfunction SHELL_X_CORRECTION_FACTOR
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns LMTD correction factor, dimensionless.
 */
export function shell_x_correction_factor(p: number, r: number): number {
  return call(() => engine().f64.shellXCorrectionFactor(p, r));
}

/**
 * Shell-side effectiveness P of a TEMA J (two tube passes) shell.
 * @customfunction SHELL_J2_P
 * @param ntu1 Number of transfer units UA/Cs of the shell stream, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Effectiveness P, dimensionless.
 */
export function shell_j2_p(ntu1: number, r: number): number {
  return call(() => engine().f64.shellJ2P(ntu1, r));
}

/**
 * Shell-side NTU of a TEMA J (two tube passes) shell, from P.
 * @customfunction SHELL_J2_NTU1
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns Number of transfer units UA/Cs, dimensionless.
 */
export function shell_j2_ntu1(p: number, r: number): number {
  return call(() => engine().f64.shellJ2Ntu1(p, r));
}

/**
 * LMTD correction factor F of a TEMA J (two tube passes) shell.
 * @customfunction SHELL_J2_CORRECTION_FACTOR
 * @param p Shell-side temperature effectiveness P, dimensionless, finite and nonnegative.
 * @param r Capacity rate ratio Cs/Ct, dimensionless, finite and nonnegative.
 * @returns LMTD correction factor, dimensionless.
 */
export function shell_j2_correction_factor(p: number, r: number): number {
  return call(() => engine().f64.shellJ2CorrectionFactor(p, r));
}
