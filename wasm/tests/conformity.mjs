// Given the reference files of tests/data, when the module runs each row, then the values agree with
// the tolerance of the Rust test, and an invalid input gives a GumError that names the input.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { load, GumError } from '../js/gum.js';

const m = await load(await readFile(process.argv[2] ?? 'target/wasm/ricemath_gum_wasm.wasm'));
const f = m.f64;
const number = text => (text === 'inf' ? Infinity : text === '-inf' ? -Infinity : Number(text));
const list = (text, sep) => (text === '-' ? [] : text.split(sep).map(number));
const rows = async name => (await readFile(`tests/data/${name}.tsv`, 'utf8')).split('\n')
  .filter(l => l !== '' && !l.startsWith('#') && !l.startsWith('function\t')).map(l => l.split('\t'));
const close = (got, want, tol, relative) =>
  Object.is(got, want) || Math.abs(got - want) <= (relative ? tol * Math.abs(want) : tol);
const matches = (error, want) => {
  assert.ok(error instanceof GumError, `not a GumError: ${error}`);
  if (want === 'NoValue') return error.code === 'no_value';
  return error.code === 'invalid_input' && error.input === want.replace('InvalidInput:', '');
};
let values = 0, errors = 0;

// Conformity rows: fn, args, error, O, X, mode, tol f64, tol f32.
const conformity = {
  conformity_probability: a => [f.conformityProbability(...a)],
  nonconformance_probability: a => [f.nonconformanceProbability(...a)],
  acceptance_limits: a => Object.values(f.acceptanceLimits(...a)),
  guard_band_simple: a => [f.guardBandSimple(...a)],
  acceptance_limits_guarded: a => Object.values(f.acceptanceLimitsGuarded(...a)),
  decision: a => { const r = f.conformityDecision(a[0], a[1], a[2], a[3], a[4], a[5]); return [r.decision === 'accept' ? 'A' : 'R', r.probability]; },
  measurement_capability_index: a => [f.measurementCapabilityIndex(...a)],
  test_uncertainty_ratio: a => [f.testUncertaintyRatio(...a)],
  consumer_risk: a => [f.consumerRisk(...a)],
  producer_risk: a => [f.producerRisk(...a)],
};
for (const row of await rows('conformity')) {
  const [name, args, error, o, , mode, tol] = row;
  const a = list(args, ' ');
  if (error !== '-') {
    errors++;
    const want = error === 'NoValue' ? error : `InvalidInput:${error}`;
    assert.throws(() => conformity[name](a), e => matches(e, want), row.join(' '));
    continue;
  }
  values++;
  const got = conformity[name](a);
  const want = o.split(',');
  assert.equal(got.length, want.length, row.join(' '));
  want.forEach((w, i) => {
    if (typeof got[i] === 'string') assert.equal(got[i], w, row.join(' '));
    else assert.ok(close(got[i], number(w), Number(tol), mode === 'rel'), `${row.join(' ')}: got ${got[i]}`);
  });
}
assert.ok(values >= 60 && errors >= 20, `${values} ${errors}`);

// Comparison rows: function, variant, p, q, i, error, o. Relative 1e-12; zero values within 1e-14.
const triple = r => Object.values(r);
const comparison = {
  en_number: (v, p) => [f.enNumber(...p)],
  zeta_score: (v, p) => [f.zetaScore(...p)],
  z_score: (v, p) => [f.zScore(...p)],
  z_prime_score: (v, p) => [f.zPrimeScore(...p)],
  score_class: (v, p) => [['satisfactory', 'questionable', 'unsatisfactory'].indexOf(f.scoreClass(p[0], ['En', 'Zeta', 'Z', 'ZPrime'].indexOf(v)))],
  degree_of_equivalence: (v, p) => triple(f.degreeOfEquivalence(...p)),
  pairwise_degree_of_equivalence: (v, p) => triple(f.pairwiseDegreeOfEquivalence(...p)),
  degree_of_equivalence_to_weighted_mean: (v, p, q, i) => triple(f.degreeOfEquivalenceToWeightedMean(p, q, i)),
  consistency_chi_square: (v, p, q) => triple(f.consistencyChiSquare(p, q)),
  consensus_dersimonian_laird: (v, p, q) => triple(f.consensusDersimonianLaird(p, q)),
  consensus_mandel_paule: (v, p, q) => triple(f.consensusMandelPaule(p, q)),
};
let ok = 0, bad = 0;
for (const row of await rows('comparison')) {
  const [name, variant, p, q, i, error, o] = row;
  const run = () => comparison[name](variant, list(p, ','), list(q, ','), Number(i));
  if (error !== '-') {
    bad++;
    assert.throws(run, e => matches(e, error), row.join(' '));
    continue;
  }
  ok++;
  const got = run();
  const want = list(o, ',');
  assert.equal(got.length, want.length, row.join(' '));
  want.forEach((w, k) => {
    if (w === 0) assert.ok(Math.abs(got[k]) <= 1e-14, row.join(' '));
    else if (name === 'consistency_chi_square' && got[k] < 1e-30) assert.ok(w < 1e-29, row.join(' '));
    else assert.ok(close(got[k], w, 1e-12, true), `${row.join(' ')}: got ${got[k]}`);
  });
}
assert.ok(ok > 400 && bad >= 24, `${ok} ${bad}`);
// An absent limit is undefined, null or NaN.
assert.ok(close(f.conformityProbability(0, 1, Infinity, undefined, 2), f.conformityProbability(0, 1, Infinity, -Infinity, 2), 0, false));
// An invalid input names the input.
assert.throws(() => f.conformityProbability(0, -1, Infinity, -2, 2), e => matches(e, 'InvalidInput:u'));
assert.throws(() => f.consensusMandelPaule([1], [1]), e => matches(e, 'InvalidInput:values'));
console.log(`wasm conformity and comparison: ${values + ok} rows, ${errors + bad} error rows`);
