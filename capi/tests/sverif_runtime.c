/* Executable examples of the original numerical ABI, including caller buffers and callbacks. */
#include "ricemath_gum.h"
#include <assert.h>
#include <math.h>
#include <stdio.h>
#include <string.h>

static uint64_t random_word(void *ctx) {
    uint64_t *word = ctx;
    *word ^= UINT64_C(1) << 62;
    return *word;
}

#define CALLBACKS(T, S) \
static T identity##S(const T *x, size_t n, void *ctx) { \
    (void)n; (void)ctx; return x[0]; \
} \
static T taylor##S(const T *x, size_t n, void *ctx, T *out) { \
    size_t stride = *(const size_t *)ctx; \
    (void)n; \
    for (size_t i = 1; i < stride; ++i) out[i - 1] = x[i]; \
    return x[0]; \
}
CALLBACKS(double, )
CALLBACKS(float, _f32)

#define CHECK(call) do { int32_t code = (call); if (code != 0) { \
    fprintf(stderr, "%s: %d %s %s\n", #call, code, detail.field, detail.reason); \
    assert(code == 0); } } while (0)
#define RUN(T, S) do { \
    T one[] = {1}, two[] = {2}, nu[] = {10}, out[10] = {0}; \
    T coeff[1] = {0}, covariance[1] = {0}, estimate[1] = {0}; \
    T values[] = {-2, -1, 0, 1, 2, 3}, scratch[7] = {0}, x[1] = {0}; \
    T trials[20000] = {0}; \
    uint32_t count = 0; \
    uint64_t state = UINT64_C(1) << 63; \
    size_t dual_stride = 2, jet_stride = 10; \
    rm_gum_error_detail detail = {0}; \
    rm_gum_distribution##S distribution = {0, 2, 0, RM_GUM_DIST_RECTANGULAR}; \
    rm_gum_mc_summary_values##S summary; \
    rm_gum_mc_result##S result; \
    CHECK(rm_gum_normal_cdf##S(0, out, &detail)); assert(out[0] == (T)0.5); \
    CHECK(rm_gum_normal_quantile##S((T)0.5, out, &detail)); assert(out[0] == 0); \
    CHECK(rm_gum_student_t_cdf##S(0, 10, out, &detail)); \
    CHECK(rm_gum_student_t_quantile##S((T)0.5, 10, out, &detail)); \
    CHECK(rm_gum_coverage_factor##S((T)0.5, 10, out, &detail)); \
    CHECK(rm_gum_expanded_uncertainty##S(1, (T)0.5, 10, out, &detail)); \
    CHECK(rm_gum_coverage_probability##S(1, 10, out, &detail)); \
    CHECK(rm_gum_type_b_degrees_of_freedom##S(1, out, &detail)); \
    CHECK(rm_gum_combined_standard_uncertainty##S(one, 1, two, 1, out, &detail)); assert(out[0] == 2); \
    CHECK(rm_gum_combined_standard_uncertainty_correlated##S(one, 1, two, 1, one, 1, out, &detail)); \
    CHECK(rm_gum_combined_standard_uncertainty_covariance##S(one, 1, one, 1, out, &detail)); \
    CHECK(rm_gum_effective_degrees_of_freedom##S(one, 1, two, 1, nu, 1, out, &detail)); \
    CHECK(rm_gum_uniform_open##S(state, out, &detail)); assert(out[0] > 0 && out[0] < 1); \
    CHECK(rm_gum_mc_summary##S(values, 6, (T)0.5, &summary, &detail)); assert(summary.standard_uncertainty > 0); \
    CHECK(rm_gum_sample##S(&distribution, random_word, &state, out, &detail)); \
    CHECK(rm_gum_monte_carlo_fixed##S(identity##S, NULL, &distribution, 1, random_word, &state, (T)0.5, x, 1, trials, 6, &summary, &detail)); \
    CHECK(rm_gum_monte_carlo_adaptive##S(identity##S, NULL, &distribution, 1, random_word, &state, (T)0.5, 1, x, 1, trials, 20000, &result, &detail)); \
    assert(result.trials == 20000 && result.batches == 2 && result.summary.standard_uncertainty > 0 && result.numerical_tolerance > 0); \
    CHECK(rm_gum_sensitivity_coefficients##S(taylor##S, &dual_stride, one, 1, coeff, 1, out, &detail)); assert(coeff[0] == 1); \
    CHECK(rm_gum_mixed_derivatives##S(taylor##S, &jet_stride, one, 1, 0, 0, out, &detail)); \
    CHECK(rm_gum_second_order_standard_uncertainty##S(taylor##S, &jet_stride, one, 1, two, 1, out, &detail)); \
    CHECK(rm_gum_uncertainty_budget##S(taylor##S, &dual_stride, one, 1, two, 1, nu, 1, one, 0, (T)0.5, coeff, 1, out, &detail)); \
    CHECK(rm_gum_uncertainty_contributions##S(one, 1, two, 1, coeff, 1, out, &detail)); \
    CHECK(rm_gum_contribution_shares##S(one, 1, two, 1, coeff, 1, out, &detail)); \
    CHECK(rm_gum_relative_uncertainty_power_model##S(one, 1, one, 1, two, 1, out, &detail)); \
    CHECK(rm_gum_output_covariance##S(one, 1, 1, one, 1, covariance, 1, &count, &detail)); \
    CHECK(rm_gum_output_correlation##S(covariance, 1, 1, coeff, 1, &count, &detail)); \
    CHECK(rm_gum_coverage_factor_trapezoidal##S((T)0.5, 0, out, &detail)); \
    CHECK(rm_gum_coverage_probability_trapezoidal##S(1, 0, out, &detail)); \
    CHECK(rm_gum_coverage_factor_arcsine##S((T)0.5, out, &detail)); \
    CHECK(rm_gum_coverage_region_probability##S(1, 1, out, &detail)); \
    CHECK(rm_gum_coverage_region_factor##S((T)0.5, 1, out, &detail)); \
    CHECK(rm_gum_monte_carlo_fixed_correlated##S(identity##S, NULL, one, 1, one, 1, random_word, &state, (T)0.5, scratch, 3, trials, 6, &summary, &detail)); \
    CHECK(rm_gum_type_a_evaluation##S(values, 6, out, &detail)); \
    CHECK(rm_gum_type_a_covariance_of_means##S(values, 6, values, 6, out, &detail)); \
    CHECK(rm_gum_type_a_correlation##S(values, 6, values, 6, out, &detail)); \
    CHECK(rm_gum_gum_validation##S(0, 1, -1, 1, 1, 1, out, &detail)); \
    CHECK(rm_gum_mc_multivariate_summary##S(values, 6, 1, estimate, 1, covariance, 1, &count, &detail)); \
    CHECK(rm_gum_mc_coverage_region_factor##S(values, 6, 1, estimate, 1, covariance, 1, (T)0.5, scratch, 7, out, &detail)); \
    CHECK(rm_gum_type_b_rectangular##S(1, out, &detail)); \
    CHECK(rm_gum_type_b_triangular##S(1, out, &detail)); \
    CHECK(rm_gum_type_b_arcsine##S(1, out, &detail)); \
    CHECK(rm_gum_type_b_trapezoidal##S(1, 0, out, &detail)); \
    CHECK(rm_gum_type_b_curvilinear_trapezoidal##S(1, 0, out, &detail)); \
    assert(isfinite(out[0])); \
} while (0)

int main(void) {
    RUN(double, );
    RUN(float, _f32);
    assert(rm_gum_error_kind(256 + RM_GUM_INVALID_INPUT) == RM_GUM_INVALID_INPUT);
    assert(strcmp(rm_gum_error_kind_name(RM_GUM_OK), "ok") == 0);
    assert(strlen(rm_gum_version()) > 0);
    puts("C examples: 43 numerical calls in each precision, buffers, callbacks and utilities");
    return 0;
}
