// Package test: the file list that `npm pack` would publish holds each file that the package needs.
// Run it after wasm/build-npm.sh: node --test wasm/tests/package.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const pkgDir = resolve(here, "..", "js");

test("npm pack lists the files of the package", () => {
  const out = execFileSync("npm", ["pack", "--dry-run", "--json", "--ignore-scripts"], {
    cwd: pkgDir,
    encoding: "utf8",
  });
  const names = JSON.parse(out)[0].files.map((f) => f.path);
  for (const want of [
    "index.js",
    "index.d.ts",
    "xprec_fft.wasm",
    "README.md",
    "LICENSE-MIT",
    "LICENSE-APACHE",
    "package.json",
  ]) {
    assert.ok(names.includes(want), `missing ${want}`);
  }
});
