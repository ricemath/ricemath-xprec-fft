// Add-in tool: functions.json from the JSDoc, manifest check, and the add-in build.
// Usage: node excel/tools/addin.mjs functions-json [--check] | check-manifest | build <out>
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readdirSync,
  readFileSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";

const root = resolve(import.meta.dirname, "../..");
const excel = join(root, "excel");
const wasmName = "ricemath_xprec_fft_wasm.wasm";
const wasmBuilt = join(root, "target/wasm32-unknown-unknown/release", wasmName);

function fail(message) {
  process.stderr.write("addin: " + message + "\n");
  process.exit(1);
}

/** Makes the metadata object from the custom function blocks of `<excel>/src/*.ts`. */
export function buildMetadata(base = excel) {
  const srcDir = join(base, "src");
  const functions = [];
  const pattern =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{]+?)\s*\{/g;
  for (const file of readdirSync(srcDir)
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const text = readFileSync(join(srcDir, file), "utf8");
    for (const m of text.matchAll(pattern)) {
      const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*? ?/, "").trimEnd());
      const tag = lines.findIndex((l) => l.startsWith("@customfunction "));
      if (tag < 0) continue;
      const id = lines[tag].slice("@customfunction ".length).trim();
      const description = lines.slice(0, tag).join(" ").trim();
      if (description === "") fail("function " + id + " has no description");
      const docs = new Map();
      let returns = "";
      for (const l of lines) {
        const p = /^@param (\w+) (\S.*)$/.exec(l);
        if (p?.[1] !== undefined) docs.set(p[1], (p[2] ?? "").trim());
        else if (/^@param\b/.test(l)) fail("function " + id + " has a @param without text");
        const r = /^@returns (\S.*)$/.exec(l);
        if (r?.[1] !== undefined) returns = r[1].trim();
      }
      const parameters = [];
      const decls = m[3]
        .split(",")
        .map((s) => s.trim())
        .filter((s) => s !== "");
      for (const decl of decls) {
        const [name, type = ""] = decl.split(/\s*:\s*/);
        const doc = docs.get(name);
        if (doc === undefined || doc === "") {
          fail("function " + id + ": parameter " + name + " has no @param text");
        }
        const matrix = type.trim().endsWith("[][]");
        parameters.push({
          name,
          description: doc,
          dimensionality: matrix ? "matrix" : "scalar",
          type: matrix ? "any" : "number",
        });
      }
      const matrix = m[4].trim().endsWith("[][]");
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: {
          description: returns,
          dimensionality: matrix ? "matrix" : "scalar",
          type: matrix ? "any" : "number",
        },
      });
    }
  }
  return { allowCustomDataForDataTypeAny: true, functions };
}

/** Gives the text of functions.json. */
export function jsonText(base = excel) {
  return JSON.stringify(buildMetadata(base), null, 2) + "\n";
}

function functionsJson(check, base = excel) {
  const jsonPath = join(base, "generated/functions.json");
  const want = jsonText(base);
  if (!check) {
    mkdirSync(dirname(jsonPath), { recursive: true });
    writeFileSync(jsonPath, want);
    return;
  }
  const have = existsSync(jsonPath) ? readFileSync(jsonPath, "utf8") : "";
  if (have === want) return;
  const a = have.split("\n");
  const b = want.split("\n");
  let i = 0;
  while (i < a.length && i < b.length && a[i] === b[i]) i += 1;
  const ids = [
    ...b
      .slice(0, i + 1)
      .join("\n")
      .matchAll(/"id": "(\w+)"/g),
  ];
  const fn = ids.at(-1)?.[1];
  fail(
    "functions.json differs at line " +
      String(i + 1) +
      (fn === undefined ? "" : " (function " + fn + ")") +
      ": have " +
      JSON.stringify(a[i] ?? "") +
      ", want " +
      JSON.stringify(b[i] ?? ""),
  );
}

/** Checks the manifest text. Gives a list of faults. */
export function manifestFaults(xml, version) {
  const faults = [];
  if (!/^\s*<\?xml[^>]*\?>\s*(<!--[\s\S]*?-->\s*)*<OfficeApp[\s\S]*<\/OfficeApp>\s*$/.test(xml)) {
    faults.push("not a well formed OfficeApp document");
  }
  const bare = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  const stack = [];
  for (const [, close, name, , self] of bare.matchAll(/<(\/?)([A-Za-z][\w:.-]*)([^>]*?)(\/?)>/g)) {
    if (self === "/") continue;
    if (close === "") stack.push(name);
    else if (stack.pop() !== name) {
      faults.push("tag mismatch at </" + name + ">");
      break;
    }
  }
  if (stack.length > 0) faults.push("unclosed tag <" + String(stack.pop()) + ">");
  if (!/<Id>[0-9a-fA-F]{8}(-[0-9a-fA-F]{4}){3}-[0-9a-fA-F]{12}<\/Id>/.test(xml)) {
    faults.push("Id is not a GUID");
  }
  if (!/<bt:String id="Functions\.Namespace" DefaultValue="XPRECFFT"\s*\/>/.test(xml)) {
    faults.push("namespace is not XPRECFFT");
  }
  const want = "<Version>" + version + ".0</Version>";
  if (!xml.includes(want)) faults.push("Version is not " + version + ".0");
  const built = new Set(["functions.html", "functions.json", wasmName, "excel/src/register.js"]);
  const urls = [...xml.matchAll(/DefaultValue="https:\/\/localhost:3000\/([^"]*)"/g)].map(
    (m) => m[1] ?? "",
  );
  for (const u of urls) {
    if (!built.has(u)) faults.push("resource " + u + " is not a file of the build");
  }
  for (const need of ["functions.html", "functions.json", "excel/src/register.js"]) {
    if (!urls.includes(need)) faults.push("resource " + need + " is missing");
  }
  return faults;
}

function checkManifest(base = excel) {
  const path = join(base, "manifest.xml");
  if (!existsSync(path)) fail("excel/manifest.xml is missing");
  const pkg = JSON.parse(readFileSync(join(base, "package.json"), "utf8"));
  const faults = manifestFaults(readFileSync(path, "utf8"), pkg.version);
  if (faults.length > 0) fail("manifest: " + faults.join("; "));
}

function build(out) {
  if (out === undefined) fail("build needs an output folder");
  const dist = resolve(out);
  checkManifest();
  const args = ["-p", join(excel, "tsconfig.json"), "--noEmit", "false", "--outDir", dist];
  args.push("--rootDir", root, "--declaration", "false");
  if (spawnSync("tsc", args, { stdio: "inherit" }).status !== 0) fail("tsc failed");
  const put = (from, to) => {
    mkdirSync(dirname(join(dist, to)), { recursive: true });
    copyFileSync(from, join(dist, to));
  };
  put(join(root, "wasm/js/index.js"), "wasm/js/index.js");
  if (existsSync(wasmBuilt)) put(wasmBuilt, wasmName);
  else process.stdout.write("addin: " + wasmName + " is not built; skipped\n");
  put(join(excel, "src/functions.html"), "functions.html");
  functionsJson(false);
  put(join(excel, "generated/functions.json"), "functions.json");
  put(join(excel, "manifest.xml"), "manifest.xml");
  const need = ["functions.html", "functions.json", "manifest.xml", "wasm/js/index.js"];
  need.push("excel/src/register.js", "excel/src/functions.js", "excel/src/engine.js");
  for (const f of need) if (!existsSync(join(dist, f))) fail("build lacks " + f);
}

const [command, arg, dir] = process.argv.slice(2);
if (process.argv[1] !== undefined && resolve(process.argv[1]) === import.meta.filename) {
  if (command === "functions-json")
    functionsJson(arg === "--check", dir === undefined ? excel : resolve(dir));
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(arg);
  else fail("usage: functions-json [--check] | check-manifest | build <out>");
}
