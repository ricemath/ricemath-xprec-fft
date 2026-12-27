// Each Node example of wasm/js/README.md runs unchanged after an install of the packed package.
// Usage: node wasm/js/test/npm_page.mjs <repository root>
// The gate runs it after the wasm package is built and copied to wasm/js/.
// Offline: npm pack and tar only read local files.
import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, readdirSync, cpSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';

const root = resolve(process.argv[2] ?? '.');
const jsDir = join(root, 'wasm/js');
const page = readFileSync(join(jsDir, 'README.md'), 'utf8');
const lines = page.split('\n');

// Collect the blocks: each ```js block with the line before it, and the ```text block that follows it.
const examples = [];
let skipped = 0;
for (let i = 0; i < lines.length; i++) {
  if (lines[i].trim() !== '```js') continue;
  const before = (lines[i - 1] ?? '').toLowerCase();
  let end = i + 1;
  while (end < lines.length && lines[end].trim() !== '```') end++;
  const code = lines.slice(i + 1, end).join('\n') + '\n';
  if (before.includes('browser') || before.includes('web page')) {
    skipped++;
    continue;
  }
  // The output block is the first ```text block after the code block.
  let t = end + 1;
  while (t < lines.length && lines[t].trim() !== '```text') t++;
  let te = t + 1;
  while (te < lines.length && lines[te].trim() !== '```') te++;
  const expected = t < lines.length ? lines.slice(t + 1, te).join('\n').trim() : null;
  examples.push({ code, expected, line: i + 1 });
  i = end;
}
console.log(`web-page examples not started: ${skipped}`);
console.log(`node examples: ${examples.length}`);
if (examples.length === 0) {
  console.error('FAIL: no Node example found on the page');
  process.exit(1);
}

// Pack the package offline into a temporary folder.
const tmp = mkdtempSync(join(tmpdir(), 'npm-page-'));
const packDir = join(tmp, 'pack');
const work = join(tmp, 'work');
mkdirSync(packDir);
mkdirSync(work);
const tgzName = execFileSync('npm', ['pack', jsDir, '--pack-destination', packDir, '--silent', '--offline'], {
  encoding: 'utf8',
  cwd: tmp,
}).trim().split('\n').pop();
const unpack = join(tmp, 'unpacked');
mkdirSync(unpack);
execFileSync('tar', ['-xzf', join(packDir, tgzName), '-C', unpack]);

// Install into an empty folder: node_modules/@ricemath/xprec-fft/ holds the package files.
const installed = join(work, 'node_modules/@ricemath/xprec-fft');
mkdirSync(installed, { recursive: true });
cpSync(join(unpack, 'package'), installed, { recursive: true });
writeFileSync(join(work, 'package.json'), JSON.stringify({ type: 'module', private: true }));

let failures = 0;
examples.forEach((ex, n) => {
  const file = join(work, `example-${n + 1}.mjs`);
  writeFileSync(file, ex.code);
  let out;
  try {
    out = execFileSync(process.execPath, [file], { cwd: work, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] }).trim();
  } catch (e) {
    failures++;
    console.error(`FAIL: example at page line ${ex.line} did not run: ${(e.stderr ?? e.message).toString().trim()}`);
    return;
  }
  if (ex.expected === null) {
    failures++;
    console.error(`FAIL: example at page line ${ex.line} has no output block`);
    return;
  }
  if (out !== ex.expected) {
    failures++;
    console.error(`FAIL: example at page line ${ex.line} output differs\n--- page\n${ex.expected}\n--- run\n${out}`);
    return;
  }
  console.log(`ok: example at page line ${ex.line} matches its output block`);
});

rmSync(tmp, { recursive: true, force: true });
if (failures > 0) {
  console.error(`npm page: ${failures} failure(s)`);
  process.exit(1);
}
console.log('npm page examples: ok');
