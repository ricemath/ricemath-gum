import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, writeFileSync, rmSync, symlinkSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

const gate = readFileSync(new URL('../../tools/gate.sh', import.meta.url), 'utf8');
const tools = `c++ cargo cc clang-tidy cobc cppcheck g++ gcc go gofumpt goimports
  golangci-lint gfortran fpm mh_lint mh_metric mh_style mkoctfile node octave perl perlcritic
  perltidy podchecker prove python3 ruff rustup staticcheck tsc wine
  x86_64-w64-mingw32-gcc eslint prettier`.split(/\s+/);
// D69: only these Ada tools are optional; all existing prerequisites stay required.
const optionalAdaTools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit'];
const targets = ['thumbv7em-none-eabihf', 'wasm32-unknown-unknown', 'x86_64-pc-windows-gnu'];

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

function prerequisiteCase({ missing, absentTarget, rustupFails, module, component, packageName, allPresent } = {}) {
  return sandbox((root) => {
    for (const tool of tools) {
      if (tool === missing) continue;
      let body = 'exit 0';
      if (tool === 'cargo') body = allPresent
        ? `if [ "$2" = --version ]; then exit 0; fi; echo 'unexpected cargo invocation' >&2; exit 73`
        : component
        ? `if [ "$1" = "${component === 'rustfmt' ? 'fmt' : 'clippy'}" ]; then exit 9; fi; exit 0`
        : `echo 'unexpected cargo invocation' >&2; exit 73`;
      if (tool === 'rustup') body = rustupFails ? 'exit 9'
        : `printf '%s\\n' ${targets.filter((t) => t !== absentTarget).join(' ')}`;
      if ((tool === 'perl' && module === 'perl') || (tool === 'python3' && module === 'python')) body = 'exit 9';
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
    failed(prerequisiteCase({ missing: tool }), `required tool ${tool} is not installed`);
  });
}
for (const target of targets) {
  test(`Given missing ${target}, when gate runs, then target prerequisite fails`, () => {
    failed(prerequisiteCase({ absentTarget: target }), `required Rust target ${target} is not installed (rustup target add ${target})`);
  });
}
test('Given failing rustup, when gate runs, then listing error is reported', () => {
  failed(prerequisiteCase({ rustupFails: true }), 'cannot list installed Rust targets');
});
for (const [module, message] of [['perl', 'Perl module Test2::V0'], ['python', 'Python module pytest']]) {
  test(`Given missing ${module} module, when gate runs, then module prerequisite fails`, () => {
    failed(prerequisiteCase({ module }), `required ${message} is missing`);
  });
}
for (const packageName of ['@types/node', 'typescript-eslint']) {
  test(`Given missing ${packageName}, when gate runs, then package prerequisite fails`, () => {
    failed(prerequisiteCase({ packageName }), `required JavaScript package ${packageName} is not installed`);
  });
}
for (const component of ['rustfmt', 'clippy']) {
  test(`Given missing ${component}, when gate runs, then component prerequisite fails`, () => {
    failed(prerequisiteCase({ component }), `required Rust component ${component} is not installed`);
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

test('Given all prerequisites, when gate runs, then it reaches cargo checks', () => {
  const result = prerequisiteCase({ allPresent: true });
  assert.equal(result.error, undefined);
  assert.equal(result.status, 73, result.stdout + result.stderr);
  assert.match(result.stderr, /unexpected cargo invocation/);
  assert.doesNotMatch(result.stderr, /gate: ERROR/);
});

test('Given gate steps, when optional paths are inspected, then only repository files and Ada tools permit skips', () => {
  const skips = gate.split('\n').filter((line) => line.includes('SKIPPED:'));
  assert.equal(skips.length, 5 + optionalAdaTools.length);
  for (const line of skips) {
    assert.match(line, /SKIPPED: (?:no C files|no JavaScript files|excel\/(?:manifest\.xml|tools\/addin\.mjs) is not present|(?:gprbuild|gnatformat|gnatcheck|gnatprove|AUnit)"$)/);
  }
  assert.doesNotMatch(gate, /\b(?:have|have_go|xll_ready)\b|rustup target list.*grep|CGO_ENABLED=0 go test/);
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
  assert.match(publish, /^    needs: check\n    if: startsWith\(github\.ref, 'refs\/tags\/v'\)\n    runs-on: ubuntu-24\.04\n    environment: crates-io\n    permissions:\n      contents: read\n      id-token: write\n    steps:/m);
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

test('Given the CI workflow, when inspected, then push and pull requests run setup, prerequisites and the gate', () => {
  const workflow = readFileSync(new URL('./ci.yml', import.meta.url), 'utf8');
  assert.match(workflow, /^name: gate$/m);
  assert.match(workflow, /^on:\n  push:\n    branches: \[main, 'dev-\*', 'release\/\*\*'\]\n    tags: \['\*\*'\]\n  pull_request:\nconcurrency:\n  group: gate-\$\{\{ github\.ref \}\}\n  cancel-in-progress: \$\{\{ !startsWith\(github\.ref, 'refs\/tags\/'\) && !startsWith\(github\.ref, 'refs\/heads\/release\/'\) \}\}$/m);
  assert.match(workflow, /^permissions:\n  contents: read$/m);
  assert.match(workflow, /^jobs:\n  gate:\n    runs-on: ubuntu-24\.04$/m);
  const actions = [...workflow.matchAll(/uses: (.+)/g)].map((match) => match[1]);
  assert.deepEqual(actions, [
    'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1',
    'actions/setup-node@8fccf151e3ba8038c300f83b40c8fd1e94f9c5ce # v7.2.0',
    'actions/setup-go@d8cbb8045d7f43706b9177cceb36c1f91a6644d5 # v7.1.0',
  ]);
  assert.match(workflow, /node-version: 22\.22\.1/);
  assert.match(workflow, /go-version: '1\.26\.11'\n          cache: false/);
  assert.deepEqual([...workflow.matchAll(/^\s+- run: (.+)$/gm)].map((match) => match[1]), [
    'rustup toolchain install 1.100.1 --profile minimal --component clippy,rustfmt',
    'rustup default 1.100.1',
    'bash .github/workflows/gate-setup.sh',
    'node --test .github/workflows/gate-prerequisites.mjs',
    'nice -n 10 tools/gate.sh',
  ]);
  const result = workflowCase(workflow);
  assert.equal(result.error, undefined);
  assert.equal(result.status, 0, result.stdout + result.stderr);
});

const setup = readFileSync(new URL('./gate-setup.sh', import.meta.url), 'utf8');

function checkSetup(text) {
  const required = [
    ['perltidy', /Perl::Tidy@20260826/],
    ['maturin', /maturin==1\.16\.0/],
    ['setuptools', /setuptools==78\.1\.1/],
    ['wheel', /wheel==0\.46\.3/],
    ['venv', /python3-venv/],
    ['python/pyo3/Cargo.lock', /cargo fetch --locked --manifest-path python\/pyo3\/Cargo\.toml/],
  ];
  for (const [name, pattern] of required) {
    assert.match(text, pattern, `setup must provide ${name}`);
  }
}

test('Given gate dependencies, when setup is checked, then fixed formatter and wheel prerequisites exist', () => {
  checkSetup(setup);
});

for (const name of ['Perl::Tidy', 'maturin', 'setuptools', 'wheel', 'python3-venv', 'python/pyo3/Cargo.toml']) {
  test(`Given setup without ${name}, when checked, then the missing prerequisite is named`, () => {
    assert.throws(() => checkSetup(setup.replaceAll(name, 'removed')), /setup must provide/);
  });
}

// These commands come with ubuntu-24.04 or its Rust bootstrap.
const runnerTools = new Set(`awk basename bash cat cmp cp cut diff dirname find git
  grep head mkdir mktemp nice printf rm sed sh sort tar test tr wc xargs`.split(/\s+/));
const providers = new Map([
  ...['c++', 'cc', 'g++', 'gcc'].map((tool) => [tool, 'build-essential']),
  ...['cargo', 'rustup'].map((tool) => [tool, 'rustup toolchain install 1.100.1']),
  ['clang-tidy', 'clang-tidy'], ['cppcheck', 'cppcheck'],
  ['cobc', 'gnucobol'],
  ['x86_64-w64-mingw32-gcc', 'gcc-mingw-w64-x86-64'],
  ['gfortran', 'build-essential gfortran'], ['fpm', 'fpm-0.10.1-linux-x86_64'],
  ['mkoctfile', 'octave-dev'], ['octave', 'octave'], ['wine', 'wine'],
  ['go', "go-version: '1.26.11'"], ['node', 'node-version: 22.22.1'],
  ['gofumpt', 'mvdan.cc/gofumpt@v0.8.0'],
  ['goimports', 'golang.org/x/tools/cmd/goimports@v0.31.0'],
  ['staticcheck', 'honnef.co/go/tools/cmd/staticcheck@v0.8.2'],
  ['golangci-lint', 'github.com/golangci/golangci-lint/v2/cmd/golangci-lint@v2.15.0'],
  ...['mh_lint', 'mh_metric', 'mh_style'].map((tool) => [tool, 'miss_hit==0.9.44']),
  ['perlcritic', 'Perl::Critic@1.156'], ['perltidy', 'Perl::Tidy@20260826'],
  ['ruff', 'ruff==0.17.6'], ['maturin', 'maturin==1.16.0'],
  ['tsc', 'typescript@5.9.3'], ['eslint', 'eslint@9.39.5'], ['prettier', 'prettier@3.10.2'],
]);
for (const tool of ['perl', 'podchecker', 'prove', 'python3']) runnerTools.add(tool);

function checkCoverage(text, workflow, script = gate) {
  // Read required commands from the gate so new requirements cannot escape this test.
  const commandLoop = script.match(/for tool in ([\s\S]*?); do\s+require_tool "\$tool"/);
  assert.ok(commandLoop, 'gate command prerequisites exist');
  const commands = commandLoop[1].replaceAll('\\', '').trim().split(/\s+/);
  commands.push(...[...script.matchAll(/command -v ([\w+-]+)/g)]
    .map((match) => match[1]).filter((tool) => !optionalAdaTools.includes(tool)));
  const missing = [];
  for (const tool of commands) {
    if (runnerTools.has(tool)) continue;
    const provider = providers.get(tool);
    assert.ok(provider, `setup has no provider for ${tool}`);
    if (!`${text}\n${workflow}`.includes(provider)) missing.push(`${tool} through ${provider}`);
  }
  assert.equal(missing.length, 0, `setup must provide ${missing.join(', ')}`);
  for (const match of script.matchAll(/python3 -c 'import (\w+)'/g)) {
    assert.match(text, new RegExp(`${match[1]}==\\d+\\.\\d+\\.\\d+`), `setup must provide Python module ${match[1]}`);
  }
  assert.ok(text.includes('Test2::Suite@0.000162'), 'setup must provide Test2::V0');
  for (const name of ['@types/node', 'typescript-eslint']) {
    assert.match(text, new RegExp(`${name}@\\d+\\.\\d+\\.\\d+`), `setup must provide ${name}`);
  }
  const targetLoop = script.match(/for target in ([^;]+); do/);
  assert.ok(targetLoop, 'gate target prerequisites exist');
  for (const target of targetLoop[1].split(/\s+/)) {
    assert.ok(text.includes(target), `setup must provide Rust target ${target}`);
  }
  for (const component of ['rustfmt', 'clippy']) {
    assert.ok(workflow.includes(component), `workflow must provide Rust component ${component}`);
  }
  // capi and wasm share the root lockfile. PyO3 has a separate workspace.
  assert.match(text, /^nice -n 10 cargo fetch --locked$/m, 'setup must fetch Cargo.lock');
  for (const match of script.matchAll(/--manifest-path ([\w/]+Cargo\.toml)/g)) {
    assert.ok(text.includes(`cargo fetch --locked --manifest-path ${match[1]}`),
      `setup must fetch the lockfile for ${match[1]}`);
  }
  assert.ok(text.includes('python3-venv'), 'setup must provide Python venv and pip');
}

// release.yml no longer runs tools/gate.sh, so only the gate workflow must cover every prerequisite.
for (const file of ['ci.yml']) {
  const workflow = readFileSync(new URL(`./${file}`, import.meta.url), 'utf8');
  test(`Given ${file}, when gate requirements are inspected, then setup covers every prerequisite`, () => {
    checkCoverage(setup, workflow);
  });
  for (const [tool, provider] of providers) {
    test(`Given ${file} without ${tool}, when setup is checked, then it fails and names ${tool}`, () => {
      assert.throws(() => checkCoverage(setup.replaceAll(provider, 'removed'), workflow.replaceAll(provider, 'removed')),
        (error) => error.message.includes(tool));
    });
  }
  test(`Given a new required tool in ${file}, when setup is checked, then the tool is named`, () => {
    assert.throws(() => checkCoverage(setup, workflow, gate.replace('for tool in c++', 'for tool in new-tool c++')),
      /setup has no provider for new-tool/);
  });
}

test('Given the formatter step, when inspected, then its version equals the setup pin', () => {
  assert.match(gate, /step "Perl: perltidy 20260826 -st shows no change"/);
  assert.match(gate, /\$Perl::Tidy::VERSION eq "20260826"/);
});

function adaCase(missing, failure, treeChanged = false) {
  return sandbox((root) => {
    const commands = ['gprbuild', 'gprls', 'node', 'gnatformat', 'gnatcheck', 'gnatprove', 'nice', 'timeout', 'python3'];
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
      `step() { :; }\n${gate.slice(start, end)}\necho "GATE GREEN"`], {
      cwd: root, encoding: 'utf8', timeout: 5000,
      env: { HOME: root, PATH: join(root, 'bin') },
    });
  });
}

test('Given no gprbuild, when Ada steps run, then every Ada skip precedes green', () => {
  const result = adaCase('gprbuild');
  assert.equal(result.status, 0, result.stdout + result.stderr);
  assert.deepEqual(result.stdout.trim().split('\n'), [
    ...optionalAdaTools.map((tool) => `SKIPPED: ${tool}`), 'GATE GREEN',
  ]);
});
test('Given gprbuild and no AUnit, when Ada steps run, then the gate fails and names AUnit', () => {
  const result = adaCase('AUnit');
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /AUnit/);
  assert.doesNotMatch(result.stdout, /GATE GREEN/);
});
for (const tool of optionalAdaTools.slice(1).filter((name) => name !== 'AUnit')) {
  test(`Given missing ${tool}, when Ada steps run, then only that step skips`, () => {
    const result = adaCase(tool);
    assert.equal(result.status, 0, result.stdout + result.stderr);
    assert.equal(result.stdout, `SKIPPED: ${tool}\nGATE GREEN\n`);
  });
}
for (const tool of ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'timeout']) {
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
