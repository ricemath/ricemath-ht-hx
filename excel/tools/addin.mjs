import { cpSync, existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { spawnSync } from "node:child_process";
const root = resolve(import.meta.dirname, "../..");
const excel = join(root, "excel");
const read = (path) => readFileSync(join(excel, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function shape(type) {
  if (type === "unknown[][]") return { type: "any", dimensionality: "matrix" };
  if (!/^(number|string|boolean)(\[\]\[\])?$/.test(type)) fail(`Unsupported type: ${type}`);
  return {
    type: type.replaceAll("[]", ""),
    dimensionality: type.endsWith("[][]") ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(join(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const pattern = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\s*\(([^)]*)\):\s*([\w\[\]]+)/g;
    for (const [, block, symbol, args, result] of read(`src/${file}`).matchAll(pattern)) {
      const doc = block.replace(/^\s*\* ?/gm, "").trim();
      const id = doc.match(/@customfunction\s+(\w+)/)?.[1];
      if (!id) continue;
      const description = doc.split("@")[0].trim().replace(/\s+/g, " ");
      if (!description) fail(`${symbol}: missing description`);
      const parameters = args
        .split(",")
        .filter((a) => a.trim())
        .map((arg) => {
          const [name, type] = arg.trim().split(/\s*:\s*/);
          const text = doc.match(new RegExp(`@param ${name}([^\\n]*)`))?.[1].trim();
          if (!text) fail(`${symbol}: @param ${name} missing text`);
          return { name, description: text, ...shape(type) };
        });
      if (functions.some((f) => f.id === id)) fail(`${symbol}: duplicate id ${id}`);
      functions.push({ id, name: id, description, parameters, result: shape(result) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const expected = JSON.stringify(metadata(), null, 2) + "\n";
  if (check) {
    const actual = read("generated/functions.json").split("\n");
    const lines = expected.split("\n");
    const index = lines.findIndex((line, i) => line !== actual[i]);
    if (index !== -1 || actual.length !== lines.length) {
      const i = index === -1 ? lines.length : index;
      const id = lines
        .slice(0, i + 1)
        .reverse()
        .find((line) => line.includes('"id":'));
      fail(`${id ?? "functions.json"}: differs at line ${i + 1}`);
    }
  } else {
    mkdirSync(join(excel, "generated"), { recursive: true });
    writeFileSync(join(excel, "generated/functions.json"), expected);
  }
}
// Parse the manifest's XML subset, rejecting declarations with external entities.
function elements(xml) {
  if (/&(?!(?:amp|lt|gt|apos|quot|#\d+|#x[\da-fA-F]+);)/.test(xml)) fail("XML invalid entity");
  const stack = [],
    nodes = [];
  let roots = 0;
  const tokens = xml.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  for (const token of tokens) {
    if (token.startsWith("<!--") || token.startsWith("<?xml ")) continue;
    if (!token.startsWith("<")) {
      if (!stack.length && token.trim()) fail("XML text outside root");
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    const close = token.match(/^<\/([\w:.-]+)\s*>$/);
    if (close) {
      if (stack.pop()?.name !== close[1]) fail("XML mismatched closing tag");
      continue;
    }
    const tag = token.match(/^<([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*(?:"[^"<]*"|'[^'<]*'))*)\s*(\/?)>$/);
    if (!tag) fail("XML malformed tag");
    const attrs = [...tag[2].matchAll(/([\w:.-]+)\s*=\s*(["'])(.*?)\2/g)];
    if (new Set(attrs.map((a) => a[1])).size !== attrs.length) fail("XML duplicate attribute");
    const node = {
      name: tag[1],
      attrs: Object.fromEntries(attrs.map((a) => [a[1], a[3]])),
      text: "",
    };
    if (!stack.length && ++roots !== 1) fail("XML multiple roots");
    nodes.push(node);
    if (!tag[3]) stack.push(node);
  }
  if (stack.length || roots !== 1 || tokens.join("") !== xml) fail("XML incomplete document");
  return nodes;
}
function manifest(out) {
  const nodes = elements(read("manifest.xml"));
  const get = (name) => nodes.find((n) => n.name === name);
  if (!/^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i.test(get("Id")?.text ?? ""))
    fail("Invalid GUID Id");
  if (get("Version")?.text !== JSON.parse(read("package.json")).version + ".0")
    fail("Version mismatch");
  const ns = get("Namespace")?.attrs.resid;
  if (
    !ns ||
    !nodes.some((n) => n.name === "bt:String" && n.attrs.id === ns && n.attrs.DefaultValue === "HX")
  )
    fail("Namespace must be HX");
  const files = [
    "excel/src/functions.html",
    "excel/src/register.js",
    "excel/generated/functions.json",
  ];
  for (const node of nodes) {
    if (node.attrs.resid && !nodes.some((n) => n.attrs.id === node.attrs.resid))
      fail(`Missing resource ${node.attrs.resid}`);
    const url = node.attrs.DefaultValue;
    if (node.name !== "bt:Url" && !/^https?:/.test(url ?? "")) continue;
    const parsed = new URL(url);
    const file = parsed.pathname.slice(1);
    if (parsed.origin !== "https://localhost:3000" || !files.includes(file))
      fail(`Missing build resource: ${url}`);
    const source = file.endsWith(".js") ? file.replace(/\.js$/, ".ts") : file;
    if (!existsSync(join(root, source)) || (out && !existsSync(join(out, file))))
      fail(`Missing resource: ${file}`);
  }
}
function build(destination) {
  if (!destination) fail("build requires an output directory");
  manifest();
  functionsJson(true);
  const out = resolve(destination);
  const compiled = spawnSync(
    "tsc",
    ["-p", join(excel, "tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  if (compiled.error || compiled.status !== 0)
    fail(`tsc failed: ${compiled.error?.message ?? compiled.status}`);
  const copy = (source, target) => {
    mkdirSync(dirname(join(out, target)), { recursive: true });
    cpSync(join(root, source), join(out, target));
  };
  for (const file of ["ht-hx.js", "ht-hx.d.ts", "number-forms.js", "number-forms.d.ts"])
    copy(`wasm/js/${file}`, `wasm/js/${file}`);
  copy("excel/package.json", "package.json");
  for (const file of ["src/functions.html", "generated/functions.json", "manifest.xml"])
    copy(`excel/${file}`, `excel/${file}`);
  const wasm = "target/wasm/ricemath_ht_hx_wasm.wasm";
  if (!existsSync(join(root, wasm))) fail(`Missing wasm module: ${wasm}`);
  copy(wasm, "excel/src/ricemath_ht_hx_wasm.wasm");
  manifest(out);
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(arg === "--check");
  else if (command === "check-manifest") manifest();
  else if (command === "build") build(arg);
  else fail("Expected functions-json [--check], check-manifest, or build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
