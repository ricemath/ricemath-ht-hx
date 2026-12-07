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

/** One member per function; an arrangement is a code 0 to 6, shell passes and units are whole numbers. */
export interface Functions {
  crossflowCmaxMixedEffectiveness(ntu: number, cr: number): number;
  crossflowCminMixedEffectiveness(ntu: number, cr: number): number;
  crossflowBothMixedEffectiveness(ntu: number, cr: number): number;
  crossflowCmaxMixedNtu(effectiveness: number, cr: number): number;
  crossflowCminMixedNtu(effectiveness: number, cr: number): number;
  crossflowBothMixedPeak(cr: number): Peak;
  crossflowBothMixedNtu(effectiveness: number, cr: number): number;
  crossflowUnmixedEffectiveness(ntu: number, cr: number): number;
  crossflowUnmixedEffectivenessApprox(ntu: number, cr: number): number;
  crossflowUnmixedNtu(effectiveness: number, cr: number): number;
  counterflowNtu(effectiveness: number, cr: number): number;
  parallelFlowNtu(effectiveness: number, cr: number): number;
  phaseChangeNtu(effectiveness: number): number;
  shellTubeCorrectionFactor(p: number, r: number, shell_passes: number): number;
  shellTubeMaxP(r: number, shell_passes: number): number;
  correctionFactor(arrangement: number, shell_passes: number, p: number, r: number): number;
  logMeanTemperatureDifference(dt_a: number, dt_b: number): number;
  counterflowLmtd(t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number): number;
  parallelFlowLmtd(t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number): number;
  pAndR(t_in: number, t_out: number, t_other_in: number, t_other_out: number): PR;
  meanTemperatureDifference(arrangement: number, shell_passes: number, t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number): number;
  uaFromTemperatures(arrangement: number, shell_passes: number, t_hot_in: number, t_hot_out: number, t_cold_in: number, t_cold_out: number, duty: number): number;
  shellTubeEffectiveness(ntu: number, cr: number, shell_passes: number): number;
  shellTubeNtu(effectiveness: number, cr: number, shell_passes: number): number;
  seriesCounterflowEffectiveness(unit_effectiveness: number, cr: number, units: number): number;
  seriesCounterflowUnitEffectiveness(effectiveness: number, cr: number, units: number): number;
  seriesParallelEffectiveness(unit_effectiveness: number, cr: number, units: number): number;
  seriesParallelUnitEffectiveness(effectiveness: number, cr: number, units: number): number;
  counterflowEffectiveness(ntu: number, cr: number): number;
  parallelFlowEffectiveness(ntu: number, cr: number): number;
  phaseChangeEffectiveness(ntu: number): number;
  counterflowTemperaturesAt(t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, ua: number, z: number): Temperatures;
  parallelFlowTemperaturesAt(t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, ua: number, z: number): Temperatures;
  effectiveness(arrangement: number, shell_passes: number, ntu: number, cr: number): number;
  rate(arrangement: number, shell_passes: number, t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, ua: number): Rating;
  ntu(arrangement: number, shell_passes: number, effectiveness: number, cr: number): number;
  sizeUa(arrangement: number, shell_passes: number, t_hot_in: number, t_cold_in: number, c_hot: number, c_cold: number, duty: number): number;
}

/** The functions of one precision. */
export interface Precision extends Functions {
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
