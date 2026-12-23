import assert from "node:assert/strict";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import { test } from "node:test";
import { functionMap } from "../src/register.ts";

const tool = join(import.meta.dirname, "../tools/addin.mjs");
const excel = join(import.meta.dirname, "..");

function run(args: string[]): { status: number | null; err: string } {
  const r = spawnSync("node", [tool, ...args], { encoding: "utf8" });
  return { status: r.status, err: r.stderr };
}

interface Meta {
  functions: { id: string }[];
}

await test("functions.json check passes and holds 16 functions", (): void => {
  assert.equal(run(["functions-json", "--check"]).status, 0);
  const meta = JSON.parse(readFileSync(join(excel, "generated/functions.json"), "utf8")) as Meta;
  assert.equal(meta.functions.length, 16);
});

await test("a changed @param makes --check fail and name the function", (): void => {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  cpSync(join(excel, "src"), join(dir, "src"), { recursive: true });
  cpSync(join(excel, "generated"), join(dir, "generated"), { recursive: true });
  assert.equal(run(["functions-json", "--check", dir]).status, 0);
  const file = join(dir, "src/functions.ts");
  const text = readFileSync(file, "utf8");
  writeFileSync(file, text.replace("@param k Index of the point,", "@param k Changed text,"));
  const r = run(["functions-json", "--check", dir]);
  assert.notEqual(r.status, 0);
  assert.match(r.err, /UNIT/);
});

await test("the manifest passes and a wrong namespace or resource fails", async (): Promise<void> => {
  assert.equal(run(["check-manifest"]).status, 0);
  const { manifestFaults } = (await import(tool)) as {
    manifestFaults: (xml: string, version: string) => string[];
  };
  const xml = readFileSync(join(excel, "manifest.xml"), "utf8");
  assert.deepEqual(manifestFaults(xml, "0.1.0"), []);
  const other = xml.replace(
    'id="Functions.Namespace" DefaultValue="XPRECFFT"',
    'id="Functions.Namespace" DefaultValue="OTHER"',
  );
  const ns = manifestFaults(other, "0.1.0");
  assert.ok(ns.some((f) => f.includes("namespace")));
  const res = manifestFaults(xml.replace("functions.json", "missing.json"), "0.1.0");
  assert.ok(res.some((f) => f.includes("missing.json")));
  assert.ok(manifestFaults(xml, "0.2.0").some((f) => f.includes("Version")));
});

await test("the map of register.ts holds every id of functions.json and no other", (): void => {
  const meta = JSON.parse(readFileSync(join(excel, "generated/functions.json"), "utf8")) as Meta;
  assert.deepEqual(Object.keys(functionMap).sort(), meta.functions.map((f) => f.id).sort());
});
