#ifndef TYPE_one
#define TYPE_one "QB$"
#define TYPE_two "QBB$"
#define TYPE_three "QBBB$"
#define TYPE_dimension "QBB$"
#define TYPE_word "QB$"
#define TYPE_vector "QQ$"
#define TYPE_summary "QQB$"
#define TYPE_correlation "QQB$"
#define TYPE_contributions "QQQ$"
#define TYPE_sensitivity "QBQ$"
#define TYPE_mixed "QBQBB$"
#define TYPE_second "QBQQ$"
#define TYPE_validation "QBBBBBB$"
#define TYPE_multi "QQB$"
#define TYPE_region "QQBQQB$"
#define TYPE_budget "QBQQQQB$"
#define TYPE_draw "QQB$"
#define TYPE_monte "QBQBBB$"
#define TYPE_adaptive "QBQBBBB$"
#define TYPE_correlated "QBQQBBB$"
#define TYPE_four "QBBBB$"
#define TYPE_five "QBBBBB$"
#define TYPE_seven "QBBBBBBB$"
#define TYPE_limits4 "QBBBB$"
#define TYPE_limits3 "QBBB$"
#define TYPE_equiv4 "QBBBB$"
#define TYPE_equiv5 "QBBBBB$"
#define TYPE_decide "QBBBBBB$"
#define TYPE_grade "QBB$"
#define TYPE_consensus "QQQ$"
#define TYPE_equivmean "QBQQ$"
#endif
/* C suffix, Excel ID, calling shape, function help (unit-neutral). */
UDF(combined_standard_uncertainty, COMBINED_STANDARD_UNCERTAINTY, pair, "Combined standard uncertainty of independent inputs in output units; c: output/input units, u: input units.")
UDF(combined_standard_uncertainty_correlated, COMBINED_STANDARD_UNCERTAINTY_CORRELATED, triple, "Combined standard uncertainty with input correlations in output units; c: output/input units, u: input units, r: unitless.")
UDF(combined_standard_uncertainty_covariance, COMBINED_STANDARD_UNCERTAINTY_COVARIANCE, pair, "Combined standard uncertainty from input covariances in output units; c: output/input units, v: input-unit products.")
UDF(output_covariance, OUTPUT_COVARIANCE, matrix, "Output covariance matrix from shared inputs in output-unit products; c: output/input units, m: unitless integer, v: input-unit products.")
UDF(normal_cdf, NORMAL_CDF, one, "Unit-neutral scalar; uncertainty results use input units.")
UDF(normal_quantile, NORMAL_QUANTILE, one, "Unit-neutral scalar; uncertainty results use input units.")
UDF(coverage_factor_arcsine, COVERAGE_FACTOR_ARCSINE, one, "Unit-neutral scalar; uncertainty results use input units.")
UDF(type_b_degrees_of_freedom, TYPE_B_DEGREES_OF_FREEDOM, one, "Unit-neutral scalar; uncertainty results use input units.")
UDF(type_b_rectangular, TYPE_B_RECTANGULAR, one, "Unit-neutral scalar; uncertainty results use input units.")
UDF(type_b_triangular, TYPE_B_TRIANGULAR, one, "Unit-neutral scalar; uncertainty results use input units.")
UDF(type_b_arcsine, TYPE_B_ARCSINE, one, "Unit-neutral scalar; uncertainty results use input units.")
UDF(student_t_cdf, STUDENT_T_CDF, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(student_t_quantile, STUDENT_T_QUANTILE, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(coverage_factor, COVERAGE_FACTOR, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(coverage_probability, COVERAGE_PROBABILITY, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(coverage_factor_trapezoidal, COVERAGE_FACTOR_TRAPEZOIDAL, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(coverage_probability_trapezoidal, COVERAGE_PROBABILITY_TRAPEZOIDAL, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(type_b_trapezoidal, TYPE_B_TRAPEZOIDAL, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(type_b_curvilinear_trapezoidal, TYPE_B_CURVILINEAR_TRAPEZOIDAL, two, "Unit-neutral parameters; uncertainty results use input units.")
UDF(expanded_uncertainty, EXPANDED_UNCERTAINTY, three, "u_c in output units,p and nu unitless; returns expanded uncertainty in output units.")
UDF(coverage_region_probability, COVERAGE_REGION_PROBABILITY, dimension, "Unitless probability or factor; dimension is an integer.")
UDF(coverage_region_factor, COVERAGE_REGION_FACTOR, dimension, "Unitless probability or factor; dimension is an integer.")
UDF(uniform_open, UNIFORM_OPEN, word, "Unitless uniform value; a carries the raw IEEE bits of a u64 word.")
UDF(type_a_evaluation, TYPE_A_EVALUATION, vector, "Input units; returns mean, standard deviation, uncertainty, degrees of freedom.")
UDF(mc_summary, MC_SUMMARY, summary, "Values in output units, unitless p; returns six summary fields.")
UDF(output_correlation, OUTPUT_CORRELATION, correlation, "Covariance in output-unit products, integer m; returns unitless matrix.")
UDF(uncertainty_contributions, UNCERTAINTY_CONTRIBUTIONS, contributions, "c in output/input units,u in input units; returns combined uncertainty then contributions.")
UDF(contribution_shares, CONTRIBUTION_SHARES, contributions, "c in output/input units,u in input units; returns combined uncertainty then contributions.")
UDF(sensitivity_coefficients, SENSITIVITY_COEFFICIENTS, sensitivity, "Model 0 sum, 1 product, 2 sum of squares; returns value and sensitivities in output/input units.")
UDF(mixed_derivatives, MIXED_DERIVATIVES, mixed, "Model ID, input range, zero-based i and j; returns ten derivatives in output/input powers.")
UDF(second_order_standard_uncertainty, SECOND_ORDER_STANDARD_UNCERTAINTY, second, "Model ID, x and u in input units; returns output standard uncertainty.")
UDF(gum_validation, GUM_VALIDATION, validation, "y,u,low,high,u_mc in output units, integer digits; returns d_low,d_high,delta,passed.")
UDF(mc_multivariate_summary, MC_MULTIVARIATE_SUMMARY, multi, "Values in output units, integer m; returns estimates then covariance in unit products.")
UDF(mc_coverage_region_factor, MC_COVERAGE_REGION_FACTOR, region, "Values, integer m, estimates, covariance, probability; returns unitless region factor.")
UDF(uncertainty_budget, UNCERTAINTY_BUDGET, budget, "Model ID,x,u,nu,r,p; empty r selects independence; returns budget fields then sensitivities.")
UDF(sample, SAMPLE, draw, "Distribution range kind,a,b,c; seed carries raw u64 bits; returns sample in input units.")
UDF(monte_carlo_fixed, MONTE_CARLO_FIXED, monte, "Model ID, distribution rows kind,a,b,c, raw u64 seed, p, integer trials; six summary fields in output units.")
UDF(monte_carlo_adaptive, MONTE_CARLO_ADAPTIVE, adaptive, "Model ID, distributions, raw u64 seed, p, capacity, digits; summary then trials,batches,tolerance.")
UDF(monte_carlo_fixed_correlated, MONTE_CARLO_FIXED_CORRELATED, correlated, "Model ID,mean,covariance,raw u64 seed,p,trials; summary in output units.")
UDF(type_a_covariance_of_means, TYPE_A_COVARIANCE_OF_MEANS, pair, "Paired values in input units; covariance in unit products or unitless correlation.")
UDF(type_a_correlation, TYPE_A_CORRELATION, pair, "Paired values in input units; covariance in unit products or unitless correlation.")
UDF(effective_degrees_of_freedom, EFFECTIVE_DEGREES_OF_FREEDOM, triple, "Unit-neutral arrays with matching lengths; returns effective degrees of freedom or relative uncertainty.")
UDF(relative_uncertainty_power_model, RELATIVE_UNCERTAINTY_POWER_MODEL, triple, "Unit-neutral arrays with matching lengths; returns effective degrees of freedom or relative uncertainty.")
UDF(conformity_probability, CONFORMITY_PROBABILITY, five, "Unit-neutral scalars; y,u,lower,upper in output units, nu unitless; returns the probability of conformity.")
UDF(nonconformance_probability, NONCONFORMANCE_PROBABILITY, five, "y,u,lower,upper in output units, nu unitless; returns the probability that the true value is outside the tolerance.")
UDF(acceptance_limits, ACCEPTANCE_LIMITS, limits4, "lower,upper,u in output units, minimum probability unitless; returns lower and upper acceptance limits in output units.")
UDF(guard_band_simple, GUARD_BAND_SIMPLE, two, "Expanded uncertainty in output units, unitless multiplier; returns the guard band width in output units.")
UDF(acceptance_limits_guarded, ACCEPTANCE_LIMITS_GUARDED, limits3, "lower,upper,w in output units; returns lower and upper acceptance limits in output units.")
UDF(conformity_decision, CONFORMITY_DECISION, decide, "y,u,lower,upper in output units, integer rule 0 to 2, parameter w or p; returns decision (0 accept, 1 reject) then probability.")
UDF(measurement_capability_index, MEASUREMENT_CAPABILITY_INDEX, three, "lower,upper,u in output units; returns the unitless capability index.")
UDF(test_uncertainty_ratio, TEST_UNCERTAINTY_RATIO, three, "lower,upper,expanded uncertainty in output units; returns the unitless ratio.")
UDF(consumer_risk, CONSUMER_RISK, seven, "y0,u0,lower,upper,a_lower,a_upper,u_m in output units; returns unitless risk.")
UDF(producer_risk, PRODUCER_RISK, seven, "y0,u0,lower,upper,a_lower,a_upper,u_m in output units; returns unitless risk.")
UDF(en_number, EN_NUMBER, four, "x,x_ref in one unit, expanded uncertainties in the same unit; returns the unitless En number.")
UDF(zeta_score, ZETA_SCORE, four, "x,u_x,x_ref,u_ref in one unit; returns the unitless zeta score.")
UDF(z_score, Z_SCORE, three, "x,assigned,sigma_pt in one unit; returns the unitless z score.")
UDF(z_prime_score, Z_PRIME_SCORE, four, "x,assigned,sigma_pt,u_assigned in one unit; returns the unitless z prime score.")
UDF(score_class, SCORE_CLASS, grade, "Unitless score, integer kind 0 En, 1 zeta, 2 z, 3 z prime; returns 0 satisfactory, 1 questionable, 2 unsatisfactory.")
UDF(degree_of_equivalence, DEGREE_OF_EQUIVALENCE, equiv5, "x,u_x,x_ref,u_ref in one unit, covariance in unit products; returns d, u_d and 2 u_d.")
UDF(pairwise_degree_of_equivalence, PAIRWISE_DEGREE_OF_EQUIVALENCE, equiv4, "x_i,u_i,x_j,u_j in one unit; returns d, u_d and 2 u_d.")
UDF(degree_of_equivalence_to_weighted_mean, DEGREE_OF_EQUIVALENCE_TO_WEIGHTED_MEAN, equivmean, "Zero-based index, values and uncertainties in one unit; returns d, u_d and 2 u_d.")
UDF(consistency_chi_square, CONSISTENCY_CHI_SQUARE, consensus, "Values and uncertainties in one unit; returns chi square, degrees of freedom and p.")
UDF(consensus_dersimonian_laird, CONSENSUS_DERSIMONIAN_LAIRD, consensus, "Values and uncertainties in one unit; returns mean, its uncertainty and tau squared in unit squares.")
UDF(consensus_mandel_paule, CONSENSUS_MANDEL_PAULE, consensus, "Values and uncertainties in one unit; returns mean, its uncertainty and tau squared in unit squares.")
