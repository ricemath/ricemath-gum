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
  '# @ricemath/gum, for JavaScript and TypeScript', '## Install', '## Quick start', '## Functions', '## Errors',
  '## Number types', '## Accuracy', '## Release notes', '## Help', '## Technical notes',
];

/** Pairs of a js block and the text block after it, between two headings. @param {string} from @param {string} to */
function pairs(from, to) {
  const out = [];
  const end = lines.indexOf(to);
  for (let i = lines.indexOf(from); i < end; i++) {
    if (lines[i] !== '```js') continue;
    const close = lines.findIndex((l, k) => k > i && l === '```');
    const open = lines.findIndex((l, k) => k > close && l !== '');
    if (lines[open] !== '```text') continue;
    const stop = lines.findIndex((l, k) => k > open && l === '```');
    out.push({ code: lines.slice(i + 1, close), shown: lines.slice(open + 1, stop) });
  }
  return out;
}

test('each Quick start example prints the output shown after it', () => {
  const found = pairs('## Quick start', '## Functions');
  assert.ok(found.length >= 2, 'a result example and an error example');
  const work = mkdtempSync(join(tmpdir(), 'gum-readme-'));
  try {
    copyFileSync(join(root, 'wasm/js/gum.js'), join(work, 'gum.js'));
    const staged = join(root, 'wasm/js/gum.wasm');
    const built = join(root, 'target/wasm/ricemath_gum_wasm.wasm');
    const wasm = existsSync(staged) ? staged : built;
    assert.ok(existsSync(wasm), 'built .wasm file exists');
    copyFileSync(wasm, join(work, 'gum.wasm'));
    const url = JSON.stringify(pathToFileURL(join(work, 'gum.js')).href);
    for (const [n, { code, shown }] of found.entries()) {
      const file = join(work, `example${n}.mjs`);
      writeFileSync(file, code.join('\n').replace("'@ricemath/gum'", url));
      const result = spawnSync(process.execPath, [file], { encoding: 'utf8' });
      assert.equal(result.status, 0, result.stderr);
      assert.deepEqual(result.stdout.trimEnd().split('\n'), shown);
    }
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});

test('the sections are in the order of the row', () => {
  const found = lines.filter(l => /^#{1,2} /.test(l));
  assert.deepEqual(found, sections);
});

test('every link starts with https:// or is a # link in the page', () => {
  for (const [i, line] of lines.entries()) {
    for (const m of line.matchAll(/\]\(([^)]*)\)|<(\w+:[^>]*)>/g)) {
      const target = m[1] ?? m[2];
      assert.ok(target.startsWith('https://') || target.startsWith('#'), `line ${i + 1}: link ${target} does not start with https://`);
    }
  }
});

test('no line names ricemath-gum-rust', () => {
  for (const [i, line] of lines.entries()) {
    assert.ok(!line.includes('ricemath-gum-rust'), `line ${i + 1} names ricemath-gum-rust: ${line}`);
  }
});
