import { ExcelErrorCode, call, makeError } from "./engine.ts";

/** One measured number: a value and its standard deviation. An empty cell counts as 0. */
export function measured(
  value: number,
  stdDev: number | null | undefined,
): { value: number; stdDev: number } {
  return { value, stdDev: stdDev ?? 0 };
}

interface Output {
  value: number;
  stdDev: number;
  warnings: readonly { kind: string; input: string }[];
}

function row(output: Output | null, reason: string | undefined): unknown[] {
  if (output === null) {
    const text = reason ?? "no value";
    const na = ExcelErrorCode.notAvailable;
    return [makeError(na, text), makeError(na, text), text];
  }
  const warning = output.warnings[0];
  return [output.value, output.stdDev, warning ? `near_limit: ${warning.input}` : ""];
}

/**
 * Runs an uncertain call and shapes the result as rows of value, std_dev, note.
 * @param fields Output names of the function; empty for a function with one output.
 * @param run The call of the module member with measured arguments.
 */
export function uncertainRows(fields: readonly string[], run: () => unknown): unknown[][] {
  const result = call(run);
  if (fields.length === 0) return [row(result as Output, undefined)];
  const record = result as Record<string, Output | null> & { unavailable: Record<string, string> };
  return fields.map((field): unknown[] => row(record[field] ?? null, record.unavailable[field]));
}
