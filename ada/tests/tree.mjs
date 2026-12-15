import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { readdirSync, readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import { test } from 'node:test';

function snapshot(directory) {
  return readdirSync(directory, { recursive: true, withFileTypes: true })
    .filter((entry) => entry.isFile())
    .map((entry) => {
      const path = resolve(entry.parentPath, entry.name);
      return [path, createHash('sha256').update(readFileSync(path)).digest('hex')];
    }).sort(([left], [right]) => left.localeCompare(right));
}

test('Given Ada sources, when both projects build, then ada/ has no build files', () => {
  const before = snapshot('ada');
  for (const project of ['ada/ricemath_gum.gpr', 'ada/tests/tests.gpr']) {
    const result = spawnSync('nice', ['-n', '10', 'gprbuild', '-p', '-j2', '-u', '-P', project], {
      encoding: 'utf8', timeout: 25000,
      env: { ...process.env, ADA_BUILD_ROOT: resolve('target/ada') },
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stdout + result.stderr);
  }
  assert.deepEqual(snapshot('ada'), before);
});
