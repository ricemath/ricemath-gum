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
typedef T real##S; \
static real##S identity##S(const real##S *x, size_t n, void *ctx) { \
    (void)n; (void)ctx; return x[0]; \
} \
static real##S taylor##S(const real##S *x, size_t n, void *ctx, real##S *out) { \
    size_t stride = *(const size_t *)ctx; \
    (void)n; \
    for (size_t i = 1; i < stride; ++i) out[i - 1] = x[i]; \
    return x[0]; \
}
CALLBACKS(double, )
CALLBACKS(float, _f32)

static void check_status(int32_t code, const rm_gum_error_detail *detail, const char *call) {
    if (code != RM_GUM_OK) {
        fprintf(stderr, "%s: %d %s %s\n", call, code, detail->field, detail->reason);
    }
    assert(code == RM_GUM_OK);
}

#define CHECK(call) check_status((call), &ctx->detail, #call)

#define CASE(T, S) \
typedef struct { \
    T one[1]; \
    T two[1]; \
    T nu[1]; \
    T out[10]; \
    T coeff[1]; \
    T covariance[1]; \
    T estimate[1]; \
    T values[6]; \
    T scratch[7]; \
    T x[1]; \
    T trials[20000]; \
    uint32_t count; \
    uint64_t state; \
    size_t dual_stride; \
    size_t jet_stride; \
    rm_gum_error_detail detail; \
    rm_gum_distribution##S distribution; \
    rm_gum_mc_summary_values##S summary; \
    rm_gum_mc_result##S result; \
} example##S;
CASE(double, )
CASE(float, _f32)

#define PROBABILITY(T, S) \
static void probability##S(example##S *ctx) { \
    CHECK(rm_gum_normal_cdf##S(0, ctx->out, &ctx->detail)); assert(ctx->out[0] == (T)0.5); \
    CHECK(rm_gum_normal_quantile##S((T)0.5, ctx->out, &ctx->detail)); assert(ctx->out[0] == 0); \
    CHECK(rm_gum_student_t_cdf##S(0, 10, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_student_t_quantile##S((T)0.5, 10, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_coverage_factor##S((T)0.5, 10, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_expanded_uncertainty##S(1, (T)0.5, 10, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_coverage_probability##S(1, 10, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_b_degrees_of_freedom##S(1, ctx->out, &ctx->detail)); \
}
PROBABILITY(double, )
PROBABILITY(float, _f32)

#define COMBINATION(T, S) \
static void combination##S(example##S *ctx) { \
    CHECK(rm_gum_combined_standard_uncertainty##S(ctx->one, 1, ctx->two, 1, ctx->out, &ctx->detail)); assert(ctx->out[0] == 2); \
    CHECK(rm_gum_combined_standard_uncertainty_correlated##S(ctx->one, 1, ctx->two, 1, ctx->one, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_combined_standard_uncertainty_covariance##S(ctx->one, 1, ctx->one, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_effective_degrees_of_freedom##S(ctx->one, 1, ctx->two, 1, ctx->nu, 1, ctx->out, &ctx->detail)); \
}
COMBINATION(double, )
COMBINATION(float, _f32)

#define SAMPLING(T, S) \
static void sampling##S(example##S *ctx) { \
    CHECK(rm_gum_uniform_open##S(ctx->state, ctx->out, &ctx->detail)); assert(ctx->out[0] > 0 && ctx->out[0] < 1); \
    CHECK(rm_gum_mc_summary##S(ctx->values, 6, (T)0.5, &ctx->summary, &ctx->detail)); assert(ctx->summary.standard_uncertainty > 0); \
    CHECK(rm_gum_sample##S(&ctx->distribution, random_word, &ctx->state, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_monte_carlo_fixed##S(identity##S, NULL, &ctx->distribution, 1, random_word, &ctx->state, (T)0.5, ctx->x, 1, ctx->trials, 6, &ctx->summary, &ctx->detail)); \
    CHECK(rm_gum_monte_carlo_adaptive##S(identity##S, NULL, &ctx->distribution, 1, random_word, &ctx->state, (T)0.5, 1, ctx->x, 1, ctx->trials, 20000, &ctx->result, &ctx->detail)); \
    assert(ctx->result.trials == 20000 && ctx->result.batches == 2 && ctx->result.summary.standard_uncertainty > 0 && ctx->result.numerical_tolerance > 0); \
}
SAMPLING(double, )
SAMPLING(float, _f32)

#define DERIVATIVES(T, S) \
static void derivatives##S(example##S *ctx) { \
    CHECK(rm_gum_sensitivity_coefficients##S(taylor##S, &ctx->dual_stride, ctx->one, 1, ctx->coeff, 1, ctx->out, &ctx->detail)); assert(ctx->coeff[0] == 1); \
    CHECK(rm_gum_mixed_derivatives##S(taylor##S, &ctx->jet_stride, ctx->one, 1, 0, 0, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_second_order_standard_uncertainty##S(taylor##S, &ctx->jet_stride, ctx->one, 1, ctx->two, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_uncertainty_budget##S(taylor##S, &ctx->dual_stride, ctx->one, 1, ctx->two, 1, ctx->nu, 1, ctx->one, 0, (T)0.5, ctx->coeff, 1, ctx->out, &ctx->detail)); \
}
DERIVATIVES(double, )
DERIVATIVES(float, _f32)

#define CONTRIBUTIONS(T, S) \
static void contributions##S(example##S *ctx) { \
    CHECK(rm_gum_uncertainty_contributions##S(ctx->one, 1, ctx->two, 1, ctx->coeff, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_contribution_shares##S(ctx->one, 1, ctx->two, 1, ctx->coeff, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_relative_uncertainty_power_model##S(ctx->one, 1, ctx->one, 1, ctx->two, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_output_covariance##S(ctx->one, 1, 1, ctx->one, 1, ctx->covariance, 1, &ctx->count, &ctx->detail)); \
    CHECK(rm_gum_output_correlation##S(ctx->covariance, 1, 1, ctx->coeff, 1, &ctx->count, &ctx->detail)); \
    CHECK(rm_gum_coverage_factor_trapezoidal##S((T)0.5, 0, ctx->out, &ctx->detail)); \
}
CONTRIBUTIONS(double, )
CONTRIBUTIONS(float, _f32)

#define REGIONS(T, S) \
static void regions##S(example##S *ctx) { \
    CHECK(rm_gum_coverage_probability_trapezoidal##S(1, 0, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_coverage_factor_arcsine##S((T)0.5, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_coverage_region_probability##S(1, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_coverage_region_factor##S((T)0.5, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_monte_carlo_fixed_correlated##S(identity##S, NULL, ctx->one, 1, ctx->one, 1, random_word, &ctx->state, (T)0.5, ctx->scratch, 3, ctx->trials, 6, &ctx->summary, &ctx->detail)); \
}
REGIONS(double, )
REGIONS(float, _f32)

#define STATISTICS(T, S) \
static void statistics##S(example##S *ctx) { \
    CHECK(rm_gum_type_a_evaluation##S(ctx->values, 6, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_a_covariance_of_means##S(ctx->values, 6, ctx->values, 6, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_a_correlation##S(ctx->values, 6, ctx->values, 6, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_gum_validation##S(0, 1, -1, 1, 1, 1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_mc_multivariate_summary##S(ctx->values, 6, 1, ctx->estimate, 1, ctx->covariance, 1, &ctx->count, &ctx->detail)); \
    CHECK(rm_gum_mc_coverage_region_factor##S(ctx->values, 6, 1, ctx->estimate, 1, ctx->covariance, 1, (T)0.5, ctx->scratch, 7, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_b_rectangular##S(1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_b_triangular##S(1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_b_arcsine##S(1, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_b_trapezoidal##S(1, 0, ctx->out, &ctx->detail)); \
    CHECK(rm_gum_type_b_curvilinear_trapezoidal##S(1, 0, ctx->out, &ctx->detail)); \
    assert(isfinite(ctx->out[0])); \
}
STATISTICS(double, )
STATISTICS(float, _f32)

#define RUN(T, S) \
static void run##S(void) { \
    example##S ctx = { \
        .one = {1}, .two = {2}, .nu = {10}, \
        .values = {-2, -1, 0, 1, 2, 3}, \
        .state = UINT64_C(1) << 63, \
        .dual_stride = 2, .jet_stride = 10, \
        .distribution = {0, 2, 0, RM_GUM_DIST_RECTANGULAR} \
    }; \
    probability##S(&ctx); \
    combination##S(&ctx); \
    sampling##S(&ctx); \
    derivatives##S(&ctx); \
    contributions##S(&ctx); \
    regions##S(&ctx); \
    statistics##S(&ctx); \
}
RUN(double, )
RUN(float, _f32)

int main(void) {
    run();
    run_f32();
    assert(rm_gum_error_kind(256 + RM_GUM_INVALID_INPUT) == RM_GUM_INVALID_INPUT);
    assert(strcmp(rm_gum_error_kind_name(RM_GUM_OK), "ok") == 0);
    assert(strlen(rm_gum_version()) > 0);
    puts("C examples: 43 numerical calls in each precision, buffers, callbacks and utilities");
    return 0;
}
