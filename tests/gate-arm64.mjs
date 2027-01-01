import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const gate = readFileSync(new URL('../tools/gate.sh', import.meta.url), 'utf8');
const helpers = gate.slice(gate.indexOf('fail()'), gate.indexOf('# Gate prerequisite list.'));
const start = gate.indexOf('step "ARM64 SIMD prerequisites"');
assert.ok(start >= 0);
const end = gate.indexOf('\nstep ', start + 1);
const prerequisites = `step() { :; }\n${helpers}\n${gate.slice(start, end)}`;

for (const missing of ['qemu-aarch64', 'aarch64-linux-gnu-gcc', 'aarch64-unknown-linux-gnu', null]) {
  test(`Given ${missing ?? 'all ARM64 tools'}, when prerequisites run, then ${missing ? 'gate fails with its name' : 'gate continues'}`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gum-arm64-'));
    try {
      mkdirSync(join(root, 'bin'));
      for (const tool of ['qemu-aarch64', 'aarch64-linux-gnu-gcc', 'rustup']) {
        if (tool === missing) continue;
        const body = tool === 'rustup' && missing !== 'aarch64-unknown-linux-gnu'
          ? 'echo aarch64-unknown-linux-gnu' : 'exit 0';
        writeFileSync(join(root, 'bin', tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
      }
      const result = spawnSync('/bin/bash', ['-euc', prerequisites], {
        encoding: 'utf8', timeout: 1000, env: { PATH: join(root, 'bin') },
      });
      assert.equal(result.error, undefined);
      assert.equal(result.status, missing ? 1 : 0, result.stderr);
      if (missing) assert.ok(result.stderr.includes(missing), result.stderr);
      assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN/);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}
