import { HtHxError, STATUS } from "../../wasm/js/ht-hx.js";
import type { Module } from "../../wasm/js/ht-hx.js";

export const ExcelErrorCode = {
  num: "#NUM!",
  notAvailable: "#N/A",
  value: "#VALUE!",
} as const;
export type ExcelErrorCode = (typeof ExcelErrorCode)[keyof typeof ExcelErrorCode];
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;

let currentEngine: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(module: Module): void {
  currentEngine = module;
}

export function engine(): Module {
  if (!currentEngine) throw new Error("Excel engine has not been initialized");
  return currentEngine;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** An Excel error value for a cell of a result array, made with the error factory of the host. */
export function makeError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof HtHxError)) throw error;
    const kind = error.status & 255;
    const code =
      kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE
        ? ExcelErrorCode.num
        : ExcelErrorCode.value;
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}
