// Check the independent report's grade and its open follow-up inventory.
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { test } from 'node:test';

test('The last grade equals the lowest grade of the current open findings', () => {
  const report = readFileSync('docs/sverif/report.md', 'utf8');
  const current = report.split('## Independent recheck after the last fixes\n')[1];
  assert.ok(current, 'missing independent recheck');
  const rows = [...current.matchAll(/^\| (F\d+|R\d+) \| (closed|open|limit) \| (-|[ABCDF]) \| (.+) \|$/gm)];
  for (const id of [...Array.from({ length: 18 }, (_, i) => `F${i + 1}`), 'R1']) {
    assert.ok(rows.some((row) => row[1] === id), `${id}: missing current disposition`);
  }
  assert.equal(new Set(rows.map((row) => row[1])).size, rows.length);
  const grades = 'ABCDF';
  let worst = 0;
  for (const [, id, status, grade, evidence] of rows) {
    assert.match(evidence, /`[^`]+`/, `${id}: missing concrete evidence`);
    if (status === 'closed') {
      assert.equal(grade, '-', `${id}: closed finding has an open grade`);
    } else {
      assert.notEqual(grade, '-', `${id}: open finding has no grade`);
      worst = Math.max(worst, grades.indexOf(grade));
    }
  }
  const last = report.trimEnd().split('\n').at(-1);
  const marker = /^SVERIF: ([ABCDF]) \d{4}-\d{2}-\d{2} [a-f0-9]{40}$/.exec(last);
  assert.ok(marker, 'last line must record grade, date and base commit');
  assert.equal(marker[1], grades[worst]);
});

test('Every current open finding has a follow-up with its grade', () => {
  const report = readFileSync('docs/sverif/report.md', 'utf8');
  const current = report.split('## Independent recheck after the last fixes\n')[1];
  const followups = readFileSync('docs/sverif/followups.md', 'utf8');
  const rows = [...current.matchAll(/^\| (F\d+|R\d+) \| (?:open|limit) \| ([ABCDF]) \|/gm)];
  if (rows.length === 0) {
    assert.ok(followups.includes('No follow-up rows: grade A.'));
  }
  for (const [, id, grade] of rows) {
    assert.ok(followups.includes(`### ${id} (grade ${grade})`), `${id}: missing follow-up`);
  }
});

test('The R5 recheck closes the repairs and retains only the stated limits', () => {
  // Given the R5 repairs, when the recheck is read, then repairs and owner limits stay distinct.
  const report = readFileSync('docs/sverif/report.md', 'utf8');
  const current = report.split('## Independent recheck after the last fixes\n')[1];
  assert.ok(current.includes('Verification base: 65547e178c6b96a7a67f9f971823db1bac03dbe6.'));
  for (const id of ['F13', 'F18']) {
    assert.match(current, new RegExp(`^\\| ${id} \\| closed \\| - \\|`, 'm'));
  }
  assert.match(current, /^\| F2 \| limit \| B \|/m);
  for (const id of ['D1.10', 'D1.12', 'D1.15', 'D2.8', 'D2.20', 'D5.19', 'D6.3', 'D6.7']) {
    assert.ok(report.includes(`| ${id} | yes |`), `${id}: repair not checked`);
  }
  for (const id of ['D1.11', 'D5.8', 'D5.16', 'D6.8']) {
    assert.ok(report.includes(`| ${id} | SKIPPED |`), `${id}: limit must stay visible`);
  }
  const followups = readFileSync('docs/sverif/followups.md', 'utf8');
  assert.equal([...followups.matchAll(/^### (F\d+|R\d+) \(grade /gm)].length, 1);
  assert.ok(followups.includes('### F2 (grade B)'));
});
