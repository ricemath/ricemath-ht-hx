import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";
const root = resolve(import.meta.dirname, "../..");
const out = mkdtempSync(join(tmpdir(), "hx-dist-"));
function command(cwd: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(cwd, "excel/tools/addin.mjs"), ...args], {
    cwd,
    encoding: "utf8",
    timeout: 20000,
  });
}
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "hx-addin-"));
  cpSync(join(root, "excel"), join(dir, "excel"), { recursive: true });
  return dir;
}
function change(dir: string, file: string, before: string, after: string): void {
  const path = join(dir, "excel", file);
  writeFileSync(path, readFileSync(path, "utf8").replace(before, after));
}
await test("Given JSDoc, when metadata is checked, then 37 functions match", (): void => {
  assert.equal(command(root, "functions-json", "--check").status, 0);
});
await test("Given changed parameter text, when checked, then the function is named", (): void => {
  const dir = sandbox();
  change(dir, "src/functions.ts", "Number of transfer units", "Changed transfer units");
  const result = command(dir, "functions-json", "--check");
  assert.equal(result.status, 1);
  assert.match(String(result.stderr), /CROSSFLOW_CMAX_MIXED_EFFECTIVENESS.*line/);
});
for (const [before, after] of [
  ["Effectiveness of crossflow with only the larger-capacity stream mixed.", ""],
  [
    "@param ntu Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.",
    "@param ntu",
  ],
] as const) {
  await test(`Given missing documentation ${before}, when generated, then rejected`, (): void => {
    const dir = sandbox();
    change(dir, "src/functions.ts", before, after);
    assert.match(
      String(command(dir, "functions-json").stderr),
      /crossflow_cmax_mixed_effectiveness/i,
    );
  });
}
for (const [before, after] of [
  ['DefaultValue="HX"', 'DefaultValue="WRONG"'],
  ["functions.html", "missing.html"],
  ["</OfficeApp>", "</Broken>"],
  ["0.1.1.0", "0.2.0.0"],
  ["ricemath</ProviderName>", "rice&math</ProviderName>"],
  ["https://localhost:3000", "http://localhost:3000"],
] as const) {
  await test(`Given invalid manifest ${after}, when checked, then rejected`, (): void => {
    const dir = sandbox();
    change(dir, "manifest.xml", before, after);
    assert.equal(command(dir, "check-manifest").status, 1);
  });
}
await test("Given metadata, when runtime is registered, then every id is associated", (): void => {
  const metadata = JSON.parse(
    readFileSync(join(root, "excel/generated/functions.json"), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const source = readFileSync(join(root, "excel/src/register.ts"), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z_]+): functions\./gm)].map((match) => match[1]);
  assert.equal(metadata.functions.length, 74);
  const all = metadata.functions.map(({ id }) => id);
  assert.deepEqual(
    ids.sort(),
    all.filter((id) => !id.endsWith("_U")).sort(),
  );
  // Each _U function is registered by the loop over functions_u.ts.
  assert.deepEqual(
    all.filter((id) => id.endsWith("_U")).sort(),
    ids.map((id) => `${String(id)}_U`).sort(),
  );
  assert.match(source, /Object\.entries\(uncertain\)/);
  assert.equal(command(root, "check-manifest").status, 0);
});
await test("Given wasm, when built, then every runtime resource exists", (): void => {
  const result = command(root, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  const files =
    "excel/src/register.js excel/src/functions.js excel/src/engine.js wasm/js/ht-hx.js " +
    "excel/src/ricemath_ht_hx_wasm.wasm excel/src/functions.html " +
    "excel/generated/functions.json excel/manifest.xml package.json";
  for (const file of files.split(" ")) {
    assert.ok(readFileSync(join(out, file)).length, file);
  }
});
await test("Given Office ready, when wasm loads, then functions and Excel errors work", async (): Promise<void> => {
  let ready: Promise<void> | undefined;
  const calls = new Map<string, (...args: number[]) => number | number[][]>();
  const originalFetch = globalThis.fetch;
  Object.assign(globalThis, {
    Office: {
      onReady(callback: () => Promise<void>): void {
        ready = callback();
      },
    },
    CustomFunctions: {
      associate(id: string, fn: (...args: number[]) => number | number[][]): void {
        calls.set(id, fn);
      },
      Error,
      ErrorCode: { invalidNumber: "#NUM!", notAvailable: "#N/A", invalidValue: "#VALUE!" },
    },
    fetch: (): Promise<Response> =>
      Promise.resolve(
        new Response(readFileSync(join(root, "target/wasm/ricemath_ht_hx_wasm.wasm"))),
      ),
  });
  try {
    await import(join(out, "excel/src/register.js"));
    await ready;
    assert.equal(calls.size, 37);
    const phaseChange = calls.get("PHASE_CHANGE_EFFECTIVENESS");
    assert.ok(phaseChange);
    assert.equal(phaseChange(0), 0);
    assert.throws(() => phaseChange(-1), /#NUM!/);
  } finally {
    globalThis.fetch = originalFetch;
  }
});
