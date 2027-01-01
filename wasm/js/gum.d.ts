/** Immutable C status kinds. GumError.status also includes the argument position. */
/** Binding contract: STATUS
 * Dimensionless exact status kinds 0..6 and BAD_CALL 100; immutable constants, no errors.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export const STATUS: Readonly<{ OK: 0; INVALID_INPUT: 1; NO_VALUE: 2; NO_CONVERGENCE: 3; NULL_POINTER: 4; PANIC: 5; UNKNOWN_ERROR: 6; BAD_CALL: 100 }>;
/** Binding contract: GumError
 * Dimensionless encoded status; code/input/reason are text. Constructor copies its four arguments; no numeric calculation. Error fields describe failed calls.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export class GumError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}
/** Binding contract: Values
 * ArrayLike of input-unit numbers; f32 rounds inputs before calculation. Wrappers copy inputs; the caller array is unchanged. Numerical domains belong to the called function.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type Values = ArrayLike<number>;
/** Binding contract: McSummary
 * mean, standard_uncertainty and interval endpoints have output units; nonnegative deviation and ordered endpoints. Returned record is separate from inputs.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type McSummary = Readonly<{ mean: number; standard_uncertainty: number; symmetric_low: number; symmetric_high: number; shortest_low: number; shortest_high: number }>;
/** Binding contract: McResult
 * summary/tolerance have output units; trials/batches are dimensionless counts. Adaptive success has positive tolerance and at least two batches.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type McResult = Readonly<{ summary: McSummary; trials: number; batches: number; numerical_tolerance: number }>;
/** Binding contract: Budget
 * y and uncertainties have output units; degrees of freedom and coverage factor are dimensionless; c has output/input units. Caller inputs are copied.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type Budget = Readonly<{ y: number; combined_standard_uncertainty: number; effective_degrees_of_freedom: number; coverage_factor: number; expanded_uncertainty: number; c: readonly number[] }>;
/** The six derivative fields exposed by the numbered module ABI. */
/** Binding contract: Derivatives
 * value has output units; derivatives divide those units by differentiated input units. Six returned fields are ABI outputs, separate from inputs.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type Derivatives = Readonly<{ value: number; d_i: number; d_j: number; d_ii: number; d_ij: number; d_jj: number }>;
/** Binding contract: Sensitivity
 * value has output units; c has output/input units. Separate returned coefficient array; model ID chooses the declared built-in model.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type Sensitivity = Readonly<{ value: number; c: readonly number[] }>;
/** Binding contract: TypeA
 * mean, standard_deviation and standard_uncertainty have observation units; degrees_of_freedom is dimensionless n-1. Input observations are copied.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type TypeA = Readonly<{ mean: number; standard_deviation: number; standard_uncertainty: number; degrees_of_freedom: number }>;
/** Binding contract: GumValidation
 * d_low, d_high and delta have output units; passed is boolean. Endpoint differences are compared to delta; returned record is separate.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type GumValidation = Readonly<{ d_low: number; d_high: number; delta: number; passed: boolean }>;
/** Binding contract: Contributions
 * combined_standard_uncertainty and contributions have output units. Returned array is separate from caller inputs.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type Contributions = Readonly<{ combined_standard_uncertainty: number; contributions: readonly number[] }>;
/** Binding contract: Shares
 * combined_standard_uncertainty has output units; shares are dimensionless variance fractions. Returned array is separate from caller inputs.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type Shares = Readonly<{ combined_standard_uncertainty: number; shares: readonly number[] }>;
/** Binding contract: MultivariateSummary
 * estimate has output units; covariance has products of output units. Returned arrays are separate; finite results require at least two trials.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export type MultivariateSummary = Readonly<{ estimate: readonly number[]; covariance: readonly number[] }>;
/** An absent tolerance limit is undefined, null or NaN. */
export type Limit = number | null | undefined;
export type Limits = Readonly<{ lower: number; upper: number }>;
export type ConformityDecision = Readonly<{ decision: 'accept' | 'reject'; probability: number }>;
export type ScoreClass = 'satisfactory' | 'questionable' | 'unsatisfactory';
export type Equivalence = Readonly<{ d: number; u_d: number; expanded: number }>;
export type ChiSquare = Readonly<{ chi_square: number; degrees_of_freedom: number; p: number }>;
export type Consensus = Readonly<{ mean: number; standard_uncertainty: number; tau_squared: number }>;
/** Binding contract: Functions
 * Methods follow their local core contract. call uses dimensionless names/counts and packed numeric slots; malformed calls throw GumError BAD_CALL. Arrays are copied; no caller buffer mutation.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export interface Functions {
  call(name: string, args: readonly (number | bigint)[]): readonly number[];
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_cdf.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.normalCdf in both precisions.
   */
  normalCdf(z: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/normal/fn.normal_quantile.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: the normal distribution, as the statistics textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/normal.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.normalQuantile in both precisions.
   */
  normalQuantile(p: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_cdf.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
   * Precision: Computes in f64 (the t-distribution tail and its inversion) and rounds the result to `T` once.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.studentTCdf in both precisions.
   */
  studentTCdf(t: number, nu: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/student_t/fn.student_t_quantile.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: the t distribution and the regularized incomplete beta function, as the references give them; locator: missing; read: none. The citations of the spec are in `spec/student_t.yaml`.
   * Precision: Computes in f64 (the t-distribution tail and its inversion) and rounds the result to `T` once.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.studentTQuantile in both precisions.
   */
  studentTQuantile(p: number, nu: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
   * Precision: Computes in `T`, except the t-distribution quantile from [`student_t_quantile`], which computes in f64 and rounds once to `T`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.coverageFactor in both precisions.
   */
  coverageFactor(p: number, nu: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.expanded_uncertainty.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
   * Precision: Computes in `T`, except the coverage factor from [`student_t_quantile`], which computes in f64 and rounds once to `T`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.expandedUncertainty in both precisions.
   */
  expandedUncertainty(u_c: number, p: number, nu: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_probability.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage.yaml`.
   * Precision: Computes in `T`, except the t-distribution value from [`student_t_cdf`], which computes in f64 and rounds once to `T`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.coverageProbability in both precisions.
   */
  coverageProbability(k: number, nu: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_degrees_of_freedom.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeBDegreesOfFreedom in both precisions.
   */
  typeBDegreesOfFreedom(relative_uncertainty: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.combinedStandardUncertainty in both precisions.
   */
  combinedStandardUncertainty(c: Values, u: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_correlated.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.combinedStandardUncertaintyCorrelated in both precisions.
   */
  combinedStandardUncertaintyCorrelated(c: Values, u: Values, r: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.combined_standard_uncertainty_covariance.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/combine.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.combinedStandardUncertaintyCovariance in both precisions.
   */
  combinedStandardUncertaintyCovariance(c: Values, v: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.effective_degrees_of_freedom.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/welch.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.effectiveDegreesOfFreedom in both precisions.
   */
  effectiveDegreesOfFreedom(c: Values, u: Values, nu: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.uniform_open.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.uniformOpen in both precisions.
   */
  uniformOpen(bits: bigint): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_summary.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/summary.yaml`.
   * Precision: Computes in `T`; only the integer coverage rank `floor(p M + 1/2)` is computed in f64 from `p`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.mcSummary in both precisions.
   */
  mcSummary(p: number, values: Values): McSummary;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/sampling/fn.sample.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/sampling.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.sample in both precisions.
   */
  sample(kind: number, a: number, b: number, c: number, seed: bigint): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_fixed.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
   * Precision: Computes in `T`; the summary rank `floor(p M + 1/2)` is computed in f64 from `p`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.monteCarloFixed in both precisions.
   */
  monteCarloFixed(model: number, p: number, seed: bigint, trials: number, distributions: Values): McSummary;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_adaptive.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/monte_carlo.yaml`.
   * Precision: Computes in `T`; the summary rank and the numerical tolerance are computed in f64 and the tolerance is rounded to `T` once.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.monteCarloAdaptive in both precisions.
   */
  monteCarloAdaptive(model: number, p: number, seed: bigint, capacity: number, significant_digits: number, distributions: Values): McResult;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/budget/fn.uncertainty_budget.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/budget.yaml`.
   * Precision: Computes in `T`, except the coverage factor from [`student_t_quantile`](crate::student_t::student_t_quantile), which computes in f64 and rounds once to `T`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.uncertaintyBudget in both precisions.
   */
  uncertaintyBudget(model: number, p: number, x: Values, u: Values, nu: Values, r: Values): Budget;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/dual/fn.sensitivity_coefficients.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/dual.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.sensitivityCoefficients in both precisions.
   */
  sensitivityCoefficients(model: number, x: Values): Sensitivity;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/jet/fn.mixed_derivatives.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: truncated Taylor series arithmetic, as the numerical-analysis textbooks give it; locator: missing; read: none. The citations of the spec are in `spec/jet.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.mixedDerivatives in both precisions.
   */
  mixedDerivatives(model: number, i: number, j: number, x: Values): Derivatives;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/second_order/fn.second_order_standard_uncertainty.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/second_order.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.secondOrderStandardUncertainty in both precisions.
   */
  secondOrderStandardUncertainty(model: number, x: Values, u: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/budget/fn.uncertainty_contributions.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/contributions.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.uncertaintyContributions in both precisions.
   */
  uncertaintyContributions(c: Values, u: Values): Contributions;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/budget/fn.contribution_shares.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/contributions.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.contributionShares in both precisions.
   */
  contributionShares(c: Values, u: Values): Shares;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/budget/fn.relative_uncertainty_power_model.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/contributions.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.relativeUncertaintyPowerModel in both precisions.
   */
  relativeUncertaintyPowerModel(p: Values, x: Values, u: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.output_covariance.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/multivariate.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.outputCovariance in both precisions.
   */
  outputCovariance(m: number, c: Values, v: Values): readonly number[];
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/combine/fn.output_correlation.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/multivariate.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.outputCorrelation in both precisions.
   */
  outputCorrelation(m: number, u_y: Values): readonly number[];
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor_trapezoidal.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage_shapes.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.coverageFactorTrapezoidal in both precisions.
   */
  coverageFactorTrapezoidal(p: number, beta: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_probability_trapezoidal.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage_shapes.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.coverageProbabilityTrapezoidal in both precisions.
   */
  coverageProbabilityTrapezoidal(k: number, beta: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_factor_arcsine.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/coverage_shapes.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.coverageFactorArcsine in both precisions.
   */
  coverageFactorArcsine(p: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_region_probability.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/coverage_region.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.coverageRegionProbability in both precisions.
   */
  coverageRegionProbability(k: number, m: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/coverage/fn.coverage_region_factor.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/coverage_region.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.coverageRegionFactor in both precisions.
   */
  coverageRegionFactor(p: number, m: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/monte_carlo/fn.monte_carlo_fixed_correlated.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/mc_correlated.yaml`.
   * Precision: Computes in `T`; the summary rank `floor(p M + 1/2)` is computed in f64 from `p`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.monteCarloFixedCorrelated in both precisions.
   */
  monteCarloFixedCorrelated(model: number, p: number, seed: bigint, trials: number, mean: Values, v: Values): McSummary;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.type_a_evaluation.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_a.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeAEvaluation in both precisions.
   */
  typeAEvaluation(values: Values): TypeA;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.type_a_covariance_of_means.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_a.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeACovarianceOfMeans in both precisions.
   */
  typeACovarianceOfMeans(x: Values, y: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.type_a_correlation.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_a.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeACorrelation in both precisions.
   */
  typeACorrelation(x: Values, y: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.gum_validation.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 101:2008 (GUM Supplement 1); locator: missing; read: none. The citations of the spec are in `spec/gum_validation.yaml`.
   * Precision: Computes `d_low`, `d_high` and the comparison in `T`; the numerical tolerance `delta` is computed in f64 and rounded to `T` once.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.gumValidation in both precisions.
   */
  gumValidation(y: number, u_expanded: number, low: number, high: number, u_mc: number, significant_digits: number): GumValidation;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_multivariate_summary.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/mc_multivariate.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.mcMultivariateSummary in both precisions.
   */
  mcMultivariateSummary(m: number, values: Values): MultivariateSummary;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/summary/fn.mc_coverage_region_factor.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 102:2011 (GUM Supplement 2); locator: missing; read: none. The citations of the spec are in `spec/mc_multivariate.yaml`.
   * Precision: Computes in `T`; only the integer coverage rank `floor(p M + 1/2)` is computed in f64 from `p`.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.mcCoverageRegionFactor in both precisions.
   */
  mcCoverageRegionFactor(m: number, p: number, estimate: Values, covariance: Values, values: Values): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_rectangular.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeBRectangular in both precisions.
   */
  typeBRectangular(half_width: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_triangular.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeBTriangular in both precisions.
   */
  typeBTriangular(half_width: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_arcsine.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeBArcsine in both precisions.
   */
  typeBArcsine(half_width: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_trapezoidal.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeBTrapezoidal in both precisions.
   */
  typeBTrapezoidal(half_width: number, beta: number): number;
  /** Core contract (generated):
   * Units/domain/validation/mutation: https://docs.rs/ricemath-gum/latest/ricemath_gum/welch/fn.type_b_curvilinear_trapezoidal.html
   * C boundary: docs/c-api.md (nulls, lengths, callbacks, error details).
   * Citation: Source: JCGM 100:2008 (GUM); locator: missing; read: none. The citations of the spec are in `spec/type_b.yaml`.
   * Precision: Computes in the caller number type `T` (`f32` or `f64`); constants are converted to `T` once. No published f64-coefficient formula is used.
   * JS copies input arrays; returned records and arrays are separate.
   * Wrapper domains, model IDs and errors: docs/wasm.md.
   * Example: wasm/tests/sverif_examples.mjs calls f.typeBCurvilinearTrapezoidal in both precisions.
   */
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
/** Binding contract: GumModule
 * version/functionNames are text; exports holds the module ABI; f64/f32 select precision. load returns a fresh instance; no caller array mutation.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export interface GumModule {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  f64: Functions;
  f32: Functions;
}
/** With no argument, loads the gum.wasm file packaged next to gum.js. */
/** Binding contract: load
 * Accepts module bytes, an ArrayBuffer view, a compiled Module, or no argument for the packaged module. No units; rejects load/compile/instantiate failures asynchronously; no numeric calculation.
 * Citation: project-defined wrapper; source: wasm/js/gum.js; locator: declaration; read: direct.
 * Precision: f64 uses binary64; f32 core uses binary32 except its stated f64 solvers. JS transport is number.
 * Example: wasm/tests/sverif_examples.mjs exercises the returned fields and utilities in both precisions.
 */
export function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<GumModule>;
