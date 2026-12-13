// Given docs/c-api.md, when its Quick start programs and every function example are compiled against the
// built static library and run, then each output equals the text block after the code block.
// Run after `cargo build --release -p ricemath-gum-capi`: node capi/tests/page-examples.mjs
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const lines = readFileSync(join(root, 'docs/c-api.md'), 'utf8').split('\n');
const work = mkdtempSync(join(tmpdir(), 'gum-capi-page-'));

/** Block that opens at the fence line `at`: returns [text, index of the closing fence]. */
function block(at) {
  const close = lines.findIndex((l, i) => i > at && l === '```');
  return [lines.slice(at + 1, close).join('\n'), close];
}
/** Compile a C file against the static library, run it and return its stdout. */
function build(source, name) {
  writeFileSync(join(work, `${name}.c`), source);
  const cc = spawnSync('cc', ['-std=c99', '-Wall', '-Wextra', '-pedantic', '-I', join(root, 'capi/include'), join(work, `${name}.c`),
    join(root, 'target/release/libricemath_gum_capi.a'), '-ldl', '-lpthread', '-lm', '-o', join(work, name)], { encoding: 'utf8' });
  assert.equal(cc.status, 0, cc.stderr);
  const run = spawnSync(join(work, name), { encoding: 'utf8' });
  return run.stdout.replace(/\n$/, '');
}
try {
  // Quick start: complete programs, each followed by its text block.
  const qs = lines.indexOf('## Quick start');
  const qsEnd = lines.findIndex((l, i) => i > qs && l.startsWith('## '));
  let programs = 0;
  for (let i = qs; i < qsEnd; i++) {
    if (lines[i] !== '```c') continue;
    const [code, close] = block(i);
    assert.equal(lines[close + 2], '```text', 'a text block follows the program');
    const [expected] = block(close + 2);
    assert.equal(build(code, `q${programs}`), expected, `quick start program ${programs}`);
    programs++;
  }
  assert.equal(programs, 2);
  // Function examples: fragments that use the helpers of the page.
  const marker = lines.indexOf('<!-- example helpers -->');
  assert.ok(marker > 0, 'helpers marker');
  const [helpers] = block(marker + 1);
  const pairs = [];
  for (let i = 0; i < lines.length; i++) {
    if (lines[i] !== '- **Example:**') continue;
    const open = i + 2;
    assert.equal(lines[open], '```c');
    const [code, close] = block(open);
    assert.equal(lines[close + 2], '```text');
    const [expected] = block(close + 2);
    pairs.push({ code, expected });
  }
  assert.equal(pairs.length, 43);
  const body = pairs.map((p, i) => `  {\n  printf("@@${i}\\n");\n${p.code}\n  }`).join('\n');
  const out = build(`${helpers}\n\nint main(void) {\n${body}\n  return 0;\n}\n`, 'all');
  const parts = out.split(/^@@\d+\n/m).slice(1).map(p => p.replace(/\n$/, ''));
  assert.equal(parts.length, pairs.length);
  pairs.forEach((p, i) => assert.equal(parts[i], p.expected, `example ${i}`));
  // Every C function of the header has a section with all the parts.
  const header = readFileSync(join(root, 'capi/include/ricemath_gum.h'), 'utf8');
  const names = [...header.matchAll(/^int32_t rm_gum_(\w+)\(/gm)].map(m => m[1]).filter(n => !n.endsWith('_f32') && n !== 'error_kind');
  assert.equal(names.length, 43);
  for (const name of names) {
    const at = lines.indexOf(`### \`${name}\``);
    assert.ok(at >= 0, `section of ${name}`);
    const end = lines.findIndex((l, i) => i > at && /^#{1,3} /.test(l));
    const text = lines.slice(at, end < 0 ? lines.length : end).join('\n');
    for (const part of ['**In plain words:**', '- **Call:**', '- **Inputs:**', '- **Result:**', '- **Errors:**', '- **Example:**', '- **Method:**', `rm_gum_${name}(`]) {
      assert.ok(text.includes(part), `${name} has ${part}`);
    }
  }
  assert.ok(lines.includes('<!-- user-page -->'));
  console.log(`page-examples: ${programs} programs, ${pairs.length} function examples, ${names.length} sections`);
} finally {
  rmSync(work, { recursive: true, force: true });
}
