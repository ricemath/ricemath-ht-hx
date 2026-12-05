import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { test } from "node:test";

const root = resolve(import.meta.dirname, "../..");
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
]) {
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
  ["0.1.0.0", "0.2.0.0"],
]) {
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
  assert.equal(metadata.functions.length, 37);
  assert.deepEqual(ids.sort(), metadata.functions.map(({ id }) => id).sort());
  assert.equal(command(root, "check-manifest").status, 0);
});
