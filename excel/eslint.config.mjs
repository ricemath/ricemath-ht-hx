import { createRequire } from "node:module";
import { homedir } from "node:os";
import path from "node:path";
import { fileURLToPath } from "node:url";

const prefix =
  process.env.RICEMATH_JS_TOOLS ?? path.join(homedir(), ".local/share/ricemath-js-tools");
const require = createRequire(path.join(prefix, "package.json"));
const tseslint = require("typescript-eslint");
const ts = require("typescript");
const root = path.dirname(fileURLToPath(import.meta.url));
const config = ts.readConfigFile(path.join(root, "tsconfig.json"), ts.sys.readFile);
const parsed = ts.parseJsonConfigFileContent(config.config, ts.sys, root);
const tests = ts.sys.readDirectory(path.join(root, "tests"), [".ts"]);
const program = ts.createProgram([...parsed.fileNames, ...tests], {
  ...parsed.options,
  types: ["node"],
  typeRoots: [path.join(prefix, "node_modules/@types")],
});

export default tseslint.config(
  ...[...tseslint.configs.strictTypeChecked, ...tseslint.configs.stylisticTypeChecked].map(
    (config) => ({ ...config, files: ["**/*.ts"] }),
  ),
  {
    files: ["**/*.ts"],
    languageOptions: { parserOptions: { programs: [program], tsconfigRootDir: root } },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
