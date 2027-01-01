import type { Exact, Fraction, NumberForms } from './number-forms.js';
export type { Exact, Fraction };

/** Status codes: the C kinds of the core and the status of a refused call. */
export const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NO_CONVERGENCE: 3;
  NULL_POINTER: 4;
  PANIC: 5;
  UNKNOWN_ERROR: 6;
  BAD_CALL: 100;
}>;

/** Error of a call. */
export class HtHxError extends Error {
  constructor(status: number, code: string, input: string, reason: string, name?: string);
  /** C code of the error. */
  status: number;
  /** Name of the status. */
  code: string;
  /** Name of the argument in error (detail field). */
  input: string;
  /** Text of the detail record. */
  reason: string;
}

/** Result of `crossflowBothMixedPeak`. */
export type Peak = Readonly<{ ntu: number; effectiveness: number }>;
/** Result of `pAndR`. */
export type PR = Readonly<{ p: number; r: number }>;
/** Result of the `temperaturesAt` functions. */
export type Temperatures = Readonly<{ hot: number; cold: number }>;
/** Result of `rate`. */
export type Rating = Readonly<{ duty: number; t_hot_out: number; t_cold_out: number }>;

/** An uncertain argument: a value and its standard deviation (zero for an exact value). */
export type Uncertain = Readonly<{ value: number; stdDev: number }>;
/** An argument of an uncertain call: a plain number or an `Uncertain` record. */
export type Input = number | Uncertain;
/** Options of an uncertain call: the correlation matrix of the real inputs, in argument order (default: independent). */
export type Options = Readonly<{ correlation?: ReadonlyArray<ReadonlyArray<number>> }>;
/** A note of an uncertain result: the input is within 2 standard deviations of its range limit. */
export type Warning = Readonly<{ kind: 'near_limit'; input: string }>;
/** One output of an uncertain call, with the gradient over the real inputs in argument order. */
export type UncertainResult = Readonly<{ value: number; stdDev: number; gradient: readonly number[]; warnings: readonly Warning[] }>;
/** Fields shared by the results with several outputs. `unavailable` maps an output name to the reason it is null. */
export type Several = Readonly<{ unavailable: Readonly<Record<string, string>>; warnings: readonly Warning[] }>;
/** Result of `crossflowBothMixedPeak` with uncertain input. */
export type UncertainPeak = Several & Readonly<{ ntu: UncertainResult | null; effectiveness: UncertainResult | null }>;
/** Result of `pAndR` with uncertain input. */
export type UncertainPR = Several & Readonly<{ p: UncertainResult | null; r: UncertainResult | null }>;
/** Result of the `temperaturesAt` functions with uncertain input. */
export type UncertainTemperatures = Several & Readonly<{ hot: UncertainResult | null; cold: UncertainResult | null }>;
/** Result of `rate` with uncertain input. */
export type UncertainRating = Several & Readonly<{ duty: UncertainResult | null; t_hot_out: UncertainResult | null; t_cold_out: UncertainResult | null }>;

/** One member per function; an arrangement is a code 0 to 6, shell passes and units are whole numbers. */
export interface Functions {
  crossflowCmaxMixedEffectiveness(ntu: number, cr: number): number;
  crossflowCmaxMixedEffectiveness(ntu: Input, cr: Input, options?: Options): UncertainResult;
  crossflowCminMixedEffectiveness(ntu: number, cr: number): number;
  crossflowCminMixedEffectiveness(ntu: Input, cr: Input, options?: Options): UncertainResult;
  crossflowBothMixedEffectiveness(ntu: number, cr: number): number;
  crossflowBothMixedEffectiveness(ntu: Input, cr: Input, options?: Options): UncertainResult;
  crossflowCmaxMixedNtu(effectiveness: number, cr: number): number;
  crossflowCmaxMixedNtu(effectiveness: Input, cr: Input, options?: Options): UncertainResult;
  crossflowCminMixedNtu(effectiveness: number, cr: number): number;
  crossflowCminMixedNtu(effectiveness: Input, cr: Input, options?: Options): UncertainResult;
  crossflowBothMixedPeak(cr: number): Peak;
  crossflowBothMixedPeak(cr: Input, options?: Options): UncertainPeak;
  crossflowBothMixedNtu(effectiveness: number, cr: number): number;
  crossflowBothMixedNtu(effectiveness: Input, cr: Input, options?: Options): UncertainResult;
  crossflowUnmixedEffectiveness(ntu: number, cr: number): number;
  crossflowUnmixedEffectiveness(ntu: Input, cr: Input, options?: Options): UncertainResult;
  crossflowUnmixedEffectivenessApprox(ntu: number, cr: number): number;
  crossflowUnmixedEffectivenessApprox(ntu: Input, cr: Input, options?: Options): UncertainResult;
  crossflowUnmixedNtu(effectiveness: number, cr: number): number;
  crossflowUnmixedNtu(effectiveness: Input, cr: Input, options?: Options): UncertainResult;
  counterflowNtu(effectiveness: number, cr: number): number;
  counterflowNtu(effectiveness: Input, cr: Input, options?: Options): UncertainResult;
  parallelFlowNtu(effectiveness: number, cr: number): number;
  parallelFlowNtu(effectiveness: Input, cr: Input, options?: Options): UncertainResult;
  phaseChangeNtu(effectiveness: number): number;
  phaseChangeNtu(effectiveness: Input, options?: Options): UncertainResult;
  shellTubeCorrectionFactor(p: number, r: number, shell_passes: number): number;
  shellTubeCorrectionFactor(p: Input, r: Input, shell_passes: number, options?: Options): UncertainResult;
  shellTubeMaxP(r: number, shell_passes: number): number;
  shellTubeMaxP(r: Input, shell_passes: number, options?: Options): UncertainResult;
  correctionFactor(arrangement: number, shell_passes: number, p: number, r: number): number;
  correctionFactor(arrangement: number, shell_passes: number, p: Input, r: Input, options?: Options): UncertainResult;
  logMeanTemperatureDifference(dt_a: number, dt_b: number): number;
  logMeanTemperatureDifference(dt_a: Input, dt_b: Input, options?: Options): UncertainResult;
  counterflowLmtd(t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number): number;
  counterflowLmtd(t_hot_in: Input, t_hot_out: Input, t_cold_in: Input, t_cold_out: Input, options?: Options): UncertainResult;
  parallelFlowLmtd(t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number): number;
  parallelFlowLmtd(t_hot_in: Input, t_hot_out: Input, t_cold_in: Input, t_cold_out: Input, options?: Options): UncertainResult;
  pAndR(t_in: number, t_out: number, t_other_in: number, t_other_out: number): PR;
  pAndR(t_in: Input, t_out: Input, t_other_in: Input, t_other_out: Input, options?: Options): UncertainPR;
  meanTemperatureDifference(arrangement: number, shell_passes: number, t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number): number;
  meanTemperatureDifference(arrangement: number, shell_passes: number, t_hot_in: Input, t_hot_out: Input, t_cold_in: Input, t_cold_out: Input, options?: Options): UncertainResult;
  uaFromTemperatures(arrangement: number, shell_passes: number, t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number, duty: number): number;
  uaFromTemperatures(arrangement: number, shell_passes: number, t_hot_in: Input, t_hot_out: Input, t_cold_in: Input, t_cold_out: Input, duty: Input, options?: Options): UncertainResult;
  shellTubeEffectiveness(ntu: number, cr: number, shell_passes: number): number;
  shellTubeEffectiveness(ntu: Input, cr: Input, shell_passes: number, options?: Options): UncertainResult;
  shellTubeNtu(effectiveness: number, cr: number, shell_passes: number): number;
  shellTubeNtu(effectiveness: Input, cr: Input, shell_passes: number, options?: Options): UncertainResult;
  seriesCounterflowEffectiveness(unit_effectiveness: number, cr: number, units: number): number;
  seriesCounterflowEffectiveness(unit_effectiveness: Input, cr: Input, units: number, options?: Options): UncertainResult;
  seriesCounterflowUnitEffectiveness(effectiveness: number, cr: number, units: number): number;
  seriesCounterflowUnitEffectiveness(effectiveness: Input, cr: Input, units: number, options?: Options): UncertainResult;
  seriesParallelEffectiveness(unit_effectiveness: number, cr: number, units: number): number;
  seriesParallelEffectiveness(unit_effectiveness: Input, cr: Input, units: number, options?: Options): UncertainResult;
  seriesParallelUnitEffectiveness(effectiveness: number, cr: number, units: number): number;
  seriesParallelUnitEffectiveness(effectiveness: Input, cr: Input, units: number, options?: Options): UncertainResult;
  counterflowEffectiveness(ntu: number, cr: number): number;
  counterflowEffectiveness(ntu: Input, cr: Input, options?: Options): UncertainResult;
  parallelFlowEffectiveness(ntu: number, cr: number): number;
  parallelFlowEffectiveness(ntu: Input, cr: Input, options?: Options): UncertainResult;
  phaseChangeEffectiveness(ntu: number): number;
  phaseChangeEffectiveness(ntu: Input, options?: Options): UncertainResult;
  counterflowTemperaturesAt(t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, ua: number, z: number): Temperatures;
  counterflowTemperaturesAt(t_hot_in: Input, t_cold_in: Input, c_hot: Input, c_cold: Input, ua: Input, z: Input, options?: Options): UncertainTemperatures;
  parallelFlowTemperaturesAt(t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, ua: number, z: number): Temperatures;
  parallelFlowTemperaturesAt(t_hot_in: Input, t_cold_in: Input, c_hot: Input, c_cold: Input, ua: Input, z: Input, options?: Options): UncertainTemperatures;
  effectiveness(arrangement: number, shell_passes: number, ntu: number, cr: number): number;
  effectiveness(arrangement: number, shell_passes: number, ntu: Input, cr: Input, options?: Options): UncertainResult;
  rate(arrangement: number, shell_passes: number, t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, ua: number): Rating;
  rate(arrangement: number, shell_passes: number, t_hot_in: Input, t_cold_in: Input, c_hot: Input, c_cold: Input, ua: Input, options?: Options): UncertainRating;
  ntu(arrangement: number, shell_passes: number, effectiveness: number, cr: number): number;
  ntu(arrangement: number, shell_passes: number, effectiveness: Input, cr: Input, options?: Options): UncertainResult;
  sizeUa(arrangement: number, shell_passes: number, t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, duty: number): number;
  sizeUa(arrangement: number, shell_passes: number, t_hot_in: Input, t_cold_in: Input, c_hot: Input, c_cold: Input, duty: Input, options?: Options): UncertainResult;
  crossflowBothMixedCorrectionFactor(p: number, r: number): number;
  crossflowBothMixedCorrectionFactor(p: Input, r: Input, options?: Options): UncertainResult;
  shellFP(ntu1: number, r: number): number;
  shellFP(ntu1: Input, r: Input, options?: Options): UncertainResult;
  shellFNtu1(p: number, r: number): number;
  shellFNtu1(p: Input, r: Input, options?: Options): UncertainResult;
  shellFCorrectionFactor(p: number, r: number): number;
  shellFCorrectionFactor(p: Input, r: Input, options?: Options): UncertainResult;
  shellJP(ntu1: number, r: number): number;
  shellJP(ntu1: Input, r: Input, options?: Options): UncertainResult;
  shellJNtu1(p: number, r: number): number;
  shellJNtu1(p: Input, r: Input, options?: Options): UncertainResult;
  shellJCorrectionFactor(p: number, r: number): number;
  shellJCorrectionFactor(p: Input, r: Input, options?: Options): UncertainResult;
  shellXP(ntu1: number, r: number): number;
  shellXP(ntu1: Input, r: Input, options?: Options): UncertainResult;
  shellXNtu1(p: number, r: number): number;
  shellXNtu1(p: Input, r: Input, options?: Options): UncertainResult;
  shellXCorrectionFactor(p: number, r: number): number;
  shellXCorrectionFactor(p: Input, r: Input, options?: Options): UncertainResult;
  shellJ2P(ntu1: number, r: number): number;
  shellJ2P(ntu1: Input, r: Input, options?: Options): UncertainResult;
  shellJ2Ntu1(p: number, r: number): number;
  shellJ2Ntu1(p: Input, r: Input, options?: Options): UncertainResult;
  shellJ2CorrectionFactor(p: number, r: number): number;
  shellJ2CorrectionFactor(p: Input, r: Input, options?: Options): UncertainResult;
}

/** The functions of one precision. */
export interface Precision extends Functions, NumberForms {
  /** Calls a function by its name; an unknown name throws status 100 and makes no call. */
  call(name: string, args: ArrayLike<number>): number | Peak | PR | Temperatures | Rating;
}

/** The loaded module. */
export interface Module {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: string[];
  f64: Precision;
  f32: Precision;
}

/**
 * Loads the module from bytes or from a compiled module. With no argument it loads the ht-hx.wasm file of the
 * package (next to ht-hx.js): readFile in Node, fetch in a browser.
 */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Module>;
