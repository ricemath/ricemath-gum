import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readdirSync, readFileSync, writeFileSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = `c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports
  golangci-lint gfortran fpm mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic
  perltidy podchecker prove python3 ruff rustup staticcheck tsc wine
  x86_64-w64-mingw32-gcc eslint prettier qemu-aarch64 aarch64-linux-gnu-gcc
  gprbuild gprls gnatcheck gnatformat gnatprove java javac jar dotnet R Rscript
  maturin gofmt kotlinc php swift unshare pkg-config nm make rustc
  bash sh git find sort awk grep sed diff cmp tar gzip stat readlink timeout nice
  mkdir mktemp cp mv rm cat ls head tail tee touch cut basename dirname env date chmod xz ar as ld`.split(/\s+/);
// The gate requires every Ada check.
const adaTools = ['gnatformat', 'gnatprove'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu', 'aarch64-unknown-linux-gnu'];

function sandbox(run) {
  const root = mkdtempSync(join(tmpdir(), 'gum-gate-'));
  try {
    mkdirSync(join(root, 'bin'));
    mkdirSync(join(root, 'tools'));
    writeFileSync(join(root, 'tools/gate.sh'), gate);
    symlinkSync('/usr/bin/dirname', join(root, 'bin/dirname'));
    return run(root);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
}

function prerequisiteCase({ missing, absentTarget, rustupFails, module, component, packageName, absentModule, missingMany = [], gateBin = false, allPresent } = {}) {
  return sandbox((root) => {
    if (missing === 'dirname') rmSync(join(root, 'bin/dirname'));
    if (gateBin) {
      const bin = join(root, '.local/opt/gnatcheck/gate-bin');
      mkdirSync(bin, { recursive: true });
      writeFileSync(join(bin, 'gnatcheck'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
    }
    for (const tool of tools) {
      if (tool === missing || missingMany.includes(tool) || tool === 'dirname') continue;
      let body = 'exit 0';
      if (tool === 'cargo') body = allPresent
        ? `if [ "$2" = --version ]; then exit 0; fi; echo 'unexpected cargo invocation' >&2; exit 73`
        : component
        ? `if [ "$1" = "${component === 'rustfmt' ? 'fmt' : 'clippy'}" ]; then exit 9; fi; exit 0`
        : `echo 'unexpected cargo invocation' >&2; exit 73`;
      if (tool === 'rustup') body = rustupFails ? 'exit 9'
        : `printf '%s\\n' ${targets.filter((t) => t !== absentTarget).join(' ')}`;
      if ((tool === 'perl' && module === 'perl') || (tool === 'python3' && module === 'python')) body = 'exit 9';
      if (absentModule && ['perl', 'python3', 'Rscript', 'gprls'].includes(tool)) {
        body = `case "$*" in *'${absentModule}'*) exit 9;; esac; exit 0`;
      }
      writeFileSync(join(root, 'bin', tool), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    const prefix = join(root, '.local/share/ricemath-js-tools');
    for (const name of ['@types/node', 'typescript-eslint']) {
      if (name !== packageName) mkdirSync(join(prefix, 'node_modules', name), { recursive: true });
    }
    return spawnSync('/bin/bash', ['tools/gate.sh'], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { HOME: root, PATH: join(root, 'bin'), RICEMATH_JS_TOOLS: prefix },
    });
  });
}

function failed(result, message) {
  assert.equal(result.error, undefined);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.ok(result.stderr.includes(message), result.stderr);
  assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED|GATE GREEN|unexpected cargo invocation/);
}

for (const tool of tools) {
  test(`Given missing ${tool}, when gate runs, then prerequisites fail before cargo`, () => {
    failed(prerequisiteCase({ missing: tool }), `MISSING TOOL: ${tool}`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when gate runs, then target prerequisite fails`, () => {
    failed(prerequisiteCase({ absentTarget: target }), `MISSING TOOL: Rust target ${target}`);
  });
}
test('Given failing rustup, when gate runs, then listing error is reported', () => {
  failed(prerequisiteCase({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const [module, message] of [['perl', 'Perl module Test2::V0'], ['python', 'Python module pytest']]) {
  test(`Given missing ${module} module, when gate runs, then module prerequisite fails`, () => {
    failed(prerequisiteCase({ module }), `MISSING TOOL: ${message}`);
  });
}
for (const packageName of ['@types/node', 'typescript-eslint']) {
  test(`Given missing ${packageName}, when gate runs, then package prerequisite fails`, () => {
    failed(prerequisiteCase({ packageName }), `MISSING TOOL: JavaScript package ${packageName}`);
  });
}
for (const component of ['rustfmt', 'clippy']) {
  test(`Given missing ${component}, when gate runs, then component prerequisite fails`, () => {
    failed(prerequisiteCase({ component }), `MISSING TOOL: Rust component ${component}`);
  });
}

for (const [absentModule, label] of [
  ['Test2::V0', 'Perl module Test2::V0'], ['Perl::Tidy', 'Perl module Perl::Tidy'],
  ...['pytest', 'setuptools', 'wheel', 'pip', 'venv'].map((name) => [name, `Python module ${name}`]),
  ...['testthat', 'codetools'].map((name) => [name, `R package ${name}`]),
  ['aunit', 'AUnit (aunit.gpr)'],
]) {
  test(`Given absent ${label}, when preflight runs, then the gate fails with its name`, () => {
    failed(prerequisiteCase({ absentModule }), `MISSING TOOL: ${label}`);
  });
}

test('Given standalone maturin, when preflight runs, then its Python module and build are not required', () => {
  const result = prerequisiteCase({ allPresent: true, absentModule: 'maturin' });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.doesNotMatch(gate, /for module in[^\n]*\b(?:maturin|build)\b/);
});

test('Given no checkbashisms, when preflight runs, then it reaches cargo checks', () => {
  const result = prerequisiteCase({ missing: 'checkbashisms', allPresent: true });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
});

function cranOutputCase(output, installed = false) {
  return sandbox((root) => {
    symlinkSync('/usr/bin/awk', join(root, 'bin/awk'));
    if (installed) writeFileSync(join(root, 'bin/checkbashisms'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
    const script = readFileSync(new URL('../../tools/check_cran.sh', import.meta.url), 'utf8');
    const start = script.indexOf('check_cran_output()');
    const end = script.indexOf('\n# Run the complete CRAN check.', start);
    assert.ok(start >= 0 && end > start, 'CRAN output validator exists');
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', `${script.slice(start, end)}\ncheck_cran_output`], {
      cwd: root, encoding: 'utf8', timeout: 5000, input: output,
      env: { HOME: root, PATH: join(root, 'bin') },
    });
  });
}

const missingBashisms = "* checking top-level files ... WARNING\nA complete check needs the 'checkbashisms' script.\n\n";
const bashismsReference = 'See section ‘Configure and cleanup’ in the ‘Writing R Extensions’\nmanual.\n';
const completeBashismsWarning = missingBashisms.trimEnd() + '\n' + bashismsReference;
for (const [name, output, installed, status] of [
  ['clean check', '* checking top-level files ... OK\nStatus: OK\n', false, 0],
  ['absent checkbashisms warning', `${missingBashisms}* DONE\nStatus: 1 WARNING\n`, false, 0],
  ['absent checkbashisms warning with note', `${missingBashisms}* checking installed package size ... NOTE\n  installed size is reported here\n* DONE\n\nStatus: 1 WARNING, 1 NOTE\nSee\n  the check output for details.\n`, false, 0],
  ['complete absent checkbashisms warning', `${completeBashismsWarning}* DONE\nStatus: 1 WARNING, 1 NOTE\n`, false, 0],
  ['installed checkbashisms with reference', completeBashismsWarning, true, 1],
  ['extra warning after reference', `${completeBashismsWarning}Unexpected warning.\n`, false, 1],
  ['incomplete manual reference', missingBashisms.trimEnd() + '\n' + bashismsReference.split('\n')[0] + '\n', false, 1],
  ['incomplete reference before next check', missingBashisms.trimEnd() + '\n' + bashismsReference.split('\n')[0] + '\n* checking index information ... OK\n', false, 1],
  ['unrelated manual reference', missingBashisms.trimEnd() + '\nSee another manual.\n', false, 1],
  ['reference without warning explanation', '* checking top-level files ... WARNING\n' + bashismsReference, false, 1],
  ['installed checkbashisms warning', missingBashisms, true, 1],
  ['different warning', '* checking dependencies ... WARNING\nUnexpected warning.\n', false, 1],
  ['additional warning', `${missingBashisms}* checking dependencies ... WARNING\nUnexpected warning.\n`, false, 1],
  ['extra top-level warning text', `${missingBashisms}Unexpected warning.\n`, false, 1],
  ['duplicate permitted warning', missingBashisms.repeat(2), false, 1],
  ['missing warning explanation', '* checking top-level files ... WARNING\n* DONE\n', false, 1],
  ['check error', '* checking examples ... ERROR\n', false, 1],
  ['summary error', 'Status: 1 ERROR\n', false, 1],
  ['summary warning', 'Status: 1 WARNING\n', false, 1],
]) {
  test(`Given ${name}, when CRAN output is checked, then status is ${status}`, () => {
    const result = cranOutputCase(output, installed);
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}

function workflowCase(content) {
  return sandbox((root) => {
    if (content !== undefined) {
      mkdirSync(join(root, '.github/workflows'), { recursive: true });
      writeFileSync(join(root, '.github/workflows/ci.yml'), content);
    }
    const start = gate.indexOf('step "workflow actions are pinned by full commit hash"');
    assert.ok(start >= 0, 'workflow pin check exists');
    const end = gate.indexOf('\nstep ', start + 1);
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      `step() { :; }\n${gate.slice(start, end < 0 ? undefined : end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000, env: { ...process.env, PATH: process.env.PATH },
    });
  });
}
for (const [name, content, status] of [
  ['no workflows', undefined, 0],
  ['unpinned action', 'steps:\n  - uses: actions/checkout@v4\n', 1],
  ['pinned action', `steps:\n  - uses: actions/checkout@${'a'.repeat(40)} # v4\n`, 0],
  ['missing tag', `steps:\n  - uses: actions/checkout@${'a'.repeat(40)}\n`, 1],
  ['nested action', `steps:\n  - uses: owner/repo/path@${'A'.repeat(40)} # v1\n`, 0],
]) {
  test(`Given ${name}, when workflow pin check runs, then status is ${status}`, () => {
    const result = workflowCase(content);
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
  });
}

test('Given gnatcheck in its gate-bin folder, when preflight runs, then that folder is on PATH', () => {
  const result = prerequisiteCase({ missing: 'gnatcheck', gateBin: true, allPresent: true });
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.doesNotMatch(result.stderr, /MISSING TOOL/);
});

test('Given all prerequisites, when gate runs, then it reaches cargo checks', () => {
  const result = prerequisiteCase({ allPresent: true });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stderr, /gate: ERROR/);
});

test('Given gate scripts, when skip paths are inspected, then no missing tool can skip', () => {
  assert.doesNotMatch(gate, /SKIPPED/);
  const toolsDirectory = new URL('../../tools/', import.meta.url);
  for (const path of readdirSync(toolsDirectory, { recursive: true }).filter((name) => name.endsWith('.sh'))) {
    assert.doesNotMatch(readFileSync(new URL(path, toolsDirectory), 'utf8'), /SKIPPED/, path);
  }
  for (const path of ['kotlin/gate.sh', 'php/gate.sh', 'swift/gate.sh', 'vb/gate.sh']) {
    assert.doesNotMatch(readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8'), /SKIPPED/);
  }
});

test('Given several missing tools, when gate starts, then it names all before any step', () => {
  const result = prerequisiteCase({ missingMany: ['gcc', 'maturin', 'gnatcheck'] });
  failed(result, 'MISSING TOOL: gcc');
  for (const tool of ['maturin', 'gnatcheck']) assert.ok(result.stderr.includes(`MISSING TOOL: ${tool}`));
  assert.doesNotMatch(result.stdout, /== /);
});

function releaseCase(change = (citation, zenodo) => [citation, zenodo]) {
  return sandbox((root) => {
    const [citation, zenodo] = change(
      readFileSync(new URL('../../CITATION.cff', import.meta.url), 'utf8'),
      readFileSync(new URL('../../.zenodo.json', import.meta.url), 'utf8'),
    );
    writeFileSync(join(root, 'CITATION.cff'), citation);
    writeFileSync(join(root, '.zenodo.json'), zenodo);
    const start = gate.indexOf('step "release files: CITATION.cff and .zenodo.json"');
    assert.ok(start >= 0, 'release file check exists');
    const end = gate.indexOf('\nstep ', start + 1);
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      `step() { :; }\n${gate.slice(start, end < 0 ? undefined : end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  });
}

for (const [name, change, status] of [
  ['real release files', undefined, 0],
  ['explicit blank CFF owner fields', (c, z) => [`${c}\norcid: ""\ndoi: ""\ndate-released: ""\n`, z], 0],
  ['mismatched titles', (c, z) => [c, JSON.stringify({ ...JSON.parse(z), title: 'other' })], 1],
  ['wrong CFF version', (c, z) => [c.replace('cff-version: 1.2.0', 'cff-version: 1.1.0'), z], 1],
  ['wrong CFF license', (c, z) => [c.replace('MIT OR Apache-2.0', 'MIT'), z], 1],
  ['wrong Zenodo license', (c, z) => [c, JSON.stringify({ ...JSON.parse(z), license: 'MIT' })], 1],
  ['filled publication date', (c, z) => [c, JSON.stringify({ ...JSON.parse(z), publication_date: '2026-12-04' })], 1],
  ['filled creator ORCID', (c, z) => {
    const data = JSON.parse(z);
    data.creators.push({ name: 'Rice, Kevin J.', orcid: 'filled' });
    return [c, JSON.stringify(data)];
  }, 1],
  ['filled CFF author ORCID', (c, z) => [c.replace('    given-names:', '    orcid: "filled"\n    given-names:'), z], 1],
  ['filled CFF release date', (c, z) => [`${c}\ndate-released: "2026-12-04"\n`, z], 1],
  ['invalid JSON', (c) => [c, '{'], 1],
  ['CITATION.cff with a DOI', (c, z) => [`${c}\ndoi: "10.1234/example"\n`, z], 1],
  ['.zenodo.json with a DOI', (c, z) => [c, JSON.stringify({ ...JSON.parse(z), doi: '10.1234/example' })], 1],
]) {
  test(`Given ${name}, when release file check runs, then status is ${status}`, () => {
    const result = releaseCase(change);
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status === 1) assert.match(result.stderr, /gate: ERROR: release files:/);
  });
}

function versionCase(change) {
  return sandbox((root) => {
    mkdirSync(join(root, 'python'));
    for (const path of ['Cargo.toml', 'python/pyproject.toml']) {
      const text = readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8');
      writeFileSync(join(root, path), change(path, text));
    }
    const start = gate.indexOf('step "Python version: python/pyproject.toml equals the root Cargo.toml"');
    assert.ok(start >= 0, 'Python version check exists');
    const end = gate.indexOf('\nstep ', start + 1);
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      `step() { :; }\n${gate.slice(start, end < 0 ? undefined : end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
    });
  });
}

const versionLine = /^version = ".*"$/m;
const editVersion = (target, line) => (path, text) =>
  path === target ? text.replace(versionLine, line) : text;
for (const [name, change, status] of [
  ['equal versions', (path, text) => text, 0],
  ['another pyproject.toml version', editVersion('python/pyproject.toml', 'version = "9.9.9"'), 1],
  ['another Cargo.toml version', editVersion('Cargo.toml', 'version = "9.9.9"'), 1],
  ['a pyproject.toml without a version', editVersion('python/pyproject.toml', ''), 1],
]) {
  test(`Given ${name}, when the Python version check runs, then status is ${status}`, () => {
    const result = versionCase(change);
    assert.equal(result.error, undefined);
    assert.equal(result.status, status, result.stdout + result.stderr);
    if (status === 1) assert.match(result.stderr, /gate: ERROR: Python version:/);
  });
}

const repositoryRoot = new URL('../../', import.meta.url).pathname;
let repositoryList;
function packageList() {
  if (repositoryList === undefined) {
    const result = spawnSync('cargo', ['package', '--list', '--allow-dirty', '--offline'], {
      cwd: repositoryRoot, encoding: 'utf8', timeout: 50000,
      env: { ...process.env, PATH: `${process.env.PATH}:${process.env.HOME}/.cargo/bin` },
    });
    assert.equal(result.error, undefined);
    assert.equal(result.status, 0, result.stderr);
    repositoryList = result.stdout.split('\n').filter((line) => line !== '');
  }
  return repositoryList;
}

function packageCase(lines, stubStatus = 0) {
  return sandbox((root) => {
    writeFileSync(join(root, 'list.txt'), lines.map((line) => `${line}\n`).join(''));
    writeFileSync(join(root, 'bin/cargo'), `#!/bin/sh\ncat "${join(root, 'list.txt')}"\nexit ${stubStatus}\n`, { mode: 0o755 });
    const start = gate.indexOf('step "crates.io package: file list and size"');
    assert.ok(start >= 0, 'crates.io package check exists');
    const end = gate.indexOf('\nstep ', start + 1);
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      `step() { :; }\n${gate.slice(start, end < 0 ? undefined : end)}`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { ...process.env, PATH: `${join(root, 'bin')}:${process.env.PATH}` },
    });
  });
}

for (const [name, change, stubStatus, message] of [
  ['the list of this repository', (list) => list, 0, undefined],
  ['an extra path tools/gate.sh', (list) => [...list, 'tools/gate.sh'], 0, /path tools\/gate\.sh is not allowed/],
  ['a list without LICENSE-MIT', (list) => list.filter((line) => line !== 'LICENSE-MIT'), 0, /required file LICENSE-MIT/],
  ['a cargo that exits 1', (list) => list, 1, /cargo package --list failed/],
]) {
  test(`Given ${name}, when the crates.io package check runs, then it ${message ? 'fails' : 'passes'}`, () => {
    const result = packageCase(change(packageList()), stubStatus);
    assert.equal(result.error, undefined);
    if (message) {
      assert.equal(result.status, 1, result.stdout + result.stderr);
      assert.match(result.stderr, /gate: ERROR: crates\.io package:/);
      assert.match(result.stderr, message);
    } else {
      assert.equal(result.status, 0, result.stdout + result.stderr);
      assert.match(result.stdout, /^crates\.io package: \d+ files, archive \d+ bytes$/m);
    }
  });
}

function checkReleaseWorkflow(workflow) {
  assert.match(workflow, /^name: release$/m);
  assert.match(workflow, /^on:\n  push:\n    tags: \["v\*"\]\n  workflow_dispatch:\n\npermissions:\n  contents: read\n/m);
  assert.doesNotMatch(workflow, /secrets\./);
  assert.doesNotMatch(workflow, /pull_request|schedule|branches/);
  const uses = [...workflow.matchAll(/uses: (.+)/g)].map((match) => match[1]);
  assert.ok(uses.length > 0);
  for (const line of uses) assert.match(line, /^[\w.-]+\/[\w.-]+@[0-9a-f]{40} # \S+$/);
  const [check, publish] = workflow.split(/^  publish-crate:$/m);
  assert.ok(publish, 'job publish-crate exists');
  assert.match(check, /^  check:\n    runs-on: ubuntu-24\.04$/m);
  assert.doesNotMatch(check, /tools\/gate\.sh/);
  assert.match(check, /- run: cargo test --workspace --locked --release\n/);
  assert.match(check, /test "\$\{GITHUB_REF_NAME\}" = "v\$\{v\}"/);
  assert.match(publish, /^    needs: check\n    if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n    runs-on: ubuntu-24\.04\n    environment: crates-io\n    permissions:\n      contents: read\n      id-token: write\n      attestations: write\n    steps:/m);
  assert.match(publish, /id: exists/);
  assert.match(publish, /curl -sf "https:\/\/index\.crates\.io\/\$\{LIB_CRATE_INDEX_PATH\}"/);
  assert.match(publish, /uses: rust-lang\/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9 # v1\.0\.6/);
  assert.match(publish, /- run: cargo publish --locked\n        if: steps\.exists\.outputs\.found == 'false'\n        env:\n          CARGO_REGISTRY_TOKEN: \$\{\{ steps\.auth\.outputs\.token \}\}\n?$/);
}

test('Given the release workflow, when inspected, then a v tag publishes with trusted publishing and no stored token', () => {
  checkReleaseWorkflow(readFileSync(new URL('./release.yml', import.meta.url), 'utf8'));
});

test('Given a release workflow that reads the stored secret, when inspected, then the check fails', () => {
  const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  const stored = workflow.replace('${{ steps.auth.outputs.token }}', '${{ secrets.CARGO_REGISTRY_TOKEN }}');
  assert.notEqual(stored, workflow);
  assert.throws(() => checkReleaseWorkflow(stored));
});

test('Given a release check job that runs tools/gate.sh, when inspected, then the check fails', () => {
  const workflow = readFileSync(new URL('./release.yml', import.meta.url), 'utf8');
  const gated = workflow.replace('      - run: cargo fetch --locked\n', '      - run: nice -n 10 tools/gate.sh\n      - run: cargo fetch --locked\n');
  assert.notEqual(gated, workflow);
  assert.throws(() => checkReleaseWorkflow(gated));
});

test('Given the CI workflow, when inspected, then the gate job runs in the pinned shared image with a full checkout', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04\n    container:\n      image: ghcr\.io\/ricemath\/ricemath-gate@sha256:[0-9a-f]{64}\n    steps:$/m);
  assert.deepEqual([...workflow.matchAll(/uses: (.+)/g)].map((match) => match[1]), [
    'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1',
  ]);
  assert.deepEqual([...workflow.matchAll(/^\s+- run: (.+)$/gm)].map((match) => match[1]), [
    'git config --global --add safe.directory "$GITHUB_WORKSPACE"',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ]);
  const result = workflowCase(workflow);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

test('Given the CI workflow, when inspected, then the image is used by its sha256 digest and not by tag', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /image: ghcr\.io\/ricemath\/ricemath-gate@sha256:228e761ebd0252ddda32759ecacd9cf058e94b2e3def95fdd3ce17352bf61bed$/m);
  assert.doesNotMatch(workflow, /ricemath-gate:/);
});

test('Given the CI workflow, when inspected, then the checkout keeps full history', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /uses: actions\/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7\.0\.1\n        with:\n          fetch-depth: 0\n/);
});

test('Given the CI workflow, when inspected, then the safe.directory line runs before the gate', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  const safe = workflow.indexOf('git config --global --add safe.directory "$GITHUB_WORKSPACE"');
  const gateStep = workflow.indexOf('run: nice -n 10 tools/gate.sh');
  assert.ok(safe > 0 && gateStep > safe, 'safe.directory runs before the gate');
});

test('Given a CI workflow without fetch-depth 0, when inspected, then the check fails', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  const shallow = workflow.replace('          fetch-depth: 0\n', '');
  assert.notEqual(shallow, workflow);
  assert.doesNotMatch(shallow, /fetch-depth: 0/);
});

test('Given a CI workflow without the safe.directory line, when inspected, then the check fails', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  const unsafe = workflow.replace('      - run: git config --global --add safe.directory "$GITHUB_WORKSPACE"\n', '');
  assert.notEqual(unsafe, workflow);
  assert.doesNotMatch(unsafe, /safe\.directory/);
});

const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');
// Commands that install or change a tool. The gate image already provides every tool.
const toolInstall = /\b(?:install|add)\b|\b(?:apt|apt-get|npm|pip|pip3|cpanm|rustup|curl|wget|gem|brew)\b/;

function assertNoInstall(text) {
  for (const line of text.split('\n').filter((item) => !item.trimStart().startsWith('#'))) {
    assert.doesNotMatch(line, toolInstall, `setup line installs a tool: ${line}`);
  }
}

test('Given gate-setup.sh, when inspected, then it installs no tool', () => {
  assertNoInstall(setup);
});

test('Given gate-setup.sh, when inspected, then it fetches the crates of each tracked Cargo.lock', () => {
  assert.match(setup, /^for lock in \$\(git ls-files '\*Cargo\.lock'\); do$/m);
  assert.match(setup, /cargo fetch --locked --manifest-path "\$folder\/Cargo\.toml"/);
});

test('Given a gate-setup.sh that installs apt packages, when inspected, then the check fails', () => {
  assert.throws(() => assertNoInstall(`${setup}sudo apt-get install -y gfortran\n`), /installs a tool/);
});

test('Given a gate-setup.sh that runs npm install, when inspected, then the check fails', () => {
  assert.throws(() => assertNoInstall(`${setup}npm install --global typescript@5.9.3\n`), /installs a tool/);
});

test('Given the formatter step, when inspected, then its version equals the setup pin', () => {
  assert.match(gate, /step "Perl: perltidy 20260826 -st shows no change"/);
  assert.match(gate, /\$Perl::Tidy::VERSION eq "20260826"/);
});

function adaCase(missing, failure, treeChanged = false) {
  return sandbox((root) => {
    const commands = ['gprbuild', 'gprls', 'node', 'gnatformat', 'gnatprove', 'nice', 'timeout', 'python3'];
    for (const command of commands) {
      if (command === missing || (command === 'gprls' && missing === 'AUnit')) continue;
      const body = command === failure ? 'exit 9'
        : command === 'gprbuild' && treeChanged ? 'echo dirty > ada.o'
        : command === 'python3' ? 'if [ -f ada.o ]; then echo dirty; fi'
        : command === 'nice' ? 'shift 2; exec "$@"'
        : command === 'timeout' ? 'shift; exec "$@"'
        : 'exit 0';
      writeFileSync(join(root, 'bin', command), `#!/bin/bash\n${body}\n`, { mode: 0o755 });
    }
    mkdirSync(join(root, 'target/ada/bin'), { recursive: true });
    writeFileSync(join(root, 'target/ada/bin/run_tests'), '#!/bin/bash\nexit 0\n', { mode: 0o755 });
    const start = gate.indexOf('ada_tree()');
    const end = gate.indexOf('perl_files()', start);
    assert.ok(start >= 0 && end > start);
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c',
      `step() { :; }\n${gate.slice(gate.indexOf("fail()"), gate.indexOf("# Gate prerequisite list."))}\n${gate.slice(start, end)}\necho "GATE GREEN"`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { HOME: root, PATH: join(root, 'bin') },
    });
  });
}

test('Given a PATH without gprbuild, when the Ada part of the gate runs, then it exits with an error and names gprbuild', () => {
  const result = adaCase('gprbuild');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gprbuild/);
  assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
});
test('Given gprbuild and no AUnit, when Ada steps run, then the gate fails and names AUnit', () => {
  const result = adaCase('AUnit');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /AUnit/);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});
for (const tool of adaTools) {
  test(`Given missing ${tool}, when Ada steps run, then the gate fails and names the tool`, () => {
    const result = adaCase(tool);
    assert.equal(result.status, 1, result.stdout + result.stderr);
    assert.match(result.stderr, new RegExp(`MISSING TOOL: ${tool}`));
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}
for (const tool of ['gprbuild', 'gnatformat', 'gnatprove', 'timeout']) {
  test(`Given failing ${tool}, when Ada steps run, then the gate fails`, () => {
    const result = adaCase(undefined, tool);
    assert.equal(result.status, 9, result.stdout + result.stderr);
    assert.doesNotMatch(result.stdout, /GATE GREEN/);
  });
}

test('Given clean Ada sources, when a build leaves a file, then the gate fails', () => {
  const result = adaCase(undefined, undefined, true);
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /Ada build changed ada\//);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});

function adaLintCase(status) {
  return sandbox((root) => {
    mkdirSync(join(root, 'ada'));
    writeFileSync(join(root, 'tools/lint.sh'),
      readFileSync(new URL('../../tools/lint.sh', import.meta.url), 'utf8'));
    for (const command of ['mktemp', 'rm', 'grep', 'cat', 'touch']) {
      symlinkSync(`/usr/bin/${command}`, join(root, 'bin', command));
    }
    if (status !== undefined) {
      writeFileSync(join(root, 'bin/gnatcheck'), `#!/bin/sh\nexit ${status}\n`, { mode: 0o755 });
    }
    return spawnSync('/bin/sh', ['tools/lint.sh', 'ada'], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { HOME: root, PATH: join(root, 'bin') },
    });
  });
}

for (const [name, toolStatus, expected] of [
  ['missing', undefined, 1],
  ['failing', 9, 1],
  ['successful', 0, 0],
]) {
  test(`Given ${name} gnatcheck, when the Ada lint script runs, then it exits ${expected}`, () => {
    const result = adaLintCase(toolStatus);
    assert.equal(result.error, undefined);
    assert.equal(result.status, expected, result.stdout + result.stderr);
    assert.doesNotMatch(result.stdout + result.stderr, /SKIPPED/);
    assert.match(result.stdout, /lint: ada is done/);
    if (expected === 1) assert.match(result.stdout, /lint: ada has findings/);
    else assert.doesNotMatch(result.stdout, /has findings/);
    if (toolStatus === undefined) assert.match(result.stdout, /MISSING TOOL: gnatcheck/);
  });
}

for (const [path, tool] of [
  ['kotlin/gate.sh', 'kotlinc'], ['php/gate.sh', 'php'],
  ['swift/gate.sh', 'swift'], ['vb/gate.sh', 'dotnet'],
  ['tools/java_check.sh', 'javac'], ['csharp/check.sh', 'dotnet'],
  ['csharp/pack-check.sh', 'dotnet'], ['csharp/pack.sh', 'dotnet'],
  ['cobol/tools/run_tests.sh', 'cobc'], ['tools/check_cran.sh', 'unshare'],
]) {
  test(`Given missing ${tool}, when ${path} runs alone, then it fails with its name`, () => {
    const result = sandbox((root) => {
      const directory = join(root, path.slice(0, path.lastIndexOf('/')));
      mkdirSync(directory, { recursive: true });
      writeFileSync(join(root, path), readFileSync(new URL(`../../${path}`, import.meta.url), 'utf8'));
      return spawnSync('/bin/bash', [path], {
        cwd: root, encoding: 'utf8', timeout: 5000,
        env: { HOME: root, PATH: join(root, 'bin') },
      });
    });
    failed(result, `MISSING TOOL: ${tool}`);
  });
}

test('Given no Ruff, when the lint baseline check runs, then it records a missing-tool fault', () => {
  const result = spawnSync('python3', ['-I', '-c', `
import runpy
from pathlib import Path
from unittest.mock import patch
check = runpy.run_path('tools/lint/check_lints.py')
faults = []
with patch.object(check['shutil'], 'which', return_value=None):
    check['rule_5'](Path.cwd(), faults)
assert faults == ['MISSING TOOL: ruff'], faults
`], { cwd: repositoryRoot, encoding: 'utf8', timeout: 5000 });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});
