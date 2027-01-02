// Given the number forms of docs/number-forms.tsv, when each form of each function is called with the example of the
// list, then the result equals the plain function (F32) or the plain function within 1e-12 (Ratio, exact or rounded);
// a form of the list that is missing here is named on the page. Run after the gate built the module:
//   node --test wasm/tests/forms.mjs [module.wasm]
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { test } from 'node:test';
import { GumError, load } from '../js/gum.js';

const read = name => readFile(new URL(name, import.meta.url), 'utf8');
const rows = (await read('../../docs/number-forms.tsv')).trim().split('\n').slice(1).map(l => l.split('\t'));
const header = await read('../../capi/include/ricemath_gum.h');
const page = await read('../js/README.md');
const module = await load(await readFile(process.argv.find(a => a.endsWith('.wasm')) ?? 'target/wasm/ricemath_gum_wasm.wasm'));
const { f64, f32 } = module;
const camel = name => name.replace(/_(\w)/g, (_, c) => c.toUpperCase());
const forms = rows.map(([, name, , single, , ratio, , , example, reason]) => ({ name, member: camel(name), single, ratio, example, reason: reason ?? '' }));

// Arguments for the functions whose row has no example that JavaScript can use (a model, a seed or an output buffer).
const given = {
  uncertaintyBudget: [0, 0.95, [1, 2], [0.1, 0.2], [Infinity, Infinity], [1, 0, 0, 1]],
  sensitivityCoefficients: [0, [1, 2]],
  mixedDerivatives: [1, 0, 1, [1, 2]],
  monteCarloFixed: [0, 0.95, 1n, 1000, [0, 2, 0.1, 0]],
  monteCarloFixedCorrelated: [0, 0.95, 1n, 1000, [1, 2], [1, 0, 0, 1]],
  monteCarloAdaptive: [0, 0.95, 1n, 200000, 2, [0, 2, 0.1, 0]],
  uniformOpen: [1n << 63n],
  sample: [0, 0, 1, 0, 1n],
  secondOrderStandardUncertainty: [2, [1, 2], [0.1, 0.2]],
  mcSummary: [0.95, [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]],
  mcMultivariateSummary: [1, [0, 2, 1, 3]],
  mcCoverageRegionFactor: [1, 0.5, [1], [2], [0, 2, 1, 3]],
  conformityDecision: [1.9, 0.5, -2, 2, 0, 0.5],
  outputCovariance: [1, [1], [1]],
  outputCorrelation: [1, [1]],
  uncertaintyContributions: [[1, 2], [0.1, 0.2]],
  contributionShares: [[1, 2], [0.1, 0.2]],
};

/** Read the example of a row as JavaScript arguments, or undefined when it has an output buffer or no value. */
function plainArguments(example) {
  if (!example || example.includes('&mut') || example.includes('Decision')) return undefined;
  const out = [];
  for (const token of example.match(/&\[[^\]]*\](?:; ?\d+)?|[^,\s][^,]*/g) ?? []) {
    const list = token.match(/^&\[(.*?)(?:; ?(\d+))?\]$/);
    const number = text => Number(text.replace(/_(f64|f32|u32|usize)$/, '').replaceAll('_', ''));
    if (list) {
      const items = list[1].split(',').map(t => number(t.trim()));
      out.push(list[2] ? Array(Number(list[2])).fill(items[0]) : items);
    } else out.push(number(token.trim()));
  }
  return out;
}
/** Write a decimal number of the list as the exact number that it names. */
function exact(value) {
  const text = String(value);
  const [mantissa, exponent = '0'] = text.split('e');
  const [whole, fraction = ''] = mantissa.split('.');
  let num = BigInt(whole + fraction);
  let den = 10n ** BigInt(fraction.length);
  const power = Number(exponent);
  if (power >= 0) num *= 10n ** BigInt(power);
  else den *= 10n ** BigInt(-power);
  const divide = (a, b) => (b === 0n ? a : divide(b, a % b));
  const g = divide(num < 0n ? -num : num, den) || 1n;
  return den / g === 1n ? num / g : { num: num / g, den: den / g };
}
const near = (actual, expected, label) => {
  assert.ok(Math.abs(actual - expected) <= 1e-12 * Math.max(1, Math.abs(expected)), `${label}: ${actual} and ${expected}`);
};
function same(actual, expected, label) {
  if (typeof expected === 'number') near(actual, expected, label);
  else for (const key of Object.keys(expected)) same(actual[key], expected[key], `${label}.${key}`);
}
const argumentsOf = ({ member, example }) => given[member] ?? plainArguments(example);

test('each form of the list is in the module, or the page says why it is not', () => {
  for (const form of forms) {
    const present = form.member in f64;
    if (!present) {
      assert.ok(/^(batch|force_scalar)|_batch$/.test(form.name) || !/\b(rm_gum_)/.test(form.name), form.name);
      continue;
    }
    const hasF32 = form.single !== '-' && !form.reason.startsWith('withdrawn');
    assert.equal(`${form.member}F32` in f64, hasF32, `${form.member}F32`);
    assert.equal(`${form.member}F32` in f32, hasF32, `${form.member}F32 in f32`);
    const hasRatio = form.ratio !== '-' && header.includes(`rm_gum_${form.name}_ratio(`);
    assert.equal(`${form.member}Ratio` in f64, hasRatio, `${form.member}Ratio`);
    if (!hasF32) assert.ok(page.includes(`\`${form.member}\``), `${form.member} has no F32 form and the page does not name it`);
    if (!hasRatio) assert.ok(page.includes(`\`${form.member}\``), `${form.member} has no Ratio form and the page does not name it`);
  }
});

test('each F32 form gives the result of the plain function on single precision numbers', () => {
  for (const form of forms.filter(f => `${f.member}F32` in f64)) {
    const args = argumentsOf(form);
    assert.ok(args, `no example for ${form.member}`);
    const result = f64[`${form.member}F32`](...args);
    assert.deepEqual(result, f32[form.member](...args.map(a => (typeof a === 'number' ? Math.fround(a) : a))), form.member);
    if (typeof result === 'number') assert.equal(result, Math.fround(result), `${form.member} is single precision`);
  }
});

test('each Ratio form gives the result of the plain function, with bigint and { num, den } arguments', () => {
  let count = 0;
  for (const form of forms.filter(f => `${f.member}Ratio` in f64)) {
    const args = plainArguments(form.example);
    assert.ok(args, `no example for ${form.member}`);
    const inputs = header.match(new RegExp(`rm_gum_${form.name}_ratio\\(([^;]*)\\);`))[1].split(', ').slice(0, -2);
    const converted = args.map((a, i) => (inputs[i].startsWith('rm_ratio') ? exact(a) : a));
    const expected = f64[form.member](...args);
    const actual = f64[`${form.member}Ratio`](...converted);
    if (form.ratio === 'exact') {
      assert.equal(typeof actual.num, 'bigint', `${form.member} gives { num, den }`);
      near(Number(actual.num) / Number(actual.den), expected, form.member);
    } else same(actual, expected, form.member);
    assert.deepEqual(f32[`${form.member}Ratio`](...converted), actual, `${form.member} on f32`);
    count++;
  }
  assert.equal(count, 33);
});

test('a ratio of the result and the inputs is exact, also with mixed bigint and { num, den }', () => {
  assert.deepEqual(f64.zScoreRatio(12n, { num: 10n, den: 1n }, { num: 1n, den: 2n }), { num: 4n, den: 1n });
  assert.deepEqual(f64.zScoreRatio(-3n, 1n, 2n), { num: -2n, den: 1n });
  assert.deepEqual(f64.zScoreRatio({ num: 1n, den: 3n }, 0n, { num: 1n, den: 2n }), { num: 2n, den: 3n });
});

test('2^53 + 1 is an error for a rounded form and exact for an exact form', () => {
  const big = 2n ** 53n + 1n;
  assert.throws(() => f64.normalCdfRatio(big), error => error instanceof GumError && error.code === 'invalid_input');
  assert.throws(() => f64.coverageFactorRatio({ num: 1n, den: 2n }, big), GumError);
  assert.deepEqual(f64.zScoreRatio(big, 0n, 1n), { num: big, den: 1n });
});

test('a denominator of 0, a bigint outside 64 bits and a wrong argument type are errors', () => {
  assert.throws(() => f64.normalCdfRatio({ num: 1n, den: 0n }), error => error instanceof GumError && error.code === 'invalid_input');
  assert.throws(() => f64.normalCdfRatio(2n ** 63n), error => error instanceof GumError && error.input === 'z');
  assert.throws(() => f64.normalCdfRatio(-(2n ** 63n) - 1n), GumError);
  assert.throws(() => f64.normalCdfRatio({ num: 2n ** 64n, den: 1n }), GumError);
  assert.throws(() => f64.normalCdfRatio(1), error => error instanceof GumError && error.code === 'bad_call');
  assert.throws(() => f64.normalCdfRatio(), error => error instanceof GumError && error.code === 'bad_call');
  assert.equal(f64.normalCdfRatio(-(2n ** 63n)), 0);
});

test('a value above the range of f32 is rounded to infinity, which the core refuses', () => {
  assert.throws(() => f64.typeBRectangularF32(1e40), GumError);
  assert.equal(f64.typeBRectangularF32(1), Math.fround(1 / Math.sqrt(3)));
  assert.equal(f64.normalCdfF32(0.1), f32.normalCdf(Math.fround(0.1)));
});
