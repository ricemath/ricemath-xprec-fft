import { createRequire } from "node:module";
import { join } from "node:path";
import { homedir } from "node:os";

const tools = process.env.RICEMATH_JS_TOOLS ?? join(homedir(), ".local/share/ricemath-js-tools");
const req = createRequire(join(tools, "package.json"));
const tseslint = req("typescript-eslint");
const ts = req("typescript");

// One program for src and tests; the tests get the Node types from the tools prefix.
const files = [
  "src/engine.ts",
  "src/functions.ts",
  "src/register.ts",
  "tests/addin.test.ts",
  "tests/dispatch.test.ts",
  "tests/docs.test.ts",
  "examples/example.ts",
  "tests/replay.test.ts",
  "tests/lib/fixtures.ts",
].map((f) => join(import.meta.dirname, f));
const program = ts.createProgram(files, {
  target: ts.ScriptTarget.ES2022,
  module: ts.ModuleKind.ESNext,
  moduleResolution: ts.ModuleResolutionKind.Bundler,
  strict: true,
  noEmit: true,
  allowImportingTsExtensions: true,
  verbatimModuleSyntax: true,
  noUncheckedIndexedAccess: true,
  skipLibCheck: true,
  lib: ["lib.es2022.d.ts", "lib.dom.d.ts"],
  types: ["node"],
  typeRoots: [join(tools, "node_modules/@types")],
});

export default tseslint.config(
  ...tseslint.configs.strictTypeChecked,
  ...tseslint.configs.stylisticTypeChecked,
  {
    languageOptions: {
      parserOptions: {
        programs: [program],
        tsconfigRootDir: import.meta.dirname,
      },
    },
    rules: {
      "no-warning-comments": "error",
      "@typescript-eslint/explicit-function-return-type": "error",
      "max-lines-per-function": ["error", 80],
      complexity: ["error", 20],
    },
  },
);
