// Given wasm/js/README.md, when its first Node example runs on the built package, then the output equals the
// comments of the example; the sections are in order, every link starts with https:// and no line names the old repository.
// Run after the gate built target/wasm/ricemath_gum_wasm.wasm (or wasm/build-npm.sh): node --test wasm/tests/readme.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const lines = readFileSync(join(root, 'wasm/js/README.md'), 'utf8').split('\n');
const sections = [
  '# @ricemath/gum', '## Install', '## Example (Node)', '## Example (browser)', '## Functions',
  '## Errors', '## Numbers and accuracy', '## Documentation', '## Licence',
];

/** Lines of the first js code block after the heading. @param {string} heading */
function firstBlock(heading) {
  const start = lines.indexOf(heading);
  assert.ok(start >= 0, `${heading} exists`);
  const open = lines.findIndex((l, i) => i > start && l === '```js');
  assert.ok(open > start, 'a js block follows the heading');
  const close = lines.findIndex((l, i) => i > open && l === '```');
  return lines.slice(open + 1, close);
}

test('the first Node example prints the output of its comments', () => {
  const block = firstBlock('## Example (Node)');
  const expected = block.filter(l => l.includes('console.log(')).map(l => l.split('// ')[1]);
  assert.ok(expected.length >= 2 && expected.every(Boolean), 'each console.log line has an expected output comment');
  const work = mkdtempSync(join(tmpdir(), 'gum-readme-'));
  try {
    copyFileSync(join(root, 'wasm/js/gum.js'), join(work, 'gum.js'));
    const staged = join(root, 'wasm/js/gum.wasm');
    const built = join(root, 'target/wasm/ricemath_gum_wasm.wasm');
    const wasm = existsSync(staged) ? staged : built;
    assert.ok(existsSync(wasm), 'built .wasm file exists');
    copyFileSync(wasm, join(work, 'gum.wasm'));
    const url = JSON.stringify(pathToFileURL(join(work, 'gum.js')).href);
    writeFileSync(join(work, 'example.mjs'), block.join('\n').replace("'@ricemath/gum'", url));
    const result = spawnSync(process.execPath, [join(work, 'example.mjs')], { encoding: 'utf8' });
    assert.equal(result.status, 0, result.stderr);
    assert.deepEqual(result.stdout.trimEnd().split('\n'), expected);
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});

test('the sections are in the order of the row', () => {
  const found = lines.filter(l => /^#{1,2} /.test(l));
  assert.deepEqual(found, sections);
});

test('every link starts with https://', () => {
  for (const [i, line] of lines.entries()) {
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>/g)) {
      const target = m[1] ?? m[2];
      assert.ok(target.startsWith('https://'), `line ${i + 1}: link ${target} does not start with https://`);
    }
  }
});

test('no line names ricemath-gum-rust', () => {
  for (const [i, line] of lines.entries()) {
    assert.ok(!line.includes('ricemath-gum-rust'), `line ${i + 1} names ricemath-gum-rust: ${line}`);
  }
});
