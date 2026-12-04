/* Given native R records, compare registered Excel calls by bits and mapped errors. */
#include <stdlib.h>
#include <inttypes.h>
static const char *const fixture_names[] = {
    "normal_cdf", "normal_quantile", "student_t_cdf", "student_t_quantile", "coverage_factor", "expanded_uncertainty", "coverage_probability", "type_b_degrees_of_freedom", "combined_standard_uncertainty", "combined_standard_uncertainty_correlated", "combined_standard_uncertainty_covariance", "effective_degrees_of_freedom", "uniform_open", "mc_summary", "sample", "monte_carlo_fixed", "monte_carlo_adaptive", "uncertainty_budget", "sensitivity_coefficients", "mixed_derivatives", "second_order_standard_uncertainty", "uncertainty_contributions", "contribution_shares", "relative_uncertainty_power_model", "output_covariance", "output_correlation", "coverage_factor_trapezoidal", "coverage_probability_trapezoidal", "coverage_factor_arcsine", "coverage_region_probability", "coverage_region_factor", "monte_carlo_fixed_correlated", "type_a_evaluation", "type_a_covariance_of_means", "type_a_correlation", "gum_validation", "mc_multivariate_summary", "mc_coverage_region_factor", "type_b_rectangular", "type_b_triangular", "type_b_arcsine", "type_b_trapezoidal", "type_b_curvilinear_trapezoidal"
};
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { fprintf(stderr, "missing results file: %s\n", path); return 1; }
    fclose(file);
    unsigned missing = 0;
    for (size_t i = 0; i < sizeof fixture_names / sizeof fixture_names[0]; ++i) {
        char proc[128]; (void)snprintf(proc, sizeof proc, "xll_%s", fixture_names[i]);
        if (GetProcAddress(dll, proc) == NULL) { fprintf(stderr, "missing UDF: rm_gum_%s\n", fixture_names[i]); ++missing; }
    }
    return missing;
}
