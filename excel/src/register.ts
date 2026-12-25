import { load } from "../../wasm/js/gum.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as f from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  COMBINED_STANDARD_UNCERTAINTY: f.combined_standard_uncertainty,
  COMBINED_STANDARD_UNCERTAINTY_CORRELATED: f.combined_standard_uncertainty_correlated,
  COMBINED_STANDARD_UNCERTAINTY_COVARIANCE: f.combined_standard_uncertainty_covariance,
  OUTPUT_COVARIANCE: f.output_covariance,
  OUTPUT_CORRELATION: f.output_correlation,
  SENSITIVITY_COEFFICIENTS: f.sensitivity_coefficients,
  MIXED_DERIVATIVES: f.mixed_derivatives,
  NORMAL_CDF: f.normal_cdf,
  NORMAL_QUANTILE: f.normal_quantile,
  UNIFORM_OPEN: f.uniform_open,
  SAMPLE: f.sample,
  SECOND_ORDER_STANDARD_UNCERTAINTY: f.second_order_standard_uncertainty,
  STUDENT_T_CDF: f.student_t_cdf,
  STUDENT_T_QUANTILE: f.student_t_quantile,
  COVERAGE_FACTOR_TRAPEZOIDAL: f.coverage_factor_trapezoidal,
  COVERAGE_PROBABILITY_TRAPEZOIDAL: f.coverage_probability_trapezoidal,
  COVERAGE_FACTOR_ARCSINE: f.coverage_factor_arcsine,
  COVERAGE_FACTOR: f.coverage_factor,
  EXPANDED_UNCERTAINTY: f.expanded_uncertainty,
  CONFORMITY_PROBABILITY: f.conformity_probability,
  NONCONFORMANCE_PROBABILITY: f.nonconformance_probability,
  ACCEPTANCE_LIMITS: f.acceptance_limits,
  GUARD_BAND_SIMPLE: f.guard_band_simple,
  ACCEPTANCE_LIMITS_GUARDED: f.acceptance_limits_guarded,
  CONFORMITY_DECISION: f.conformity_decision,
  MEASUREMENT_CAPABILITY_INDEX: f.measurement_capability_index,
  TEST_UNCERTAINTY_RATIO: f.test_uncertainty_ratio,
  CONSUMER_RISK: f.consumer_risk,
  PRODUCER_RISK: f.producer_risk,
  EN_NUMBER: f.en_number,
  ZETA_SCORE: f.zeta_score,
  Z_SCORE: f.z_score,
  Z_PRIME_SCORE: f.z_prime_score,
  SCORE_CLASS: f.score_class,
  DEGREE_OF_EQUIVALENCE: f.degree_of_equivalence,
  PAIRWISE_DEGREE_OF_EQUIVALENCE: f.pairwise_degree_of_equivalence,
  DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN: f.degree_of_equivalence_to_weighted_mean,
  CONSISTENCY_CHI_SQUARE: f.consistency_chi_square,
  CONSENSUS_DERSIMONIAN_LAIRD: f.consensus_dersimonian_laird,
  CONSENSUS_MANDEL_PAULE: f.consensus_mandel_paule,
  COVERAGE_PROBABILITY: f.coverage_probability,
  COVERAGE_REGION_PROBABILITY: f.coverage_region_probability,
  COVERAGE_REGION_FACTOR: f.coverage_region_factor,
  TYPE_A_EVALUATION: f.type_a_evaluation,
  TYPE_A_COVARIANCE_OF_MEANS: f.type_a_covariance_of_means,
  TYPE_A_CORRELATION: f.type_a_correlation,
  MC_SUMMARY: f.mc_summary,
  GUM_VALIDATION: f.gum_validation,
  MC_MULTIVARIATE_SUMMARY: f.mc_multivariate_summary,
  MC_COVERAGE_REGION_FACTOR: f.mc_coverage_region_factor,
  MONTE_CARLO_FIXED: f.monte_carlo_fixed,
  MONTE_CARLO_FIXED_CORRELATED: f.monte_carlo_fixed_correlated,
  MONTE_CARLO_ADAPTIVE: f.monte_carlo_adaptive,
  EFFECTIVE_DEGREES_OF_FREEDOM: f.effective_degrees_of_freedom,
  TYPE_B_DEGREES_OF_FREEDOM: f.type_b_degrees_of_freedom,
  TYPE_B_RECTANGULAR: f.type_b_rectangular,
  TYPE_B_TRIANGULAR: f.type_b_triangular,
  TYPE_B_ARCSINE: f.type_b_arcsine,
  TYPE_B_TRAPEZOIDAL: f.type_b_trapezoidal,
  TYPE_B_CURVILINEAR_TRAPEZOIDAL: f.type_b_curvilinear_trapezoidal,
  UNCERTAINTY_BUDGET: f.uncertainty_budget,
  UNCERTAINTY_CONTRIBUTIONS: f.uncertainty_contributions,
  CONTRIBUTION_SHARES: f.contribution_shares,
  RELATIVE_UNCERTAINTY_POWER_MODEL: f.relative_uncertainty_power_model,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_gum_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`GUM module request failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = CustomFunctions.ErrorCode;
  setErrorFactory(
    (code, message): Error =>
      new CustomFunctions.Error(
        { "#NUM!": codes.invalidNumber, "#N/A": codes.notAvailable, "#VALUE!": codes.invalidValue }[
          code
        ],
        message,
      ),
  );
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
