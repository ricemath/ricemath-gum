/** C status kinds; encoded statuses also contain the argument position. */
export const STATUS = Object.freeze({ OK: 0, INVALID_INPUT: 1, NO_VALUE: 2,
  NO_CONVERGENCE: 3, NULL_POINTER: 4, PANIC: 5, UNKNOWN_ERROR: 6, BAD_CALL: 100 });

/** An encoded C status and the module's input name and reason. */
export class GumError extends Error {
  /** @param {number} status @param {string} code @param {string} input @param {string} reason */
  constructor(status, code, input, reason) {
    super(`${code}${input ? ` (${input})` : ''}: ${reason}`);
    this.name = 'GumError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// A [] argument is prefixed by its length; a * argument consumes the remaining slots.
/** @type {ReadonlyArray<readonly [string, string, string]>} */
const members = [
  ['normalCdf', 'normal_cdf', 'z'],
  ['normalQuantile', 'normal_quantile', 'p'],
  ['studentTCdf', 'student_t_cdf', 't nu'],
  ['studentTQuantile', 'student_t_quantile', 'p nu'],
  ['coverageFactor', 'coverage_factor', 'p nu'],
  ['expandedUncertainty', 'expanded_uncertainty', 'u_c p nu'],
  ['coverageProbability', 'coverage_probability', 'k nu'],
  ['typeBDegreesOfFreedom', 'type_b_degrees_of_freedom', 'relative_uncertainty'],
  ['combinedStandardUncertainty', 'combined_standard_uncertainty', 'c[] u*'],
  ['combinedStandardUncertaintyCorrelated', 'combined_standard_uncertainty_correlated', 'c[] u[] r*'],
  ['combinedStandardUncertaintyCovariance', 'combined_standard_uncertainty_covariance', 'c[] v*'],
  ['effectiveDegreesOfFreedom', 'effective_degrees_of_freedom', 'c[] u[] nu*'],
  ['uniformOpen', 'uniform_open', 'bits'],
  ['mcSummary', 'mc_summary', 'p values*'],
  ['sample', 'sample', 'kind a b c seed'],
  ['monteCarloFixed', 'monte_carlo_fixed', 'model p seed trials distributions[]'],
  ['monteCarloAdaptive', 'monte_carlo_adaptive', 'model p seed capacity significant_digits distributions[]'],
  ['uncertaintyBudget', 'uncertainty_budget', 'model p x[] u[] nu[] r*'],
  ['sensitivityCoefficients', 'sensitivity_coefficients', 'model x*'],
  ['mixedDerivatives', 'mixed_derivatives', 'model i j x*'],
  ['secondOrderStandardUncertainty', 'second_order_standard_uncertainty', 'model x[] u*'],
  ['uncertaintyContributions', 'uncertainty_contributions', 'c[] u*'],
  ['contributionShares', 'contribution_shares', 'c[] u*'],
  ['relativeUncertaintyPowerModel', 'relative_uncertainty_power_model', 'p[] x[] u*'],
  ['outputCovariance', 'output_covariance', 'm c[] v*'],
  ['outputCorrelation', 'output_correlation', 'm u_y*'],
  ['coverageFactorTrapezoidal', 'coverage_factor_trapezoidal', 'p beta'],
  ['coverageProbabilityTrapezoidal', 'coverage_probability_trapezoidal', 'k beta'],
  ['coverageFactorArcsine', 'coverage_factor_arcsine', 'p'],
  ['coverageRegionProbability', 'coverage_region_probability', 'k m'],
  ['coverageRegionFactor', 'coverage_region_factor', 'p m'],
  ['monteCarloFixedCorrelated', 'monte_carlo_fixed_correlated', 'model p seed trials mean[] v*'],
  ['typeAEvaluation', 'type_a_evaluation', 'values*'],
  ['typeACovarianceOfMeans', 'type_a_covariance_of_means', 'x[] y*'],
  ['typeACorrelation', 'type_a_correlation', 'x[] y*'],
  ['gumValidation', 'gum_validation', 'y u_expanded low high u_mc significant_digits'],
  ['mcMultivariateSummary', 'mc_multivariate_summary', 'm values*'],
  ['mcCoverageRegionFactor', 'mc_coverage_region_factor', 'm p estimate[] covariance[] values*'],
  ['typeBRectangular', 'type_b_rectangular', 'half_width'],
  ['typeBTriangular', 'type_b_triangular', 'half_width'],
  ['typeBArcsine', 'type_b_arcsine', 'half_width'],
  ['typeBTrapezoidal', 'type_b_trapezoidal', 'half_width beta'],
  ['typeBCurvilinearTrapezoidal', 'type_b_curvilinear_trapezoidal', 'half_width d'],
  ['conformityProbability', 'conformity_probability', 'y u nu lower upper'],
  ['nonconformanceProbability', 'nonconformance_probability', 'y u nu lower upper'],
  ['acceptanceLimits', 'acceptance_limits', 'lower upper u min_probability'],
  ['guardBandSimple', 'guard_band_simple', 'expanded_uncertainty multiplier'],
  ['acceptanceLimitsGuarded', 'acceptance_limits_guarded', 'lower upper w'],
  ['conformityDecision', 'conformity_decision', 'y u lower upper rule parameter'],
  ['measurementCapabilityIndex', 'measurement_capability_index', 'lower upper u'],
  ['testUncertaintyRatio', 'test_uncertainty_ratio', 'lower upper expanded_uncertainty'],
  ['consumerRisk', 'consumer_risk', 'y0 u0 lower upper a_lower a_upper u_m'],
  ['producerRisk', 'producer_risk', 'y0 u0 lower upper a_lower a_upper u_m'],
  ['enNumber', 'en_number', 'x expanded_u_x x_ref expanded_u_ref'],
  ['zetaScore', 'zeta_score', 'x u_x x_ref u_ref'],
  ['zScore', 'z_score', 'x assigned sigma_pt'],
  ['zPrimeScore', 'z_prime_score', 'x assigned sigma_pt u_assigned'],
  ['scoreClass', 'score_class', 'score kind'],
  ['degreeOfEquivalence', 'degree_of_equivalence', 'x u_x x_ref u_ref covariance'],
  ['pairwiseDegreeOfEquivalence', 'pairwise_degree_of_equivalence', 'x_i u_i x_j u_j'],
  ['degreeOfEquivalenceToWeightedMean', 'degree_of_equivalence_to_weighted_mean', 'values[] uncertainties[] i'],
  ['consistencyChiSquare', 'consistency_chi_square', 'values[] uncertainties*'],
  ['consensusDersimonianLaird', 'consensus_dersimonian_laird', 'values[] uncertainties*'],
  ['consensusMandelPaule', 'consensus_mandel_paule', 'values[] uncertainties*'],
];
const summaryFields = 'mean standard_uncertainty symmetric_low symmetric_high shortest_low shortest_high';
/** @param {string} fields @param {readonly number[]} values */
function record(fields, values) {
  return Object.freeze(Object.fromEntries(fields.split(' ').map((key, i) => [key, values[i]])));
}
/** @param {string} name @param {readonly number[]} v @param {unknown[]} args */
function result(name, v, args) {
  switch (name) {
    case 'mc_summary': case 'monte_carlo_fixed': case 'monte_carlo_fixed_correlated':
      return record(summaryFields, v);
    case 'monte_carlo_adaptive':
      return Object.freeze({ summary: record(summaryFields, v), trials: v[6], batches: v[7], numerical_tolerance: v[8] });
    case 'uncertainty_budget':
      return Object.freeze({ ...record('y combined_standard_uncertainty effective_degrees_of_freedom coverage_factor expanded_uncertainty', v), c: Object.freeze(v.slice(5)) });
    case 'sensitivity_coefficients': return Object.freeze({ value: v[0], c: Object.freeze(v.slice(1)) });
    case 'mixed_derivatives': return record('value d_i d_j d_ii d_ij d_jj', v);
    case 'type_a_evaluation': return record('mean standard_deviation standard_uncertainty degrees_of_freedom', v);
    case 'gum_validation': return Object.freeze({ ...record('d_low d_high delta', v), passed: v[3] !== 0 });
    case 'uncertainty_contributions': return Object.freeze({ combined_standard_uncertainty: v[0], contributions: Object.freeze(v.slice(1)) });
    case 'contribution_shares': return Object.freeze({ combined_standard_uncertainty: v[0], shares: Object.freeze(v.slice(1)) });
    case 'mc_multivariate_summary': {
      const m = Number(args[0]);
      return Object.freeze({ estimate: Object.freeze(v.slice(0, m)), covariance: Object.freeze(v.slice(m)) });
    }
    case 'acceptance_limits': case 'acceptance_limits_guarded': return record('lower upper', v);
    case 'conformity_decision': return Object.freeze({ decision: v[0] === 0 ? 'accept' : 'reject', probability: v[1] });
    case 'score_class': return ['satisfactory', 'questionable', 'unsatisfactory'][v[0]];
    case 'degree_of_equivalence': case 'pairwise_degree_of_equivalence': case 'degree_of_equivalence_to_weighted_mean':
      return record('d u_d expanded', v);
    case 'consistency_chi_square': return record('chi_square degrees_of_freedom p', v);
    case 'consensus_dersimonian_laird': case 'consensus_mandel_paule': return record('mean standard_uncertainty tau_squared', v);
    case 'output_covariance': case 'output_correlation': return v;
    default: return v[0];
  }
}

/** Round numbers, also inside arrays, to single precision; other values stay.
 * @param {unknown} value @returns {unknown} */
function single(value) {
  if (typeof value === 'number') return Math.fround(value);
  if (Array.isArray(value) || ArrayBuffer.isView(value)) return Array.from(/** @type {ArrayLike<number>} */ (value), Math.fround);
  return value;
}
/** Split an exact number (a bigint or { num, den } with bigint parts) into two 64-bit integers.
 * @param {unknown} value @param {string} input @returns {[bigint, bigint]} */
function exactParts(value, input) {
  /** @param {unknown} part */
  const part = part => {
    if (typeof part !== 'bigint') throw new GumError(STATUS.BAD_CALL, 'bad_call', input, 'an exact number is a bigint or { num, den } with bigint parts');
    if (part < -(2n ** 63n) || part >= 2n ** 63n) throw new GumError(STATUS.INVALID_INPUT, 'invalid_input', input, 'integer outside the range of a 64-bit integer');
    return part;
  };
  if (typeof value === 'bigint') return [part(value), 1n];
  if (value !== null && typeof value === 'object' && 'num' in value && 'den' in value) return [part(value.num), part(value.den)];
  return [part(value), 1n];
}

// @generated by tools/gen_wasm_number_forms.py: begin
/** Members that also have an F32 form (rounded to single precision). */
const f32Forms = Object.freeze([
  'normalCdf',
  'normalQuantile',
  'studentTCdf',
  'studentTQuantile',
  'coverageFactor',
  'expandedUncertainty',
  'coverageProbability',
  'typeBDegreesOfFreedom',
  'combinedStandardUncertainty',
  'combinedStandardUncertaintyCorrelated',
  'combinedStandardUncertaintyCovariance',
  'effectiveDegreesOfFreedom',
  'uniformOpen',
  'mcSummary',
  'sample',
  'monteCarloFixed',
  'monteCarloAdaptive',
  'uncertaintyBudget',
  'sensitivityCoefficients',
  'mixedDerivatives',
  'secondOrderStandardUncertainty',
  'uncertaintyContributions',
  'contributionShares',
  'relativeUncertaintyPowerModel',
  'outputCovariance',
  'outputCorrelation',
  'coverageFactorTrapezoidal',
  'coverageProbabilityTrapezoidal',
  'coverageFactorArcsine',
  'coverageRegionProbability',
  'coverageRegionFactor',
  'monteCarloFixedCorrelated',
  'typeAEvaluation',
  'typeACovarianceOfMeans',
  'typeACorrelation',
  'gumValidation',
  'mcMultivariateSummary',
  'mcCoverageRegionFactor',
  'typeBRectangular',
  'typeBTriangular',
  'typeBArcsine',
  'typeBTrapezoidal',
  'typeBCurvilinearTrapezoidal',
  'conformityProbability',
  'nonconformanceProbability',
  'acceptanceLimits',
  'guardBandSimple',
  'acceptanceLimitsGuarded',
  'conformityDecision',
  'measurementCapabilityIndex',
  'testUncertaintyRatio',
  'consumerRisk',
  'producerRisk',
  'enNumber',
  'zetaScore',
  'zScore',
  'zPrimeScore',
  'degreeOfEquivalence',
  'pairwiseDegreeOfEquivalence',
  'degreeOfEquivalenceToWeightedMean',
  'consistencyChiSquare',
  'consensusDersimonianLaird',
  'consensusMandelPaule',
]);
/** Ratio forms in the order of the form number: member, C name, argument kinds, result. */
const ratioForms = Object.freeze([
  ['normalCdfRatio', 'normal_cdf', 'r', 1],
  ['normalQuantileRatio', 'normal_quantile', 'r', 1],
  ['studentTCdfRatio', 'student_t_cdf', 'rr', 1],
  ['studentTQuantileRatio', 'student_t_quantile', 'rr', 1],
  ['coverageFactorRatio', 'coverage_factor', 'rr', 1],
  ['expandedUncertaintyRatio', 'expanded_uncertainty', 'rrr', 1],
  ['coverageProbabilityRatio', 'coverage_probability', 'rr', 1],
  ['typeBDegreesOfFreedomRatio', 'type_b_degrees_of_freedom', 'r', 1],
  ['coverageFactorTrapezoidalRatio', 'coverage_factor_trapezoidal', 'rr', 1],
  ['coverageProbabilityTrapezoidalRatio', 'coverage_probability_trapezoidal', 'rr', 1],
  ['coverageFactorArcsineRatio', 'coverage_factor_arcsine', 'r', 1],
  ['coverageRegionProbabilityRatio', 'coverage_region_probability', 'rn', 1],
  ['coverageRegionFactorRatio', 'coverage_region_factor', 'rn', 1],
  ['typeBRectangularRatio', 'type_b_rectangular', 'r', 1],
  ['typeBTriangularRatio', 'type_b_triangular', 'r', 1],
  ['typeBArcsineRatio', 'type_b_arcsine', 'r', 1],
  ['typeBTrapezoidalRatio', 'type_b_trapezoidal', 'rr', 1],
  ['typeBCurvilinearTrapezoidalRatio', 'type_b_curvilinear_trapezoidal', 'rr', 1],
  ['conformityProbabilityRatio', 'conformity_probability', 'rrrrr', 1],
  ['nonconformanceProbabilityRatio', 'nonconformance_probability', 'rrrrr', 1],
  ['acceptanceLimitsRatio', 'acceptance_limits', 'rrrr', 2],
  ['guardBandSimpleRatio', 'guard_band_simple', 'rr', 'exact'],
  ['acceptanceLimitsGuardedRatio', 'acceptance_limits_guarded', 'rrr', 2],
  ['measurementCapabilityIndexRatio', 'measurement_capability_index', 'rrr', 'exact'],
  ['testUncertaintyRatioRatio', 'test_uncertainty_ratio', 'rrr', 'exact'],
  ['consumerRiskRatio', 'consumer_risk', 'rrrrrrr', 1],
  ['producerRiskRatio', 'producer_risk', 'rrrrrrr', 1],
  ['enNumberRatio', 'en_number', 'rrrr', 1],
  ['zetaScoreRatio', 'zeta_score', 'rrrr', 1],
  ['zScoreRatio', 'z_score', 'rrr', 'exact'],
  ['zPrimeScoreRatio', 'z_prime_score', 'rrrr', 1],
  ['degreeOfEquivalenceRatio', 'degree_of_equivalence', 'rrrrr', 3],
  ['pairwiseDegreeOfEquivalenceRatio', 'pairwise_degree_of_equivalence', 'rrrr', 3],
]);
// @generated by tools/gen_wasm_number_forms.py: end

/** File name of the module packaged next to this file. */
const packagedModule = 'gum.wasm';

/** Read the packaged module: node:fs for a file: URL (Node), fetch otherwise (browser).
 * @returns {Promise<ArrayBuffer | ArrayBufferView>}
 */
async function packagedBytes() {
  const url = new URL(packagedModule, import.meta.url);
  if (url.protocol === 'file:') {
    // Specifiers in variables keep browser bundlers from resolving the Node modules.
    const fsName = 'node:fs/promises', urlName = 'node:url';
    const [{ readFile }, { fileURLToPath }] = await Promise.all([import(fsName), import(urlName)]);
    return /** @type {Promise<ArrayBufferView>} */ (readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: HTTP ${response.status}`);
  return response.arrayBuffer();
}

/** Load caller-supplied bytes or a compiled module; with no argument, the packaged gum.wasm.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 * @returns {Promise<import('./gum.js').GumModule>}
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  const bytes = ArrayBuffer.isView(source) ? new Uint8Array(source.buffer, source.byteOffset, source.byteLength) : source;
  const module = bytes instanceof WebAssembly.Module ? bytes : await WebAssembly.compile(bytes);
  const instance = await WebAssembly.instantiate(module, {});
  const exports = instance.exports;
  const memory = /** @type {WebAssembly.Memory} */ (exports.memory);
  /** @param {string} name @param {number[]} args */
  function invoke(name, ...args) {
    return /** @type {(...a: number[]) => number} */ (exports[`rm_gum_wasm_${name}`])(...args) >>> 0;
  }
  /** @param {number} ptr */
  function string(ptr) {
    const bytes = new Uint8Array(memory.buffer);
    let end = ptr;
    while (bytes[end] !== 0 && end < bytes.length) end++;
    return new TextDecoder().decode(bytes.subarray(ptr, end));
  }
  const count = invoke('function_count');
  const functionNames = Object.freeze(Array.from({ length: count }, (_, i) => string(invoke('function_name', i))));
  /** Write the arguments, run an export and throw the error of a bad status.
   * @param {string} exportName @param {number} number @param {readonly (number | bigint)[]} args */
  function transfer(exportName, number, args) {
    if (args.length > 16777216) throw new GumError(STATUS.BAD_CALL, 'bad_call', '', 'too many arguments');
    const ptr = invoke('args', args.length);
    const view = new DataView(memory.buffer);
    args.forEach((v, i) => {
      if (typeof v === 'bigint') view.setBigUint64(ptr + 8 * i, BigInt.asUintN(64, v), true);
      else view.setFloat64(ptr + 8 * i, v, true);
    });
    const status = invoke(exportName, number);
    if (status !== STATUS.OK) {
      const detail = invoke('error_ptr');
      const code = string(invoke('status_name', status));
      throw new GumError(status, code, string(detail + 48), string(detail + 80));
    }
  }
  /** @param {string} name @param {readonly (number | bigint)[]} args @param {boolean} single */
  function call(name, args, single) {
    const number = functionNames.indexOf(name);
    if (number < 0) throw new GumError(STATUS.BAD_CALL, 'bad_call', '', `unknown function: ${name}`);
    transfer(single ? 'call_f32' : 'call', number, args);
    const start = invoke('result_ptr');
    const length = invoke('result_len');
    return Object.freeze(Array.from(new Float64Array(memory.buffer, start, length)));
  }
  /** Call a ratio form; an exact result is { num, den }, another result is a number or a record.
   * @param {number} form @param {readonly (number | bigint)[]} slots @param {string} name @param {unknown[]} args @param {string | number} out */
  function callRatio(form, slots, name, args, out) {
    transfer('call_ratio', form, slots);
    const start = invoke('result_ptr');
    if (out === 'exact') {
      const view = new DataView(memory.buffer);
      return Object.freeze({ num: view.getBigInt64(start, true), den: view.getBigInt64(start + 8, true) });
    }
    return result(name, Array.from(new Float64Array(memory.buffer, start, Number(out))), args);
  }
  /** @param {boolean} single */
  function precision(single) {
    /** @type {Record<string, any>} */
    const functions = { call: (/** @type {string} */ name, /** @type {readonly (number | bigint)[]} */ args) => call(name, args, single) };
    for (const [member, name, schema] of members) {
      const names = schema.split(' ');
      /** @param {...unknown} args */
      functions[member] = (...args) => {
        if (args.length !== names.length) throw new GumError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
        /** @type {(number | bigint)[]} */
        const slots = [];
        names.forEach((arg, i) => {
          const value = args[i];
          if (arg.endsWith('[]') || arg.endsWith('*')) {
            const values = /** @type {ArrayLike<number>} */ (value);
            if (arg.endsWith('[]')) slots.push(arg === 'distributions[]' ? values.length / 4 : values.length);
            for (let j = 0; j < values.length; j++) slots.push(values[j]);
          } else slots.push(/** @type {number | bigint} */ (value ?? NaN));
        });
        return result(name, call(name, slots, single), args);
      };
    }
    return functions;
  }
  const f64 = precision(false), f32 = precision(true);
  for (const member of f32Forms) {
    for (const target of [f64, f32]) {
      target[`${member}F32`] = (/** @type {unknown[]} */ ...args) =>
        /** @type {(...a: unknown[]) => unknown} */ (f32[member])(...args.map(single));
    }
  }
  ratioForms.forEach(([member, name, kinds, out], form) => {
    const inputs = /** @type {string[]} */ ((members.find(m => m[1] === name) ?? ['', '', ''])[2].split(' '));
    for (const target of [f64, f32]) {
      target[member] = (/** @type {unknown[]} */ ...args) => {
        if (args.length !== kinds.length) throw new GumError(STATUS.BAD_CALL, 'bad_call', '', 'wrong argument count');
        /** @type {(number | bigint)[]} */
        const slots = [];
        for (let i = 0; i < kinds.length; i++) {
          if (kinds[i] === 'r') slots.push(...exactParts(args[i], inputs[i] ?? ''));
          else slots.push(/** @type {number} */ (args[i] ?? NaN));
        }
        return callRatio(form, slots, name, args, out);
      };
    }
  });
  Object.freeze(f64);
  Object.freeze(f32);
  return { version: string(invoke('version')), exports, functionNames,
    f64: /** @type {import('./gum.js').Functions} */ (/** @type {unknown} */ (f64)),
    f32: /** @type {import('./gum.js').Functions} */ (/** @type {unknown} */ (f32)) };
}
