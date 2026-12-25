/** Immutable C status kinds. GumError.status also includes the argument position. */
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3; NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
export class GumError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}
export type Values = ArrayLike<number>;
export type McSummary = Readonly<{ mean: number; standard_uncertainty: number; symmetric_low: number; symmetric_high: number; shortest_low: number; shortest_high: number }>;
export type McResult = Readonly<{ summary: McSummary; trials: number; batches: number; numerical_tolerance: number }>;
export type Budget = Readonly<{ y: number; combined_standard_uncertainty: number; effective_degrees_of_freedom: number; coverage_factor: number; expanded_uncertainty: number; c: readonly number[] }>;
/** The six derivative fields exposed by the numbered module ABI. */
export type Derivatives = Readonly<{ value: number; d_i: number; d_j: number; d_ii: number; d_ij: number; d_jj: number }>;
export type Sensitivity = Readonly<{ value: number; c: readonly number[] }>;
export type TypeA = Readonly<{ mean: number; standard_deviation: number; standard_uncertainty: number; degrees_of_freedom: number }>;
export type GumValidation = Readonly<{ d_low: number; d_high: number; delta: number; passed: boolean }>;
export type Contributions = Readonly<{ combined_standard_uncertainty: number; contributions: readonly number[] }>;
export type Shares = Readonly<{ combined_standard_uncertainty: number; shares: readonly number[] }>;
export type MultivariateSummary = Readonly<{ estimate: readonly number[]; covariance: readonly number[] }>;
/** An absent tolerance limit is undefined, null or NaN. */
export type Limit = number | null | undefined;
export type Limits = Readonly<{ lower: number; upper: number }>;
export type ConformityDecision = Readonly<{ decision: 'accept' | 'reject'; probability: number }>;
export type ScoreClass = 'satisfactory' | 'questionable' | 'unsatisfactory';
export type Equivalence = Readonly<{ d: number; u_d: number; expanded: number }>;
export type ChiSquare = Readonly<{ chi_square: number; degrees_of_freedom: number; p: number }>;
export type Consensus = Readonly<{ mean: number; standard_uncertainty: number; tau_squared: number }>;
export interface Functions {
  call(name: string, args: readonly (number | bigint)[]): readonly number[];
  normalCdf(z: number): number;
  normalQuantile(p: number): number;
  studentTCdf(t: number, nu: number): number;
  studentTQuantile(p: number, nu: number): number;
  coverageFactor(p: number, nu: number): number;
  expandedUncertainty(u_c: number, p: number, nu: number): number;
  coverageProbability(k: number, nu: number): number;
  typeBDegreesOfFreedom(relative_uncertainty: number): number;
  combinedStandardUncertainty(c: Values, u: Values): number;
  combinedStandardUncertaintyCorrelated(c: Values, u: Values, r: Values): number;
  combinedStandardUncertaintyCovariance(c: Values, v: Values): number;
  effectiveDegreesOfFreedom(c: Values, u: Values, nu: Values): number;
  uniformOpen(bits: bigint): number;
  mcSummary(p: number, values: Values): McSummary;
  sample(kind: number, a: number, b: number, c: number, seed: bigint): number;
  monteCarloFixed(model: number, p: number, seed: bigint, trials: number, distributions: Values): McSummary;
  monteCarloAdaptive(model: number, p: number, seed: bigint, capacity: number, significant_digits: number, distributions: Values): McResult;
  uncertaintyBudget(model: number, p: number, x: Values, u: Values, nu: Values, r: Values): Budget;
  sensitivityCoefficients(model: number, x: Values): Sensitivity;
  mixedDerivatives(model: number, i: number, j: number, x: Values): Derivatives;
  secondOrderStandardUncertainty(model: number, x: Values, u: Values): number;
  uncertaintyContributions(c: Values, u: Values): Contributions;
  contributionShares(c: Values, u: Values): Shares;
  relativeUncertaintyPowerModel(p: Values, x: Values, u: Values): number;
  outputCovariance(m: number, c: Values, v: Values): readonly number[];
  outputCorrelation(m: number, u_y: Values): readonly number[];
  coverageFactorTrapezoidal(p: number, beta: number): number;
  coverageProbabilityTrapezoidal(k: number, beta: number): number;
  coverageFactorArcsine(p: number): number;
  coverageRegionProbability(k: number, m: number): number;
  coverageRegionFactor(p: number, m: number): number;
  monteCarloFixedCorrelated(model: number, p: number, seed: bigint, trials: number, mean: Values, v: Values): McSummary;
  typeAEvaluation(values: Values): TypeA;
  typeACovarianceOfMeans(x: Values, y: Values): number;
  typeACorrelation(x: Values, y: Values): number;
  gumValidation(y: number, u_expanded: number, low: number, high: number, u_mc: number, significant_digits: number): GumValidation;
  mcMultivariateSummary(m: number, values: Values): MultivariateSummary;
  mcCoverageRegionFactor(m: number, p: number, estimate: Values, covariance: Values, values: Values): number;
  typeBRectangular(half_width: number): number;
  typeBTriangular(half_width: number): number;
  typeBArcsine(half_width: number): number;
  typeBTrapezoidal(half_width: number, beta: number): number;
  typeBCurvilinearTrapezoidal(half_width: number, d: number): number;
  conformityProbability(y: number, u: number, nu: number, lower: Limit, upper: Limit): number;
  nonconformanceProbability(y: number, u: number, nu: number, lower: Limit, upper: Limit): number;
  acceptanceLimits(lower: Limit, upper: Limit, u: number, min_probability: number): Limits;
  guardBandSimple(expanded_uncertainty: number, multiplier: number): number;
  acceptanceLimitsGuarded(lower: Limit, upper: Limit, w: number): Limits;
  conformityDecision(y: number, u: number, lower: Limit, upper: Limit, rule: 0 | 1 | 2, parameter: number): ConformityDecision;
  measurementCapabilityIndex(lower: number, upper: number, u: number): number;
  testUncertaintyRatio(lower: number, upper: number, expanded_uncertainty: number): number;
  consumerRisk(y0: number, u0: number, lower: Limit, upper: Limit, a_lower: Limit, a_upper: Limit, u_m: number): number;
  producerRisk(y0: number, u0: number, lower: Limit, upper: Limit, a_lower: Limit, a_upper: Limit, u_m: number): number;
  enNumber(x: number, expanded_u_x: number, x_ref: number, expanded_u_ref: number): number;
  zetaScore(x: number, u_x: number, x_ref: number, u_ref: number): number;
  zScore(x: number, assigned: number, sigma_pt: number): number;
  zPrimeScore(x: number, assigned: number, sigma_pt: number, u_assigned: number): number;
  scoreClass(score: number, kind: 0 | 1 | 2 | 3): ScoreClass;
  degreeOfEquivalence(x: number, u_x: number, x_ref: number, u_ref: number, covariance: number): Equivalence;
  pairwiseDegreeOfEquivalence(x_i: number, u_i: number, x_j: number, u_j: number): Equivalence;
  degreeOfEquivalenceToWeightedMean(values: Values, uncertainties: Values, i: number): Equivalence;
  consistencyChiSquare(values: Values, uncertainties: Values): ChiSquare;
  consensusDersimonianLaird(values: Values, uncertainties: Values): Consensus;
  consensusMandelPaule(values: Values, uncertainties: Values): Consensus;
}
export interface GumModule {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads the gum.wasm file packaged next to gum.js. */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<GumModule>;
