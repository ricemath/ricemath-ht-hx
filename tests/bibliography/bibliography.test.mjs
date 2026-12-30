// Each failure of `tools/bibliography.py --check` on a small sample. Run: node --test tests/bibliography/bibliography.test.mjs
import test from "node:test";
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const tool = resolve(dirname(fileURLToPath(import.meta.url)), "../../tools/bibliography.py");

const SRC = "/// Doubles.\npub fn double(x: f64) -> f64 {\n    x * 2.0\n}\n\n/// Halves.\npub fn half(x: f64) -> f64 {\n    x / 2.0\n}\n";
const WORKS = '[smith2001]\nkind = "paper"\nauthors = ["Smith, A."]\ntitle = "A paper"\nyear = 2001\nchecked = "no"\n';
const FUNCTIONS = '["double"]\nkind = "definition"\nmethod = "docs/methods/s.md#double"\nrefs = []\n\n' +
  '["half"]\nkind = "published"\nmethod = "docs/methods/s.md#half"\n' +
  'refs = [{work = "smith2001", locator = "missing", read = "none", role = "formula"}]\n';
const METHODS = "# Methods\n\n## double\n\nDefinition: twice x.\n\n## half\n\nSource: a paper.\n";

function sample(edit = {}) {
  const root = mkdtempSync(join(tmpdir(), "bib-"));
  for (const d of ["src", "docs/bibliography", "docs/methods", "docs/pages"]) mkdirSync(join(root, d), { recursive: true });
  const files = {
    "src/s.rs": SRC,
    "docs/bibliography/works.toml": WORKS,
    "docs/bibliography/functions.toml": FUNCTIONS,
    "docs/methods/s.md": METHODS,
    "docs/missing-citations.txt": "half\tpublished; nobody read it\n",
    "docs/bibliography/first-gaps.txt": "half\n",
    ...edit,
  };
  for (const [name, text] of Object.entries(files)) writeFileSync(join(root, name), text);
  run(root, "--write");
  return root;
}

function run(root, mode) {
  return spawnSync("python3", ["-I", tool, mode, "--root", root, "--scope", "src/s.rs"], { encoding: "utf8" });
}

function fails(root, ...words) {
  const r = run(root, "--check");
  assert.equal(r.status, 1, r.stdout + r.stderr);
  for (const w of words) assert.ok(r.stderr.includes(w), `${w} not in: ${r.stderr}`);
}

test("a complete sample passes", () => {
  const r = run(sample(), "--check");
  assert.equal(r.status, 0, r.stderr);
});

test("a public function with no entry fails and is named", () => {
  const root = sample();
  writeFileSync(join(root, "src/s.rs"), SRC + "\n/// New.\npub fn triple(x: f64) -> f64 {\n    x * 3.0\n}\n");
  fails(root, "triple");
});

test("a function with read none and no derivation must be in the gap list", () => {
  fails(sample({ "docs/missing-citations.txt": "" }), "half");
});

test("a gap name that is not in first-gaps.txt fails", () => {
  fails(sample({ "docs/bibliography/first-gaps.txt": "" }), "half", "first-gaps.txt");
});

test("a complete function in the gap list fails", () => {
  fails(sample({ "docs/missing-citations.txt": "half\tx\ndouble\tx\n", "docs/bibliography/first-gaps.txt": "half\ndouble\n" }), "double", "complete");
});

test("a name that is not in src fails", () => {
  fails(sample({ "docs/bibliography/functions.toml": FUNCTIONS + '\n["ghost"]\nkind = "definition"\nmethod = "docs/methods/s.md#double"\nrefs = []\n' }), "ghost");
});

test("a ref that names no work fails", () => {
  fails(sample({ "docs/bibliography/functions.toml": FUNCTIONS.replace('work = "smith2001"', 'work = "nobody1999"') }), "nobody1999");
});

test("a via ref with no via work fails", () => {
  const f = FUNCTIONS.replace('locator = "missing", read = "none"', 'locator = "p. 1", read = "via"');
  fails(sample({ "docs/bibliography/functions.toml": f }), "via");
});

test("a missing heading fails", () => {
  fails(sample({ "docs/methods/s.md": "# Methods\n\n## double\n\nDefinition: twice x.\n" }), "heading missing", "half");
});

test("a direct ref with no locator fails", () => {
  const f = FUNCTIONS.replace('read = "none"', 'read = "direct"');
  fails(sample({ "docs/bibliography/functions.toml": f }), "locator");
});

test("a rustdoc that differs from --write fails", () => {
  const root = sample();
  const path = join(root, "src/s.rs");
  writeFileSync(path, readFileSync(path, "utf8").replace("Status: complete", "Status: edited"));
  fails(root, "s.rs", "--write");
});

test("--check writes the two files that are not in git and does not compare them", () => {
  const root = sample();
  const path = join(root, "docs/pages/bibliography.md");
  const good = readFileSync(path, "utf8");
  writeFileSync(path, good + "edited by hand\n");
  const r = run(root, "--check");
  assert.equal(r.status, 0, r.stdout + r.stderr);
  assert.equal(readFileSync(path, "utf8"), good);
});
