// Given native fixture records, every expressible numbered call must preserve bits and errors.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, GumError } from '../js/gum.js';

const compiled = await WebAssembly.compile(await readFile(process.argv[2] ?? 'target/wasm/ricemath_gum_wasm.wasm'));
assert.deepEqual(WebAssembly.Module.imports(compiled), [], 'module has no imports');
const m = await load(compiled);
const lines = (await readFile(process.argv[3] ?? 'target/wasm/fixture_results.tsv', 'utf8')).trimEnd().split('\n');
const view = new DataView(new ArrayBuffer(8));
const bits = value => { view.setFloat64(0, value, true); return view.getBigUint64(0, true).toString(16).padStart(16, '0'); };
const value = hex => { assert.match(hex, /^[0-9a-f]{16}$/); view.setBigUint64(0, BigInt(`0x${hex}`), true); return view.getFloat64(0, true); };
const list = text => text === '-' ? [] : text.split(',');
const seen = [new Set(), new Set()];
let count = 0, differences = 0;
for (const line of lines.slice(0, -1)) {
  const [tag, precision, number, label, input, expected, status, field, ...extra] = line.split('\t');
  assert.equal(tag, 'R');
  assert.equal(extra.length, 0);
  assert.ok(precision === 'f64' || precision === 'f32');
  assert.match(number, /^\d+$/);
  const name = m.functionNames[Number(number)];
  assert.ok(name, `unknown function ${number}`);
  const args = list(input).map((hex, i) => {
    // Random words travel as raw u64 slots, including words that encode NaNs.
    const raw = name === 'uniform_open' || (name === 'sample' && i === 4)
      || (name.startsWith('monte_carlo_') && i === 2);
    return raw ? BigInt(`0x${hex}`) : value(hex);
  });
  let got = [], code = 0, detail = '-';
  try { got = m[precision].call(name, args).map(bits); }
  catch (error) {
    if (!(error instanceof GumError)) throw error;
    code = error.status; detail = error.input || '-';
  }
  if (code !== Number(status) || detail !== field || got.join(',') !== list(expected).join(',')) {
    if (differences++ < 20) console.error(`${precision} ${name} ${label}: status ${code}/${status}, field ${detail}/${field}, bits ${got}/${expected}`);
  }
  seen[precision === 'f64' ? 0 : 1].add(Number(number)); count++;
}
assert.equal(lines.at(-1), `END ${count}`, 'END count');
// All budget fixtures use models absent from Builtin; their count is asserted natively.
assert.equal(m.functionNames[17], 'uncertainty_budget');
for (const functions of seen) assert.deepEqual([...functions].sort((a, b) => a - b), m.functionNames.map((_, i) => i).filter(i => i !== 17 && i < 43), 'every fixture-backed function has a line');
assert.equal(differences, 0, 'fixture differences');
for (const f of [m.f64, m.f32]) {
  assert.equal(bits(f.normalCdf(0.75)), bits(f.call('normal_cdf', [0.75])[0]));
  assert.equal(bits(f.studentTCdf(1.25, 7)), bits(f.call('student_t_cdf', [1.25, 7])[0]));
  assert.equal(bits(f.typeBTrapezoidal(2, 0.5)), bits(f.call('type_b_trapezoidal', [2, 0.5])[0]));
}
console.log(`wasm replay: ${count} fixture rows with equal bits`);
