import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { main } from "../examples/example.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): { text: string; line: number } {
  const start = document.indexOf(marker);
  assert.notEqual(start, -1, "missing example output marker");
  const prefix = document.slice(0, start);
  const tail = document.slice(start);
  const match = new RegExp("```" + language + "\\n([\\s\\S]*?)```").exec(tail);
  assert.ok(match, `missing ${language} example block`);
  return {
    text: match[1] ?? "",
    line: prefix.split("\n").length + tail.slice(0, match.index).split("\n").length,
  };
}

function compareOutput(document: string, output: string): void {
  const expected = block(document, "text");
  const actual = output.split("\n");
  const lines = expected.text.split("\n");
  for (let index = 0; index < Math.max(actual.length, lines.length); index += 1) {
    assert.equal(actual[index], lines[index], `docs/excel.md:${String(expected.line + index)}`);
  }
}

await test("Given the head, when the example runs, then its output equals the document", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const wasmPath = process.env.RICEMATH_HT_HX_WASM;
  assert.ok(wasmPath, "RICEMATH_HT_HX_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      new URL("../examples/example.ts", import.meta.url).pathname,
      wasmPath,
    ],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(document, result.stdout);
});

await test("Given an altered output line, when compared, then the document line is named", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const expected = block(document, "text");
  const changed = document.replace(
    expected.text,
    `changed\n${expected.text.split("\n").slice(1).join("\n")}`,
  );
  assert.throws(
    (): void => {
      compareOutput(changed, expected.text);
    },
    { message: new RegExp(`docs/excel\\.md:${String(expected.line)}\\b`) },
  );
  assert.throws((): void => {
    compareOutput(document, `${expected.text}extra\n`);
  }, /docs\/excel\.md:\d+/);
});

await test("Given the example source, when documented, then the TypeScript block is identical", (): void => {
  assert.equal(
    block(readFileSync(documentUrl, "utf8"), "ts").text,
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
});

await test("Given metadata, when documentation is read, then every Excel id is in the table", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) assert.ok(document.includes(`| \`HX.${id}\` |`), id);
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Release notes",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), section);
  }
  for (const section of ["Status", "How it works", "Lint and tests"]) {
    assert.ok(document.includes(`### ${section}\n`), section);
  }
  assert.match(document, /Do these steps by hand/);
  assert.ok(!document.includes("TODO"));
});

await test("Given no module argument, when the example runs, then usage is reported", async (): Promise<void> => {
  await assert.rejects(main(undefined), /Usage:/);
});
