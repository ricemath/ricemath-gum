// Given the files staged by wasm/build-npm.sh, when wasm/js is packed with `npm pack` and the tarball
// is installed offline, then `load()` with no argument and `load(bytes)` of @ricemath/gum reproduce a
// recorded fixture result, and the tarball holds the .wasm file and only the files of the "files" list.
// Run: wasm/build-npm.sh && node --test wasm/tests/package.mjs [fixture_results.tsv]
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('../..', import.meta.url));
const js = join(root, 'wasm/js');
const pkg = JSON.parse(readFileSync(join(js, 'package.json'), 'utf8'));
const staged = ['gum.wasm', 'LICENSE-MIT', 'LICENSE-APACHE', 'NOTICE'];

/** @param {string} command @param {string[]} args @param {string} cwd */
function run(command, args, cwd) {
  const result = spawnSync(command, args, { cwd, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  assert.equal(result.status, 0, `${command} ${args.join(' ')} failed:\n${result.stderr}`);
  return result.stdout;
}

/** First f64 fixture line of normal_cdf with status 0, recorded by the fixture_results example. */
function fixtureLine() {
  const path = process.argv[2] ?? join(root, 'target/wasm/fixture_results.tsv');
  const text = existsSync(path) ? readFileSync(path, 'utf8')
    : run('cargo', ['run', '--quiet', '-p', 'ricemath-gum-wasm', '--example', 'fixture_results'], root);
  // Function number 0 is normal_cdf (asserted in the child against functionNames).
  const line = text.split('\n').map(l => l.split('\t'))
    .find(([tag, precision, number, , , , status]) => tag === 'R' && precision === 'f64' && number === '0' && status === '0');
  assert.ok(line, 'a recorded f64 normal_cdf result with status 0');
  return { number: Number(line[2]), input: line[4], expected: line[5] };
}

test('package.json is publishable and matches the root Cargo.toml version', () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, '@ricemath/gum');
  const version = readFileSync(join(root, 'Cargo.toml'), 'utf8').match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.version, version);
  for (const file of ['gum.js', 'gum.d.ts', 'gum.wasm', 'README.md', ...staged]) assert.ok(pkg.files.includes(file), file);
  assert.deepEqual(pkg.publishConfig, { access: 'public' });
});

test('package.json repository, homepage, bugs, keywords and version match the root Cargo.toml', () => {
  const cargo = readFileSync(join(root, 'Cargo.toml'), 'utf8');
  const repository = cargo.match(/^repository\s*=\s*"([^"]+)"/m)?.[1];
  assert.ok(repository, 'root Cargo.toml has a repository field');
  assert.equal(pkg.repository?.url, `git+${repository}.git`, 'repository.url must be "git+" + Cargo.toml repository + ".git"');
  assert.equal(pkg.repository?.directory, 'wasm/js', 'repository.directory must be "wasm/js"');
  assert.ok(String(pkg.homepage ?? '').startsWith(repository), 'homepage must start with the Cargo.toml repository');
  assert.ok(String(pkg.bugs?.url ?? '').startsWith(repository), 'bugs.url must start with the Cargo.toml repository');
  assert.ok(Array.isArray(pkg.keywords) && pkg.keywords.length > 0, 'keywords must be a non-empty list');
  const version = cargo.match(/^version\s*=\s*"([^"]+)"/m)?.[1];
  assert.equal(pkg.version, version, 'version must equal the root Cargo.toml version');
});

test('build-npm.sh staged the module and the licence files, and git ignores them', () => {
  for (const file of staged) assert.ok(existsSync(join(js, file)), `wasm/js/${file} missing: run wasm/build-npm.sh`);
  const wasm = readFileSync(join(js, 'gum.wasm'));
  assert.ok(WebAssembly.validate(wasm), 'gum.wasm is a valid module');
  for (const file of staged.slice(1)) assert.deepEqual(readFileSync(join(js, file)), readFileSync(join(root, file)), file);
  const ignored = spawnSync('git', ['check-ignore', ...staged.map(f => `wasm/js/${f}`)], { cwd: root, encoding: 'utf8' });
  if (ignored.error === undefined) assert.equal(ignored.stdout.trim().split('\n').length, staged.length, 'staged files are git-ignored');
});

test('npm pack tarball installs offline and load() reproduces a fixture result', () => {
  const work = mkdtempSync(join(tmpdir(), 'gum-npm-'));
  try {
    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], js));
    const paths = packed.files.map((/** @type {{path: string}} */ f) => f.path).sort();
    assert.ok(paths.includes('gum.wasm'), 'tarball lists gum.wasm');
    for (const path of paths) assert.ok(path === 'package.json' || pkg.files.includes(path), `unexpected file ${path}`);
    assert.deepEqual(paths, [...pkg.files, 'package.json'].sort(), 'tarball holds exactly the files list');

    const unpacked = join(work, 'unpacked');
    mkdirSync(unpacked);
    run('tar', ['-xzf', join(work, packed.filename), '-C', unpacked], work);
    for (const path of paths) {
      const text = readFileSync(join(unpacked, 'package', path), 'latin1');
      assert.ok(!text.includes('ricemath-gum-rust'), `tarball file ${path} names the old repository ricemath-gum-rust`);
    }

    const app = join(work, 'app');
    mkdirSync(app);
    writeFileSync(join(app, 'package.json'), '{"private":true,"type":"module"}\n');
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', '--no-package-lock', join(work, packed.filename)], app);
    writeFileSync(join(app, 'check.mjs'), `
import { readFile } from 'node:fs/promises';
import { load } from '@ricemath/gum';
const { number, input } = JSON.parse(process.argv[2]);
const view = new DataView(new ArrayBuffer(8));
const value = hex => { view.setBigUint64(0, BigInt('0x' + hex), true); return view.getFloat64(0, true); };
const bits = v => { view.setFloat64(0, v, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
const packaged = await load();
const bytes = await readFile(new URL('gum.wasm', import.meta.resolve('@ricemath/gum')));
const given = await load(bytes);
const name = packaged.functionNames[number];
const args = input.split(',').map(value);
console.log(JSON.stringify({ name, noArgument: packaged.f64.call(name, args).map(bits).join(','),
  withBytes: given.f64.call(name, args).map(bits).join(',') }));
`);
    const fixture = fixtureLine();
    const got = JSON.parse(run(process.execPath, ['check.mjs', JSON.stringify(fixture)], app));
    assert.equal(got.name, 'normal_cdf');
    assert.equal(got.noArgument, fixture.expected, 'load() with no argument');
    assert.equal(got.withBytes, fixture.expected, 'load(bytes)');
  } finally {
    rmSync(work, { recursive: true, force: true });
  }
});
