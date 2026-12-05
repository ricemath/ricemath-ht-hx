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
