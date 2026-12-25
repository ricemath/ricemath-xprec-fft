import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";

const DOC = readFileSync(new URL("../../docs/excel.md", import.meta.url), "utf8");
const EXAMPLE_URL = new URL("../examples/example.ts", import.meta.url);

/** The text of the code block that follows `after` in the document, for the language `lang`. */
function block(after: string, lang: string): string {
  const start = DOC.indexOf(after);
  assert.ok(start >= 0, "the document has no text: " + after);
  const open = "```" + lang + "\n";
  const from = DOC.indexOf(open, start);
  assert.ok(from >= 0, "no " + lang + " block after: " + after);
  const body = from + open.length;
  const end = DOC.indexOf("\n```", body);
  assert.ok(end >= 0, "the " + lang + " block is not closed");
  return DOC.slice(body, end);
}

/** Runs the example with the wasm file that the gate built. */
function runExample(): string {
  const wasm = process.env.RICEMATH_XPREC_FFT_WASM;
  assert.ok(wasm !== undefined && wasm !== "", "RICEMATH_XPREC_FFT_WASM is not set");
  return execFileSync(
    process.execPath,
    ["--experimental-strip-types", "--no-warnings", EXAMPLE_URL.pathname, wasm],
    { encoding: "utf8" },
  );
}

await test("the output of the example equals the block of the document", (): void => {
  const marker = "<!-- expected output of excel/examples/example.ts -->";
  const expected = block(marker, "text").split("\n");
  const got = runExample().trimEnd().split("\n");
  assert.ok(expected.length >= 5, "the block has too few lines");
  assert.equal(got.length, expected.length, "number of output lines");
  expected.forEach((line, i): void => {
    assert.equal(got[i], line, "output line " + String(i + 1) + " differs from the document");
  });
});

await test("the example prints both error cells", (): void => {
  const out = runExample();
  assert.ok(out.includes("#NUM! "), "no #NUM! cell");
  assert.ok(out.includes("#VALUE! "), "no #VALUE! cell");
});

await test("the ts block equals the source of the example", (): void => {
  const source = readFileSync(EXAMPLE_URL, "utf8");
  assert.equal(block("The source:", "ts"), source.trimEnd());
});

await test("the document names every id of functions.json", (): void => {
  const json = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string }[] };
  assert.ok(json.functions.length > 0, "functions.json has no function");
  for (const f of json.functions) {
    assert.ok(DOC.includes("`" + f.id + "`"), "the document does not name " + f.id);
  }
});

await test("the document has its sections, owner steps and no TODO", (): void => {
  for (const name of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(DOC.includes("\n## " + name + "\n"), "no section: " + name);
  }
  assert.ok(DOC.includes("owner steps"), "the sideload steps are not marked as owner steps");
  assert.ok(!DOC.includes("TODO"), "the document has a TODO");
});
