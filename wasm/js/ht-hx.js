// JavaScript wrapper of the ht-hx WebAssembly module. ES module for Node 22 and browsers.
// It computes nothing: every number comes from the module. A function number is found by its name.

/** Status codes: the C kinds of the core and the status of a call that the module refuses. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NO_CONVERGENCE: 3,
  NULL_POINTER: 4,
  PANIC: 5,
  UNKNOWN_ERROR: 6,
  BAD_CALL: 100,
});

/** Error of a call: `status` is the C code, `code` the status name, `input` the detail field, `reason` the text. */
export class HtHxError extends Error {
  /**
   * @param {number} status C code of the error.
   * @param {string} code Name of the status.
   * @param {string} input Name of the argument in error (detail field).
   * @param {string} reason Text of the detail record.
   * @param {string} [name] Name of the function that failed.
   */
  constructor(status, code, input, reason, name = '') {
    super(`${name ? name + ': ' : ''}${code} (${status})${input ? ' at ' + input : ''}${reason ? ': ' + reason : ''}`);
    this.name = 'HtHxError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

/**
 * The member table: member name, function name, argument names, result field names (none: one number).
 * @type {ReadonlyArray<readonly [string, string, string, string]>}
 */
const TABLE = [
  ['crossflowCmaxMixedEffectiveness', 'crossflow_cmax_mixed_effectiveness', 'ntu cr', ''],
  ['crossflowCminMixedEffectiveness', 'crossflow_cmin_mixed_effectiveness', 'ntu cr', ''],
  ['crossflowBothMixedEffectiveness', 'crossflow_both_mixed_effectiveness', 'ntu cr', ''],
  ['crossflowCmaxMixedNtu', 'crossflow_cmax_mixed_ntu', 'effectiveness cr', ''],
  ['crossflowCminMixedNtu', 'crossflow_cmin_mixed_ntu', 'effectiveness cr', ''],
  ['crossflowBothMixedPeak', 'crossflow_both_mixed_peak', 'cr', 'ntu effectiveness'],
  ['crossflowBothMixedNtu', 'crossflow_both_mixed_ntu', 'effectiveness cr', ''],
  ['crossflowUnmixedEffectiveness', 'crossflow_unmixed_effectiveness', 'ntu cr', ''],
  ['crossflowUnmixedEffectivenessApprox', 'crossflow_unmixed_effectiveness_approx', 'ntu cr', ''],
  ['crossflowUnmixedNtu', 'crossflow_unmixed_ntu', 'effectiveness cr', ''],
  ['counterflowNtu', 'counterflow_ntu', 'effectiveness cr', ''],
  ['parallelFlowNtu', 'parallel_flow_ntu', 'effectiveness cr', ''],
  ['phaseChangeNtu', 'phase_change_ntu', 'effectiveness', ''],
  ['shellTubeCorrectionFactor', 'shell_tube_correction_factor', 'p r shell_passes', ''],
  ['shellTubeMaxP', 'shell_tube_max_p', 'r shell_passes', ''],
  ['correctionFactor', 'correction_factor', 'arrangement shell_passes p r', ''],
  ['logMeanTemperatureDifference', 'log_mean_temperature_difference', 'dt_a dt_b', ''],
  ['counterflowLmtd', 'counterflow_lmtd', 't_hot_in t_hot_out t_cold_in t_cold_out', ''],
  ['parallelFlowLmtd', 'parallel_flow_lmtd', 't_hot_in t_hot_out t_cold_in t_cold_out', ''],
  ['pAndR', 'p_and_r', 't_in t_out t_other_in t_other_out', 'p r'],
  ['meanTemperatureDifference', 'mean_temperature_difference', 'arrangement shell_passes t_hot_in t_hot_out t_cold_in t_cold_out', ''],
  ['uaFromTemperatures', 'ua_from_temperatures', 'arrangement shell_passes t_hot_in t_hot_out t_cold_in t_cold_out duty', ''],
  ['shellTubeEffectiveness', 'shell_tube_effectiveness', 'ntu cr shell_passes', ''],
  ['shellTubeNtu', 'shell_tube_ntu', 'effectiveness cr shell_passes', ''],
  ['seriesCounterflowEffectiveness', 'series_counterflow_effectiveness', 'unit_effectiveness cr units', ''],
  ['seriesCounterflowUnitEffectiveness', 'series_counterflow_unit_effectiveness', 'effectiveness cr units', ''],
  ['seriesParallelEffectiveness', 'series_parallel_effectiveness', 'unit_effectiveness cr units', ''],
  ['seriesParallelUnitEffectiveness', 'series_parallel_unit_effectiveness', 'effectiveness cr units', ''],
  ['counterflowEffectiveness', 'counterflow_effectiveness', 'ntu cr', ''],
  ['parallelFlowEffectiveness', 'parallel_flow_effectiveness', 'ntu cr', ''],
  ['phaseChangeEffectiveness', 'phase_change_effectiveness', 'ntu', ''],
  ['counterflowTemperaturesAt', 'counterflow_temperatures_at', 't_hot_in t_cold_in c_hot c_cold ua z', 'hot cold'],
  ['parallelFlowTemperaturesAt', 'parallel_flow_temperatures_at', 't_hot_in t_cold_in c_hot c_cold ua z', 'hot cold'],
  ['effectiveness', 'effectiveness', 'arrangement shell_passes ntu cr', ''],
  ['rate', 'rate', 'arrangement shell_passes t_hot_in t_cold_in c_hot c_cold ua', 'duty t_hot_out t_cold_out'],
  ['ntu', 'ntu', 'arrangement shell_passes effectiveness cr', ''],
  ['sizeUa', 'size_ua', 'arrangement shell_passes t_hot_in t_cold_in c_hot c_cold duty', ''],
];

const DECODER = new TextDecoder();

/**
 * Makes the precision object of one call export.
 * @param {WebAssembly.Exports} x The exports of the instance.
 * @param {string} callName Name of the call export.
 * @param {Map<string, number>} numbers Function number by name.
 */
function precision(x, callName, numbers) {
  const memory = /** @type {WebAssembly.Memory} */ (x.memory);
  const fn = (/** @type {string} */ n) => /** @type {Function} */ (x[n]);
  // A view is made after each export call: the memory can grow.
  const text = (/** @type {number} */ address) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = address;
    while (bytes[end] !== 0) end += 1;
    return DECODER.decode(bytes.subarray(address, end));
  };
  const fail = (/** @type {number} */ status, /** @type {string} */ name) => {
    const at = fn('rm_hx_wasm_error_ptr')();
    const raw = new Uint8Array(memory.buffer, at, 208);
    const cut = (/** @type {number} */ from, /** @type {number} */ to) => {
      const part = raw.subarray(from, to);
      const z = part.indexOf(0);
      return DECODER.decode(z < 0 ? part : part.subarray(0, z));
    };
    return new HtHxError(status, text(fn('rm_hx_wasm_status_name')(status)), cut(48, 80), cut(80, 208), name);
  };
  /**
   * Calls a function by name.
   * @param {string} name Function name.
   * @param {ArrayLike<number>} args The arguments, in call order.
   * @returns {number[]} The result values.
   */
  const raw = (name, args) => {
    const number = numbers.get(name);
    if (number === undefined) {
      throw new HtHxError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name', String(name));
    }
    const count = args.length;
    const at = fn('rm_hx_wasm_args')(count);
    if (at === 0 && count > 0) throw fail(STATUS.BAD_CALL, name);
    const view = new Float64Array(memory.buffer, at, count);
    for (let i = 0; i < count; i += 1) view[i] = Number(args[i]);
    const status = fn(callName)(number);
    if (status !== 0) throw fail(status, name);
    const out = new Float64Array(memory.buffer, fn('rm_hx_wasm_result_ptr')(), fn('rm_hx_wasm_result_len')());
    return Array.from(out);
  };
  /** @type {Record<string, any>} */
  const api = { call: (/** @type {string} */ name, /** @type {ArrayLike<number>} */ args) => shape(name, raw(name, args)) };
  for (const [member, name] of TABLE) {
    api[member] = (/** @type {number[]} */ ...args) => api.call(name, args);
  }
  return Object.freeze(api);
}

/** Maps result values to a number or to a frozen object with the field names of the result struct. */
function shape(/** @type {string} */ name, /** @type {number[]} */ values) {
  const row = TABLE.find((r) => r[1] === name);
  const fields = row && row[3] ? row[3].split(' ') : null;
  if (!fields) return values[0];
  return Object.freeze(Object.fromEntries(fields.map((f, i) => [f, values[i]])));
}

/** File name of the module that the npm package holds next to this file. */
const WASM_FILE = 'ht-hx.wasm';

/**
 * Reads the packaged module: with node:fs/promises for a file URL (Node), with fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packaged() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // Names in variables: the wrapper does not depend on the Node type declarations.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const fs = await import(fsName);
    const nodeUrl = await import(urlName);
    return fs.readFile(nodeUrl.fileURLToPath(url));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Loads the module. With no argument it loads the ht-hx.wasm file next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source] The module bytes or a compiled module.
 * @returns {Promise<{version: string, exports: WebAssembly.Exports, functionNames: string[], f64: any, f32: any}>}
 */
export async function load(source) {
  const made = await WebAssembly.instantiate(/** @type {any} */ (source ?? (await packaged())), {});
  const instance = made instanceof WebAssembly.Instance ? made : made.instance;
  const x = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (x.memory);
  const text = (/** @type {number} */ address) => {
    const bytes = new Uint8Array(memory.buffer);
    let end = address;
    while (bytes[end] !== 0) end += 1;
    return DECODER.decode(bytes.subarray(address, end));
  };
  const count = /** @type {Function} */ (x.rm_hx_wasm_function_count)();
  /** @type {string[]} */
  const functionNames = [];
  const numbers = new Map();
  for (let i = 0; i < count; i += 1) {
    const name = text(/** @type {Function} */ (x.rm_hx_wasm_function_name)(i));
    functionNames.push(name);
    numbers.set(name, i);
  }
  return {
    version: text(/** @type {Function} */ (x.rm_hx_wasm_version)()),
    exports: x,
    functionNames,
    f64: precision(x, 'rm_hx_wasm_call', numbers),
    f32: precision(x, 'rm_hx_wasm_call_f32', numbers),
  };
}
