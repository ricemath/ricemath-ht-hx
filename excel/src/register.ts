import { load } from "../../wasm/js/ht-hx.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as uncertain from "./functions_u.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: number[]) => number | number[][] | unknown[][]): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const associations = {
  CROSSFLOW_CMAX_MIXED_EFFECTIVENESS: functions.crossflow_cmax_mixed_effectiveness,
  CROSSFLOW_CMIN_MIXED_EFFECTIVENESS: functions.crossflow_cmin_mixed_effectiveness,
  CROSSFLOW_BOTH_MIXED_EFFECTIVENESS: functions.crossflow_both_mixed_effectiveness,
  CROSSFLOW_CMAX_MIXED_NTU: functions.crossflow_cmax_mixed_ntu,
  CROSSFLOW_CMIN_MIXED_NTU: functions.crossflow_cmin_mixed_ntu,
  CROSSFLOW_BOTH_MIXED_PEAK: functions.crossflow_both_mixed_peak,
  CROSSFLOW_BOTH_MIXED_NTU: functions.crossflow_both_mixed_ntu,
  CROSSFLOW_UNMIXED_EFFECTIVENESS: functions.crossflow_unmixed_effectiveness,
  CROSSFLOW_UNMIXED_EFFECTIVENESS_APPROX: functions.crossflow_unmixed_effectiveness_approx,
  CROSSFLOW_UNMIXED_NTU: functions.crossflow_unmixed_ntu,
  COUNTERFLOW_NTU: functions.counterflow_ntu,
  PARALLEL_FLOW_NTU: functions.parallel_flow_ntu,
  PHASE_CHANGE_NTU: functions.phase_change_ntu,
  SHELL_TUBE_CORRECTION_FACTOR: functions.shell_tube_correction_factor,
  SHELL_TUBE_MAX_P: functions.shell_tube_max_p,
  CORRECTION_FACTOR: functions.correction_factor,
  LOG_MEAN_TEMPERATURE_DIFFERENCE: functions.log_mean_temperature_difference,
  COUNTERFLOW_LMTD: functions.counterflow_lmtd,
  PARALLEL_FLOW_LMTD: functions.parallel_flow_lmtd,
  P_AND_R: functions.p_and_r,
  MEAN_TEMPERATURE_DIFFERENCE: functions.mean_temperature_difference,
  UA_FROM_TEMPERATURES: functions.ua_from_temperatures,
  SHELL_TUBE_EFFECTIVENESS: functions.shell_tube_effectiveness,
  SHELL_TUBE_NTU: functions.shell_tube_ntu,
  SERIES_COUNTERFLOW_EFFECTIVENESS: functions.series_counterflow_effectiveness,
  SERIES_COUNTERFLOW_UNIT_EFFECTIVENESS: functions.series_counterflow_unit_effectiveness,
  SERIES_PARALLEL_EFFECTIVENESS: functions.series_parallel_effectiveness,
  SERIES_PARALLEL_UNIT_EFFECTIVENESS: functions.series_parallel_unit_effectiveness,
  COUNTERFLOW_EFFECTIVENESS: functions.counterflow_effectiveness,
  PARALLEL_FLOW_EFFECTIVENESS: functions.parallel_flow_effectiveness,
  PHASE_CHANGE_EFFECTIVENESS: functions.phase_change_effectiveness,
  COUNTERFLOW_TEMPERATURES_AT: functions.counterflow_temperatures_at,
  PARALLEL_FLOW_TEMPERATURES_AT: functions.parallel_flow_temperatures_at,
  EFFECTIVENESS: functions.effectiveness,
  RATE: functions.rate,
  NTU: functions.ntu,
  SIZE_UA: functions.size_ua,
  CROSSFLOW_BOTH_MIXED_CORRECTION_FACTOR: functions.crossflow_both_mixed_correction_factor,
  SHELL_F_P: functions.shell_f_p,
  SHELL_F_NTU1: functions.shell_f_ntu1,
  SHELL_F_CORRECTION_FACTOR: functions.shell_f_correction_factor,
  SHELL_J_P: functions.shell_j_p,
  SHELL_J_NTU1: functions.shell_j_ntu1,
  SHELL_J_CORRECTION_FACTOR: functions.shell_j_correction_factor,
  SHELL_X_P: functions.shell_x_p,
  SHELL_X_NTU1: functions.shell_x_ntu1,
  SHELL_X_CORRECTION_FACTOR: functions.shell_x_correction_factor,
  SHELL_J2_P: functions.shell_j2_p,
  SHELL_J2_NTU1: functions.shell_j2_ntu1,
  SHELL_J2_CORRECTION_FACTOR: functions.shell_j2_correction_factor,
};
/** The `_U` form of each function: the id is the name of the function in capitals. */
export const uncertainAssociations: Record<string, (...args: number[]) => unknown[][]> =
  Object.fromEntries(Object.entries(uncertain).map(([name, fn]) => [name.toUpperCase(), fn]));
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_ht_hx_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Wasm fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(associations)) CustomFunctions.associate(id, fn);
  for (const [id, fn] of Object.entries(uncertainAssociations)) CustomFunctions.associate(id, fn);
});
