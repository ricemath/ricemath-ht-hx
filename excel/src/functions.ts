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
