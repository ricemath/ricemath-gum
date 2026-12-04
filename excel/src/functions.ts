import { GumError, STATUS } from "../../wasm/js/gum.js";
import { call, engine } from "./engine.ts";

/**
 * Combined standard uncertainty of independent inputs.
 * @customfunction COMBINED_STANDARD_UNCERTAINTY
 * @param c Nonempty finite sensitivities, output unit per input unit, row by row.
 * @param u Finite standard uncertainties >= 0 in input units, same length as c.
 * @returns Combined standard uncertainty in output units.
 */
export function combined_standard_uncertainty(c: number[][], u: number[][]): number {
  return call(() => engine().f64.combinedStandardUncertainty(c.flat(), u.flat()));
}

/**
 * Combined standard uncertainty with input correlations.
 * @customfunction COMBINED_STANDARD_UNCERTAINTY_CORRELATED
 * @param c Nonempty finite sensitivities, output unit per input unit, row by row.
 * @param u Finite standard uncertainties >= 0 in input units, same length as c.
 * @param r Unitless n by n symmetric correlations in [-1, 1], diagonal 1, row by row.
 * @returns Combined standard uncertainty in output units.
 */
export function combined_standard_uncertainty_correlated(
  c: number[][],
  u: number[][],
  r: number[][],
): number {
  return call(() =>
    engine().f64.combinedStandardUncertaintyCorrelated(c.flat(), u.flat(), r.flat()),
  );
}

/**
 * Combined standard uncertainty from input covariances.
 * @customfunction COMBINED_STANDARD_UNCERTAINTY_COVARIANCE
 * @param c Nonempty finite sensitivities, output unit per input unit, row by row.
 * @param v Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row.
 * @returns Combined standard uncertainty in output units.
 */
export function combined_standard_uncertainty_covariance(c: number[][], v: number[][]): number {
  return call(() => engine().f64.combinedStandardUncertaintyCovariance(c.flat(), v.flat()));
}

/**
 * Output covariance matrix from shared inputs.
 * @customfunction OUTPUT_COVARIANCE
 * @param c Nonempty finite m by n sensitivities in output unit per input unit, row by row.
 * @param m Unitless integer output count from 1 through 4294967295.
 * @param v Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row.
 * @returns The m by m output covariances in output-unit products, row by row as a column.
 */
export function output_covariance(c: number[][], m: number, v: number[][]): number[][] {
  return call(() => {
    if (!Number.isInteger(m) || m < 1 || m > 0xffffffff) {
      throw new GumError(
        STATUS.INVALID_INPUT,
        "invalid_input",
        "m",
        "must be an integer from 1 through 4294967295",
      );
    }
    return engine()
      .f64.outputCovariance(m, c.flat(), v.flat())
      .map((value): number[] => [value]);
  });
}

function integer(value: number, name: string, low: number, high: number): number {
  if (!Number.isInteger(value) || value < low || value > high) {
    throw new GumError(STATUS.INVALID_INPUT, "invalid_input", name, "must be an integer in range");
  }
  return value;
}

function word(value: string, name: string): bigint {
  if (!/^[0-9]+$/.test(value) || BigInt(value) > 0xffffffffffffffffn) {
    throw new GumError(STATUS.INVALID_INPUT, "invalid_input", name, "must be u64 digit text");
  }
  return BigInt(value);
}
/** Output correlations from an output covariance matrix.
 * @customfunction OUTPUT_CORRELATION
 * @param u_y Finite symmetric m by m covariances in output-unit products, positive diagonal.
 * @param m Unitless integer output count in 1..4294967295.
 * @returns Unitless correlations row by row as a column.
 */
export function output_correlation(u_y: number[][], m: number): number[][] {
  return call(() =>
    engine()
      .f64.outputCorrelation(integer(m, "m", 1, 0xffffffff), u_y.flat())
      .map((v): number[] => [v]),
  );
}
/** Model value and exact first derivatives.
 * @customfunction SENSITIVITY_COEFFICIENTS
 * @param model Unitless model integer: 0 sum, 1 product, 2 sum of squares.
 * @param x Nonempty finite input estimates in input units, row by row.
 * @returns One row: value in output units, then c in output unit per input unit.
 */
export function sensitivity_coefficients(model: number, x: number[][]): number[][] {
  return call(() => {
    const result = engine().f64.sensitivityCoefficients(integer(model, "model", 0, 2), x.flat());
    return [[result.value, ...result.c]];
  });
}
/** Model value and derivatives in two input directions.
 * @customfunction MIXED_DERIVATIVES
 * @param model Unitless model integer: 0 sum, 1 product, 2 sum of squares.
 * @param x Nonempty finite input estimates in input units, row by row.
 * @param i Unitless integer input index in 0..x.length-1.
 * @param j Unitless integer input index in 0..x.length-1; may equal i.
 * @returns One row: value, d_i, d_j, d_ii, d_ij, d_jj; output units divided by differentiated input units.
 */
export function mixed_derivatives(model: number, x: number[][], i: number, j: number): number[][] {
  return call(() => [
    Object.values(
      engine().f64.mixedDerivatives(
        integer(model, "model", 0, 2),
        integer(i, "i", 0, 0xffffffff),
        integer(j, "j", 0, 0xffffffff),
        x.flat(),
      ),
    ),
  ]);
}
/** Standard normal cumulative probability.
 * @customfunction NORMAL_CDF
 * @param z Unitless normal variate, not NaN; infinities allowed.
 * @returns Unitless probability in [0, 1].
 */
export function normal_cdf(z: number): number {
  return call(() => engine().f64.normalCdf(z));
}
/** Standard normal quantile.
 * @customfunction NORMAL_QUANTILE
 * @param p Finite unitless probability strictly between 0 and 1.
 * @returns Unitless normal variate.
 */
export function normal_quantile(p: number): number {
  return call(() => engine().f64.normalQuantile(p));
}
/** Open uniform value from exact random bits.
 * @customfunction UNIFORM_OPEN
 * @param bits Unitless u64 digit text in 0..18446744073709551615.
 * @returns Unitless value strictly between 0 and 1.
 */
export function uniform_open(bits: string): number {
  return call(() => engine().f64.uniformOpen(word(bits, "bits")));
}
/** Draw one sample with a SplitMix64 seed.
 * @customfunction SAMPLE
 * @param distribution Unitless integer: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t.
 * @param a Finite mean or lower bound in quantity units.
 * @param b Finite standard deviation >= 0, upper bound > a, triangular mode in [a,c], or t scale > 0; quantity units.
 * @param c Triangular upper bound > a in quantity units, or finite t degrees of freedom > 0; otherwise ignored.
 * @param rng Unitless u64 seed digit text in 0..18446744073709551615.
 * @returns Sample in quantity units.
 */
export function sample(distribution: number, a: number, b: number, c: number, rng: string): number {
  return call(() =>
    engine().f64.sample(integer(distribution, "distribution", 0, 4), a, b, c, word(rng, "rng")),
  );
}
/** Second-order uncertainty for independent normal inputs.
 * @customfunction SECOND_ORDER_STANDARD_UNCERTAINTY
 * @param model Unitless model integer: 0 sum, 1 product, 2 sum of squares.
 * @param x Nonempty finite input estimates in input units, row by row.
 * @param u Finite uncertainties >= 0 in input units, same length as x.
 * @returns Standard uncertainty in output units.
 */
export function second_order_standard_uncertainty(
  model: number,
  x: number[][],
  u: number[][],
): number {
  return call(() =>
    engine().f64.secondOrderStandardUncertainty(integer(model, "model", 0, 2), x.flat(), u.flat()),
  );
}
/** Student t cumulative probability.
 * @customfunction STUDENT_T_CDF
 * @param t Unitless t variate, not NaN; infinities allowed.
 * @param nu Finite unitless degrees of freedom > 0.
 * @returns Unitless probability in [0, 1].
 */
export function student_t_cdf(t: number, nu: number): number {
  return call(() => engine().f64.studentTCdf(t, nu));
}
/** Student t quantile.
 * @customfunction STUDENT_T_QUANTILE
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param nu Finite unitless degrees of freedom > 0.
 * @returns Unitless t variate.
 */
export function student_t_quantile(p: number, nu: number): number {
  return call(() => engine().f64.studentTQuantile(p, nu));
}
/** Coverage factor trapezoidal.
 * @customfunction COVERAGE_FACTOR_TRAPEZOIDAL
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param beta Finite unitless top-to-base ratio in [0, 1].
 * @returns Unitless coverage factor.
 */
export function coverage_factor_trapezoidal(p: number, beta: number): number {
  return call(() => engine().f64.coverageFactorTrapezoidal(p, beta));
}
/** Coverage probability trapezoidal.
 * @customfunction COVERAGE_PROBABILITY_TRAPEZOIDAL
 * @param k Unitless nonnegative factor, not NaN; infinity allowed.
 * @param beta Finite unitless top-to-base ratio in [0, 1].
 * @returns Unitless probability in [0, 1].
 */
export function coverage_probability_trapezoidal(k: number, beta: number): number {
  return call(() => engine().f64.coverageProbabilityTrapezoidal(k, beta));
}
/** Coverage factor arcsine.
 * @customfunction COVERAGE_FACTOR_ARCSINE
 * @param p Finite unitless probability strictly between 0 and 1.
 * @returns Unitless coverage factor.
 */
export function coverage_factor_arcsine(p: number): number {
  return call(() => engine().f64.coverageFactorArcsine(p));
}
/** Coverage factor.
 * @customfunction COVERAGE_FACTOR
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param nu Unitless degrees of freedom > 0; positive infinity allowed.
 * @returns Unitless coverage factor.
 */
export function coverage_factor(p: number, nu: number): number {
  return call(() => engine().f64.coverageFactor(p, nu));
}
/** Expanded uncertainty.
 * @customfunction EXPANDED_UNCERTAINTY
 * @param u_c Finite combined standard uncertainty >= 0 in quantity units.
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param nu Unitless degrees of freedom > 0; positive infinity allowed.
 * @returns Expanded uncertainty in quantity units.
 */
export function expanded_uncertainty(u_c: number, p: number, nu: number): number {
  return call(() => engine().f64.expandedUncertainty(u_c, p, nu));
}
/** Coverage probability.
 * @customfunction COVERAGE_PROBABILITY
 * @param k Unitless nonnegative factor, not NaN; infinity allowed.
 * @param nu Unitless degrees of freedom > 0; positive infinity allowed.
 * @returns Unitless probability in [0, 1].
 */
export function coverage_probability(k: number, nu: number): number {
  return call(() => engine().f64.coverageProbability(k, nu));
}
/** Coverage region probability.
 * @customfunction COVERAGE_REGION_PROBABILITY
 * @param k Unitless nonnegative factor, not NaN; infinity allowed.
 * @param m Unitless integer output count in 1..100.
 * @returns Unitless probability in [0, 1].
 */
export function coverage_region_probability(k: number, m: number): number {
  return call(() => engine().f64.coverageRegionProbability(k, integer(m, "m", 1, 100)));
}
/** Coverage region factor.
 * @customfunction COVERAGE_REGION_FACTOR
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param m Unitless integer output count in 1..100.
 * @returns Unitless coverage factor.
 */
export function coverage_region_factor(p: number, m: number): number {
  return call(() => engine().f64.coverageRegionFactor(p, integer(m, "m", 1, 100)));
}
/** Type A statistics of repeated observations.
 * @customfunction TYPE_A_EVALUATION
 * @param values 2..4294967295 finite observations in quantity units, row by row.
 * @returns One row: mean, standard_deviation, standard_uncertainty in quantity units, then unitless degrees_of_freedom.
 */
export function type_a_evaluation(values: number[][]): number[][] {
  return call(() => [Object.values(engine().f64.typeAEvaluation(values.flat()))]);
}
/** Covariance of paired observation means.
 * @customfunction TYPE_A_COVARIANCE_OF_MEANS
 * @param x 2..4294967295 finite observations in x units, row by row.
 * @param y Finite paired observations in y units, same length as x.
 * @returns Covariance in the product of x and y units.
 */
export function type_a_covariance_of_means(x: number[][], y: number[][]): number {
  return call(() => engine().f64.typeACovarianceOfMeans(x.flat(), y.flat()));
}

/** Correlation of paired observation means.
 * @customfunction TYPE_A_CORRELATION
 * @param x 2..4294967295 finite observations in x units with nonzero uncertainty.
 * @param y Finite paired observations in y units with nonzero uncertainty, same length as x.
 * @returns Unitless correlation in [-1, 1].
 */
export function type_a_correlation(x: number[][], y: number[][]): number {
  return call(() => engine().f64.typeACorrelation(x.flat(), y.flat()));
}
/** Summary of Monte Carlo model values.
 * @customfunction MC_SUMMARY
 * @param values At least two finite values in output units, row by row; enough for p.
 * @param p Finite unitless probability strictly between 0 and 1.
 * @returns One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units.
 */
export function mc_summary(values: number[][], p: number): number[][] {
  return call(() => [Object.values(engine().f64.mcSummary(p, values.flat()))]);
}
/** Validate a GUM interval against Monte Carlo.
 * @customfunction GUM_VALIDATION
 * @param y Finite estimate in output units.
 * @param u_expanded Finite expanded uncertainty >= 0 in output units.
 * @param low Finite lower endpoint in output units.
 * @param high Finite upper endpoint >= low in output units.
 * @param u_mc Finite Monte Carlo standard uncertainty > 0 in output units.
 * @param significant_digits Unitless integer in 1..6.
 * @returns One row: d_low, d_high, delta in output units, then passed as TRUE/FALSE.
 */
export function gum_validation(
  y: number,
  u_expanded: number,
  low: number,
  high: number,
  u_mc: number,
  significant_digits: number,
): (number | boolean)[][] {
  return call(() => [
    Object.values(
      engine().f64.gumValidation(
        y,
        u_expanded,
        low,
        high,
        u_mc,
        integer(significant_digits, "significant_digits", 1, 6),
      ),
    ),
  ]);
}
/** Estimate and covariance of multivariate trials.
 * @customfunction MC_MULTIVARIATE_SUMMARY
 * @param values At least two finite trial rows of m outputs in output units, row by row.
 * @param m Unitless integer output count in 1..16777216.
 * @returns One row: estimate in output units, then covariance in output-unit products, row by row.
 */
export function mc_multivariate_summary(values: number[][], m: number): number[][] {
  return call(() => {
    const v = engine().f64.mcMultivariateSummary(integer(m, "m", 1, 16777216), values.flat());
    return [[...v.estimate, ...v.covariance]];
  });
}
/** Empirical multivariate coverage factor.
 * @customfunction MC_COVERAGE_REGION_FACTOR
 * @param values Finite trial rows of m outputs in output units, row by row.
 * @param m Unitless integer output count in 1..16777216.
 * @param estimate m finite estimates in output units.
 * @param covariance Finite symmetric positive definite m by m covariances in output-unit products.
 * @param p Finite unitless probability strictly between 0 and 1.
 * @returns Unitless coverage factor.
 */
export function mc_coverage_region_factor(
  values: number[][],
  m: number,
  estimate: number[][],
  covariance: number[][],
  p: number,
): number {
  return call(() =>
    engine().f64.mcCoverageRegionFactor(
      integer(m, "m", 1, 16777216),
      p,
      estimate.flat(),
      covariance.flat(),
      values.flat(),
    ),
  );
}
function distributions(inputs: number[][]): number[] {
  const a = inputs.flat();
  for (let i = 0; i < a.length; i += 4) integer(Number(a[i]), "distribution", 0, 4);
  return a;
}
/** Propagate independent input distributions.
 * @customfunction MONTE_CARLO_FIXED
 * @param model Unitless model integer: 0 sum, 1 product, 2 sum of squares.
 * @param inputs Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu.
 * @param rng Unitless u64 seed digit text in 0..18446744073709551615.
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param values Unitless integer trial count in 2..16777216; enough for p.
 * @returns One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units.
 */
export function monte_carlo_fixed(
  model: number,
  inputs: number[][],
  rng: string,
  p: number,
  values: number,
): number[][] {
  return call(() => [
    Object.values(
      engine().f64.monteCarloFixed(
        integer(model, "model", 0, 2),
        p,
        word(rng, "rng"),
        integer(values, "values", 2, 16777216),
        distributions(inputs),
      ),
    ),
  ]);
}
/** Propagate correlated normal inputs.
 * @customfunction MONTE_CARLO_FIXED_CORRELATED
 * @param model Unitless model integer: 0 sum, 1 product, 2 sum of squares.
 * @param mean Nonempty finite input means in input units.
 * @param v Finite symmetric positive semidefinite covariance in input-unit products, row by row.
 * @param rng Unitless u64 seed digit text in 0..18446744073709551615.
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param values Unitless integer trial count in 2..16777216; enough for p.
 * @returns One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units.
 */
export function monte_carlo_fixed_correlated(
  model: number,
  mean: number[][],
  v: number[][],
  rng: string,
  p: number,
  values: number,
): number[][] {
  return call(() => [
    Object.values(
      engine().f64.monteCarloFixedCorrelated(
        integer(model, "model", 0, 2),
        p,
        word(rng, "rng"),
        integer(values, "values", 2, 16777216),
        mean.flat(),
        v.flat(),
      ),
    ),
  ]);
}
/** Propagate until Monte Carlo batch statistics converge.
 * @customfunction MONTE_CARLO_ADAPTIVE
 * @param model Unitless model integer: 0 sum, 1 product, 2 sum of squares.
 * @param inputs Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu.
 * @param rng Unitless u64 seed digit text in 0..18446744073709551615.
 * @param p Finite unitless probability strictly between 0 and 1.
 * @param significant_digits Unitless integer in 1..15.
 * @param values Unitless integer capacity in 2..16777216; at least two complete batches of >= 10000.
 * @returns One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Then unitless trials, batches, and numerical_tolerance in output units.
 */
export function monte_carlo_adaptive(
  model: number,
  inputs: number[][],
  rng: string,
  p: number,
  significant_digits: number,
  values: number,
): number[][] {
  return call(() => {
    const v = engine().f64.monteCarloAdaptive(
      integer(model, "model", 0, 2),
      p,
      word(rng, "rng"),
      integer(values, "values", 2, 16777216),
      integer(significant_digits, "significant_digits", 1, 15),
      distributions(inputs),
    );
    return [[...Object.values(v.summary), v.trials, v.batches, v.numerical_tolerance]];
  });
}
/** Effective degrees of freedom of independent inputs.
 * @customfunction EFFECTIVE_DEGREES_OF_FREEDOM
 * @param c Nonempty finite sensitivities in output unit per input unit, row by row.
 * @param u Finite standard uncertainties >= 0 in input units, same length as c.
 * @param nu Unitless degrees of freedom > 0 or positive infinity, same length as c.
 * @returns Unitless effective degrees of freedom; positive infinity allowed.
 */
export function effective_degrees_of_freedom(c: number[][], u: number[][], nu: number[][]): number {
  return call(() => engine().f64.effectiveDegreesOfFreedom(c.flat(), u.flat(), nu.flat()));
}
/** Degrees of freedom of a Type B evaluation.
 * @customfunction TYPE_B_DEGREES_OF_FREEDOM
 * @param relative_uncertainty Finite unitless relative uncertainty >= 0; zero gives positive infinity.
 * @returns Unitless degrees of freedom.
 */
export function type_b_degrees_of_freedom(relative_uncertainty: number): number {
  return call(() => engine().f64.typeBDegreesOfFreedom(relative_uncertainty));
}
/** Standard uncertainty of rectangular bounds.
 * @customfunction TYPE_B_RECTANGULAR
 * @param half_width Finite half-width >= 0 in quantity units.
 * @returns Standard uncertainty in quantity units.
 */
export function type_b_rectangular(half_width: number): number {
  return call(() => engine().f64.typeBRectangular(half_width));
}
/** Standard uncertainty of symmetric triangular bounds.
 * @customfunction TYPE_B_TRIANGULAR
 * @param half_width Finite half-width >= 0 in quantity units.
 * @returns Standard uncertainty in quantity units.
 */
export function type_b_triangular(half_width: number): number {
  return call(() => engine().f64.typeBTriangular(half_width));
}
/** Standard uncertainty of arcsine bounds.
 * @customfunction TYPE_B_ARCSINE
 * @param half_width Finite half-width >= 0 in quantity units.
 * @returns Standard uncertainty in quantity units.
 */
export function type_b_arcsine(half_width: number): number {
  return call(() => engine().f64.typeBArcsine(half_width));
}
/** Standard uncertainty of symmetric trapezoidal bounds.
 * @customfunction TYPE_B_TRAPEZOIDAL
 * @param half_width Finite half-width >= 0 in quantity units.
 * @param beta Finite unitless top-to-base ratio in [0, 1].
 * @returns Standard uncertainty in quantity units.
 */
export function type_b_trapezoidal(half_width: number, beta: number): number {
  return call(() => engine().f64.typeBTrapezoidal(half_width, beta));
}
/** Standard uncertainty of curvilinear trapezoidal bounds.
 * @customfunction TYPE_B_CURVILINEAR_TRAPEZOIDAL
 * @param half_width Finite half-width >= 0 in quantity units.
 * @param d Finite spread in quantity units in [0, half_width].
 * @returns Standard uncertainty in quantity units.
 */
export function type_b_curvilinear_trapezoidal(half_width: number, d: number): number {
  return call(() => engine().f64.typeBCurvilinearTrapezoidal(half_width, d));
}
/** Complete first-order GUM uncertainty budget.
 * @customfunction UNCERTAINTY_BUDGET
 * @param model Unitless model integer: 0 sum, 1 product, 2 sum of squares.
 * @param x Nonempty finite estimates in input units.
 * @param u Finite uncertainties >= 0 in input units, same length as x.
 * @param nu Unitless degrees of freedom > 0 or positive infinity, same length as x.
 * @param r Empty for independent inputs; otherwise symmetric n by n unitless correlations in [-1,1], diagonal 1, all nu infinite.
 * @param p Finite unitless probability strictly between 0 and 1.
 * @returns One row: y, combined_standard_uncertainty in output units, unitless effective_degrees_of_freedom, coverage_factor, expanded_uncertainty in output units, then c in output unit per input unit.
 */
export function uncertainty_budget(
  model: number,
  x: number[][],
  u: number[][],
  nu: number[][],
  r: number[][],
  p: number,
): number[][] {
  return call(() => {
    const v = engine().f64.uncertaintyBudget(
      integer(model, "model", 0, 2),
      p,
      x.flat(),
      u.flat(),
      nu.flat(),
      r.flat(),
    );
    return [
      [
        v.y,
        v.combined_standard_uncertainty,
        v.effective_degrees_of_freedom,
        v.coverage_factor,
        v.expanded_uncertainty,
        ...v.c,
      ],
    ];
  });
}
/** Independent uncertainty contributions.
 * @customfunction UNCERTAINTY_CONTRIBUTIONS
 * @param c Nonempty finite sensitivities in output unit per input unit, row by row.
 * @param u Finite standard uncertainties >= 0 in input units, same length as c.
 * @returns One row: combined_standard_uncertainty in output units, then contributions in output units.
 */
export function uncertainty_contributions(c: number[][], u: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.uncertaintyContributions(c.flat(), u.flat());
    return [[v.combined_standard_uncertainty, ...v.contributions]];
  });
}
/** Independent uncertainty shares.
 * @customfunction CONTRIBUTION_SHARES
 * @param c Nonempty finite sensitivities in output unit per input unit, row by row.
 * @param u Finite standard uncertainties >= 0 in input units, same length as c.
 * @returns One row: combined_standard_uncertainty in output units, then shares as unitless variance fractions; zero total is invalid.
 */
export function contribution_shares(c: number[][], u: number[][]): number[][] {
  return call(() => {
    const v = engine().f64.contributionShares(c.flat(), u.flat());
    return [[v.combined_standard_uncertainty, ...v.shares]];
  });
}
/** Relative uncertainty of an independent power model.
 * @customfunction RELATIVE_UNCERTAINTY_POWER_MODEL
 * @param p Nonempty finite unitless exponents.
 * @param x Finite nonzero estimates in input units, same length as p.
 * @param u Finite uncertainties >= 0 in input units, same length as p.
 * @returns Unitless relative standard uncertainty.
 */
export function relative_uncertainty_power_model(
  p: number[][],
  x: number[][],
  u: number[][],
): number {
  return call(() => engine().f64.relativeUncertaintyPowerModel(p.flat(), x.flat(), u.flat()));
}
