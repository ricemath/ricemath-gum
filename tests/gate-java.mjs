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
    const release = new Set(entries(cRelease));
    // The C release also has Windows on ARM64, which the Java jar does not use.
    assert.deepEqual([...release].filter((v) => !v.startsWith('aarch64-pc-windows') && v !== 'windows-11-arm').sort(), [...new Set(entries(workflow))].sort());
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

const metadataStart = gate.indexOf('step "Java jar: Maven metadata');
const metadataEnd = gate.indexOf('\nstep ', metadataStart + 1);
function metadataCase(change) {
  const root = mkdtempSync(join(tmpdir(), 'gum-maven-metadata-'));
  try {
    mkdirSync(join(root, 'java'));
    cpSync(new URL('Cargo.toml', repository), join(root, 'Cargo.toml'));
    writeFileSync(join(root, 'java/pom.xml'), change(readFileSync(new URL('java/pom.xml', repository), 'utf8')));
    return spawnSync('bash', ['-euc', `step() { :; }\n${gate.slice(metadataStart, metadataEnd)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

for (const [name, change, expected] of [
  ['valid metadata', (s) => s, 0],
  ['a mismatched version', (s) => s.replace(/<version>[^<]+/, '<version>999.0.0'), 1],
  ['missing SCM', (s) => s.replace(/<scm>[\s\S]*?<\/scm>/, ''), 1],
  ['one license', (s) => s.replace(/<license><name>MIT[\s\S]*?<\/license>/, ''), 1],
  ['malformed XML', (s) => s.replace('</project>', ''), 1],
]) {
  test(`Given ${name}, when the offline Maven gate check runs, then status is ${expected}`, () => {
    assert.ok(metadataStart >= 0, 'Maven metadata check exists');
    const result = metadataCase(change);
    assert.equal(result.error, undefined);
    assert.equal(result.status, expected, result.stdout + result.stderr);
  });
}

function publishCase(mode) {
  const workflow = readFileSync(new URL('.github/workflows/maven.yml', repository), 'utf8');
  const script = workflow.split("          python3 - <<'PY'\n").at(-1).split('\n          PY')[0]
    .split('\n').map((line) => line.slice(10)).join('\n');
  const prefix = `
import io, os, pathlib, subprocess, urllib.request, urllib.error, zipfile
os.environ['GITHUB_REF_NAME'] = 'v' + __import__('tomllib').loads(pathlib.Path('Cargo.toml').read_text())['package']['version']
mode = ${JSON.stringify(mode)}
for key in ('MAVEN_CENTRAL_USERNAME', 'MAVEN_CENTRAL_PASSWORD', 'MAVEN_GPG_PRIVATE_KEY', 'MAVEN_GPG_PASSPHRASE'):
    os.environ[key] = 'test-only' if mode == 'upload' else ''
def request(req, **kwargs):
    if req.get_method() == 'HEAD':
        if mode == 'existing':
            return io.BytesIO(b'')
        raise urllib.error.HTTPError(req.full_url, 404, 'absent', {}, None)
    assert mode == 'upload'
    assert req.full_url == 'https://central.sonatype.com/api/v1/publisher/upload?publishingType=AUTOMATIC'
    payload = req.data.split(b'\\r\\n\\r\\n', 1)[1].rsplit(b'\\r\\n--', 1)[0]
    with zipfile.ZipFile(io.BytesIO(payload)) as bundle:
        names = bundle.namelist()
        assert len(names) == 16, names
        assert all(name.startswith('com/ricemath/ricemath-gum/') for name in names)
        assert sum(name.endswith('.asc') for name in names) == 4
        assert sum(name.endswith('.sha1') for name in names) == 4
        assert sum(name.endswith('.md5') for name in names) == 4
    return io.BytesIO(b'test-deployment')
urllib.request.urlopen = request
original_read_bytes = pathlib.Path.read_bytes
def read_bytes(path):
    return b'test-artifact' if str(path).startswith('staged/') else original_read_bytes(path)
pathlib.Path.read_bytes = read_bytes
def sign(args, **kwargs):
    if '--detach-sign' in args:
        pathlib.Path(args[-1] + '.asc').write_bytes(b'test-signature')
subprocess.run = sign
`;
  return spawnSync('python3', ['-c', prefix + '\n' + script], {
    cwd: repository, encoding: 'utf8', timeout: 5000,
  });
}

for (const [mode, status, diagnostic] of [
  ['existing', 0, /already on Maven Central; nothing to publish/],
  ['missing', 1, /ERROR: missing Maven Central secret: MAVEN_CENTRAL_USERNAME/],
  ['upload', 0, /Central deployment submitted: test-deployment/],
]) {
  test(`Given Central publish state ${mode}, when the workflow script runs offline with mocks, then it handles that state`, () => {
    const result = publishCase(mode);
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
    assert.match(result.stdout + result.stderr, diagnostic);
  });
}
