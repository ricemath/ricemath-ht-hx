// JavaScript wrapper of the ht-hx WebAssembly module. ES module for Node 22 and browsers.
// It computes nothing: every number comes from the module. A function number is found by its name.

import { F32_FORMS, RATIO_FORMS } from './number-forms.js';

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
  ['crossflowBothMixedCorrectionFactor', 'crossflow_both_mixed_correction_factor', 'p r', ''],
  ['shellFP', 'shell_f_p', 'ntu1 r', ''],
  ['shellFNtu1', 'shell_f_ntu1', 'p r', ''],
  ['shellFCorrectionFactor', 'shell_f_correction_factor', 'p r', ''],
  ['shellJP', 'shell_j_p', 'ntu1 r', ''],
  ['shellJNtu1', 'shell_j_ntu1', 'p r', ''],
  ['shellJCorrectionFactor', 'shell_j_correction_factor', 'p r', ''],
  ['shellXP', 'shell_x_p', 'ntu1 r', ''],
  ['shellXNtu1', 'shell_x_ntu1', 'p r', ''],
  ['shellXCorrectionFactor', 'shell_x_correction_factor', 'p r', ''],
  ['shellJ2P', 'shell_j2_p', 'ntu1 r', ''],
  ['shellJ2Ntu1', 'shell_j2_ntu1', 'p r', ''],
  ['shellJ2CorrectionFactor', 'shell_j2_correction_factor', 'p r', ''],
];

const DECODER = new TextDecoder();
const I64_MIN = -(2n ** 63n);
const I64_MAX = 2n ** 63n - 1n;

/**
 * Reads one real argument of a ratio form as two 64-bit parts.
 * @param {any} a A bigint or a `{ num, den }` with bigint parts.
 * @param {string} input Argument name.
 * @param {string} name Function name.
 * @returns {[bigint, bigint]} Numerator and denominator.
 */
function ratioParts(a, input, name) {
  const bad = (/** @type {string} */ reason) => new HtHxError(STATUS.INVALID_INPUT, 'invalid_input', input, reason, name);
  const parts = typeof a === 'bigint' ? [a, 1n] : isObject(a) ? [a.num, a.den] : [];
  if (parts.length !== 2 || typeof parts[0] !== 'bigint' || typeof parts[1] !== 'bigint') {
    throw bad('a ratio argument must be a bigint or { num, den } with bigint parts');
  }
  for (const part of parts) {
    if (part < I64_MIN || part > I64_MAX) throw bad('a bigint must be in the range of a 64-bit integer');
  }
  return /** @type {[bigint, bigint]} */ (parts);
}

/**
 * Makes the precision object of one call export.
 * @param {WebAssembly.Exports} x The exports of the instance.
 * @param {string} callName Name of the call export.
 * @param {string} callUName Name of the propagation call export.
 * @param {Map<string, number>} numbers Function number by name.
 */
function precision(x, callName, numbers, callUName) {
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
  const raw = (name, args, callExport = callName) => {
    const number = numbers.get(name);
    if (number === undefined) {
      throw new HtHxError(STATUS.BAD_CALL, 'bad_call', '', 'unknown function name', String(name));
    }
    const count = args.length;
    const at = fn('rm_hx_wasm_args')(count);
    if (at === 0 && count > 0) throw fail(STATUS.BAD_CALL, name);
    const view = new Float64Array(memory.buffer, at, count);
    for (let i = 0; i < count; i += 1) view[i] = Number(args[i]);
    const status = fn(callExport)(number);
    if (status !== 0) throw fail(status, name);
    const out = new Float64Array(memory.buffer, fn('rm_hx_wasm_result_ptr')(), fn('rm_hx_wasm_result_len')());
    return Array.from(out);
  };
  /** @type {Record<string, any>} */
  const api = { call: (/** @type {string} */ name, /** @type {ArrayLike<number>} */ args) => shape(name, raw(name, args)) };
  /**
   * Runs the propagation call of a function: `packed` is the argument list of the module.
   * @param {string} name Function name.
   * @param {number[]} packed Flag, whole numbers, values, std_devs, correlation.
   * @returns {number[]} The result values.
   */
  const rawU = (name, packed) => {
    const count = packed.length;
    const at = fn('rm_hx_wasm_args')(count);
    if (at === 0 && count > 0) throw fail(STATUS.BAD_CALL, name);
    new Float64Array(memory.buffer, at, count).set(packed);
    const status = fn(callUName)(numbers.get(name));
    if (status !== 0) throw fail(status, name);
    return Array.from(new Float64Array(memory.buffer, fn('rm_hx_wasm_result_ptr')(), fn('rm_hx_wasm_result_len')()));
  };
  for (const row of TABLE) {
    const [member, name] = row;
    api[member] = (/** @type {any[]} */ ...args) => {
      // The plain path first: a record is looked for only when an argument is not a number.
      if (!args.some(isObject)) return api.call(name, args);
      return uncertainCall(row, args, rawU);
    };
  }
  // The f32 and ratio forms come from the generated tables.
  for (const [member, name, argText] of F32_FORMS) {
    const names = argText.split(' ');
    api[member] = (/** @type {number[]} */ ...args) => {
      const rounded = args.map((a, i) => (WHOLE.has(names[i]) ? a : Math.fround(Number(a))));
      return shape(name, raw(name, rounded, 'rm_hx_wasm_call_f32').map(Math.fround));
    };
  }
  for (const [member, name, argText, kind] of RATIO_FORMS) {
    const names = argText.split(' ');
    api[member] = (/** @type {any[]} */ ...args) => {
      if (args.length !== names.length) throw new HtHxError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count', name);
      /** @type {bigint[]} */ const packed = [];
      names.forEach((n, i) => {
        if (WHOLE.has(n)) packed.push(BigInt(Number.isSafeInteger(args[i]) ? args[i] : -1));
        else packed.push(...ratioParts(args[i], n, name));
      });
      const at = fn('rm_hx_wasm_args_i64')(packed.length);
      if (at === 0 && packed.length > 0) throw fail(STATUS.BAD_CALL, name);
      new BigInt64Array(memory.buffer, at, packed.length).set(packed);
      const status = fn('rm_hx_wasm_call_ratio')(numbers.get(name));
      if (status !== 0) throw fail(status, name);
      if (kind === 'exact') {
        const [num, den] = new BigInt64Array(memory.buffer, fn('rm_hx_wasm_exact_ptr')(), 2);
        return Object.freeze({ num, den });
      }
      return shape(name, Array.from(new Float64Array(memory.buffer, fn('rm_hx_wasm_result_ptr')(), fn('rm_hx_wasm_result_len')())));
    };
  }
  return Object.freeze(api);
}

/** Names of the whole-number arguments: they are exact and cannot carry an uncertainty. */
const WHOLE = new Set(['arrangement', 'shell_passes', 'units']);

/** True for a non-null object. */
function isObject(/** @type {unknown} */ x) {
  return typeof x === 'object' && x !== null;
}

/** True for an `{ value, stdDev }` record. */
function isRecord(/** @type {any} */ x) {
  return isObject(x) && 'value' in x && 'stdDev' in x;
}

/** True for an object of the RiceMath uncertain library (it is not a record of this module). */
function isLibraryUncertain(/** @type {any} */ x) {
  return isObject(x) && !isRecord(x) && (x.constructor?.name === 'Uncertain' || 'std_dev' in x || 'stddev' in x);
}

/**
 * Runs a call with uncertain arguments.
 * @param {readonly string[]} row The table row of the function.
 * @param {any[]} given The arguments, with an optional last `{ correlation }` object.
 * @param {(name: string, packed: number[]) => number[]} rawU The module call.
 */
function uncertainCall(row, given, rawU) {
  const [member, name, argText, fieldText] = row;
  const names = argText.split(' ');
  const args = [...given];
  /** @type {number[][] | null} */
  let correlation = null;
  const last = args[args.length - 1];
  if (args.length === names.length + 1 && isObject(last) && !isRecord(last) && 'correlation' in last) {
    correlation = /** @type {number[][] | null} */ (last.correlation);
    args.pop();
  }
  if (args.length !== names.length) {
    throw new HtHxError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count', name);
  }
  /** @type {number[]} */ const whole = [];
  /** @type {number[]} */ const values = [];
  /** @type {number[]} */ const stds = [];
  /** @type {string[]} */ const reals = [];
  names.forEach((n, i) => {
    const a = args[i];
    if (WHOLE.has(n)) {
      if (isObject(a)) throw new HtHxError(STATUS.BAD_CALL, 'bad_call', n, 'a whole-number argument is exact and cannot carry std_dev', name);
      whole.push(Number(a));
      return;
    }
    reals.push(n);
    if (isLibraryUncertain(a)) {
      throw new HtHxError(STATUS.BAD_CALL, 'bad_call', n, 'an Uncertain object of the RiceMath uncertain library is not accepted: pass { value, stdDev }', name);
    }
    if (isObject(a) && !isRecord(a)) {
      throw new HtHxError(STATUS.BAD_CALL, 'bad_call', n, 'an argument must be a number or { value, stdDev }', name);
    }
    values.push(Number(isRecord(a) ? a.value : a));
    stds.push(isRecord(a) ? Number(a.stdDev) : 0);
  });
  const n = reals.length;
  /** @type {number[]} */ let flat = [];
  if (correlation !== null) {
    const ok = Array.isArray(correlation) && correlation.length === n && correlation.every((r) => Array.isArray(r) && r.length === n);
    if (!ok) throw new HtHxError(STATUS.INVALID_INPUT, 'invalid_input', 'correlation', `correlation must be a ${n} by ${n} matrix of the real inputs`, name);
    flat = correlation.flat().map(Number);
  }
  const out = rawU(name, [correlation === null ? 0 : 1, ...whole, ...values, ...stds, ...flat]);
  const fields = fieldText ? fieldText.split(' ') : ['value'];
  const m = fields.length;
  /** @type {Record<string, string>} */ const unavailable = {};
  /** @type {{kind: string, input: string}[]} */ const warnings = [];
  /** @type {Record<string, any>} */ const made = {};
  fields.forEach((f, k) => {
    const note = out[2 * m + k];
    if ((note & 255) === 2) {
      unavailable[f] = 'jump: the output has no value across the seam (its step is larger than 1 % of std_dev)';
      made[f] = null;
      return;
    }
    const own = [];
    if ((note & 255) === 1) {
      const input = reals[(note >> 8) - 1] ?? '';
      own.push(Object.freeze({ kind: 'near_limit', input }));
      warnings.push({ kind: 'near_limit', input });
      console.warn(`${member}: near_limit: input ${input} is within 2 standard deviations of its range limit`);
    }
    made[f] = Object.freeze({
      value: out[k],
      stdDev: out[m + k],
      gradient: Object.freeze(out.slice(3 * m + k * n, 3 * m + (k + 1) * n)),
      warnings: Object.freeze(own),
    });
  });
  if (fields.every((f) => made[f] === null)) {
    throw new HtHxError(STATUS.NO_VALUE, 'no_value', '', Object.values(unavailable)[0], name);
  }
  if (!fieldText) return made.value;
  return Object.freeze({ ...made, unavailable: Object.freeze(unavailable), warnings: Object.freeze(warnings) });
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
    f64: precision(x, 'rm_hx_wasm_call', numbers, 'rm_hx_wasm_call_u'),
    f32: precision(x, 'rm_hx_wasm_call_f32', numbers, 'rm_hx_wasm_call_u_f32'),
  };
}
