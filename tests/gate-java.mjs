import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { cpSync, mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const repository = new URL('../', import.meta.url);
const gate = readFileSync(new URL('tools/gate.sh', repository), 'utf8');
const start = gate.indexOf('step "Java binding:');
assert.ok(start >= 0, 'gate must compile and test Java');
const end = gate.indexOf('\nstep ', start + 1);
const javaStep = gate.slice(start, end < 0 ? undefined : end);
assert.match(javaStep, /bash tools\/java_check\.sh/);

for (const [name, source, diagnostic] of [
  ['syntax error', 'class Broken { deliberate syntax error }', /error:/],
  ['warning', 'class Broken { java.util.List values; }', /warnings found and -Werror specified/],
]) {
  test(`Given a Java ${name}, when the Java gate step runs, then compilation fails`, () => {
    const root = mkdtempSync(join(tmpdir(), 'gum-java-gate-'));
    try {
      mkdirSync(join(root, 'tools'));
      mkdirSync(join(root, 'java/src'), { recursive: true });
      cpSync(new URL('tools/java_check.sh', repository), join(root, 'tools/java_check.sh'));
      writeFileSync(join(root, 'java/src/Broken.java'), source);
      const result = spawnSync('bash', ['-euc', `step() { :; }\n${javaStep}`], {
        cwd: root, encoding: 'utf8', timeout: 15000,
      });
      assert.equal(result.error, undefined);
      assert.notEqual(result.status, 0, result.stdout + result.stderr);
      assert.match(result.stderr, diagnostic);
      assert.doesNotMatch(result.stdout, /java: all tests passed/);
    } finally {
      rmSync(root, { recursive: true, force: true });
    }
  });
}

test('Given the Java page, when language lines are checked, then they link to it', () => {
  const link = '[Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md)';
  for (const file of ['README.md', 'java/README.md', 'go/README.md', 'python/README.md',
    'r/README.md', 'fortran/README.md', 'wasm/js/README.md', 'docs/c-api.md',
    'docs/perl.md', 'docs/ada.md', 'docs/matlab.md', 'docs/excel.md']) {
    const page = readFileSync(new URL(file, repository), 'utf8');
    const line = page.split('\n').find((text) => text.startsWith('**Languages:**'));
    assert.ok(line?.includes(link), `${file} must link to the Java page`);
  }
});

function checkMavenWorkflow(workflow) {
  assert.match(workflow, /tags: \['v\*'\]/);
  assert.match(workflow, /workflow_dispatch:/);
  const publish = workflow.split(/^  publish:$/m)[1];
  assert.ok(publish, 'publish job exists');
  assert.match(publish, /if: github.event_name == 'push' && startsWith\(github.ref, 'refs\/tags\/v'\)/);
  assert.match(publish, /environment: maven-central/);
  assert.match(publish, /needs: \[package, replay\]/);
  assert.match(publish, /missing Maven Central secret/);
  assert.match(publish, /already on Maven Central/);
  for (const action of workflow.matchAll(/^\s*- uses: (.+)$/gm)) {
    assert.match(action[1], /^[\w-]+\/[\w-]+@[0-9a-f]{40} # .+$/);
    assert.doesNotMatch(action[1], /^ricemath\//);
  }
  const cRelease = readFileSync(new URL('.github/workflows/c-release.yml', repository), 'utf8');
  for (const key of ['target', 'os']) {
    const entries = (text) => [...text.matchAll(new RegExp(`^\\s+(?:- )?${key}: ([\\w.-]+)$`, 'gm'))]
      .map((match) => match[1]);
    assert.deepEqual([...new Set(entries(workflow))].sort(), entries(cRelease).sort());
  }
}

test('Given maven.yml, when inspected, then the C matrix builds and only v tags publish after replay', () => {
  checkMavenWorkflow(readFileSync(new URL('.github/workflows/maven.yml', repository), 'utf8'));
});

test('Given a manual publish or unpinned Maven action, when inspected, then validation rejects it', () => {
  const workflow = readFileSync(new URL('.github/workflows/maven.yml', repository), 'utf8');
  assert.throws(() => checkMavenWorkflow(workflow.replace("if: github.event_name == 'push' && ", 'if: ')));
  assert.throws(() => checkMavenWorkflow(workflow.replace(/actions\/checkout@[0-9a-f]{40}/, 'actions/checkout@main')));
});
