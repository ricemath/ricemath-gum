/* C99 ABI and behavior checks for both floating point types. */
#include "ricemath_gum.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
static unsigned checks;
static int failed;
static void check(int condition, const char *name) {
    ++checks;
    if (!condition) { printf("FAIL: %s\n", name); failed = 1; }
}
#define CHECK(expr) check((expr), #expr)
#define OFFSET(record, field, bytes) CHECK(offsetof(record, field) == (bytes))
#define FINITE(call) do { CHECK((call) == 0); CHECK(isfinite(out)); } while (0)
static uint64_t splitmix(void *ctx) {
    uint64_t *state = ctx; uint64_t z = (*state += UINT64_C(0x9E3779B97F4A7C15));
    z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
    return z ^ (z >> 31);
}
#define TEST_TYPE(T, S, EPS, DSIZE, RSIZE) \
static T first##S(const T *x, size_t n, void *ctx) { (void)n; (void)ctx; return x[0]; } \
static void scalar##S(void) { \
    T out = 0; T factor = 0; T quantile = 0; const T c[] = {3, 4}; const T u[] = {1, 1}; \
    CHECK(rm_gum_normal_cdf##S(0, &out, NULL) == 0); CHECK(out == (T)0.5); CHECK(rm_gum_student_t_cdf##S(0, 3, &out, NULL) == 0); \
    CHECK(fabs((double)out - 0.5) <= (EPS)); CHECK(rm_gum_combined_standard_uncertainty##S(c, 2, u, 2, &out, NULL) == 0); \
    CHECK(fabs((double)out / 5 - 1) <= (EPS)); CHECK(rm_gum_coverage_factor##S((T)0.95, (T)1e6, &factor, NULL) == 0); \
    CHECK(rm_gum_normal_quantile##S((T)0.975, &quantile, NULL) == 0); CHECK(fabs((double)factor - (double)quantile) <= 1e-5); FINITE(rm_gum_normal_cdf##S((T)(sizeof(T) == sizeof(float) ? -10 : -37.5), &out, NULL)); \
    FINITE(rm_gum_normal_quantile##S((T)(sizeof(T) == sizeof(float) ? 1e-30 : 1e-300), &out, NULL)); FINITE(rm_gum_student_t_cdf##S((T)-1e8, (T)0.5, &out, NULL)); \
    FINITE(rm_gum_student_t_quantile##S((T)1e-10, (T)0.5, &out, NULL)); FINITE(rm_gum_coverage_factor##S((T)0.5, 1, &out, NULL)); FINITE(rm_gum_expanded_uncertainty##S(0, (T)0.95, 2, &out, NULL)); \
    FINITE(rm_gum_coverage_probability##S(0, 1, &out, NULL)); FINITE(rm_gum_type_b_degrees_of_freedom##S((T)0.5, &out, NULL)); \
    { const T a[] = {(T)1.0396036015931702}; const T b[] = {(T)3.8247319403238245}; const T nu[] = {50}; FINITE(rm_gum_effective_degrees_of_freedom##S(a, 1, b, 1, nu, 1, &out, NULL)); } \
    { const T a[] = {(T)-0.002173083131720221}; const T b[] = {(T)0.008765454478991595}; FINITE(rm_gum_combined_standard_uncertainty##S(a, 1, b, 1, &out, NULL)); } \
    { const T a[] = {(T)-0.11063790312305338}; const T b[] = {(T)0.0019507082519401692}; const T r[] = {1}; FINITE(rm_gum_combined_standard_uncertainty_correlated##S(a, 1, b, 1, r, 1, &out, NULL)); } \
    { const T a[] = {(T)-0.018203144528501282}; const T v[] = {(T)0.16339077404284894}; FINITE(rm_gum_combined_standard_uncertainty_covariance##S(a, 1, v, 1, &out, NULL)); } FINITE(rm_gum_uniform_open##S(0, &out, NULL)); CHECK(out > 0 && out < 1); \
    out = -123; CHECK(rm_gum_normal_quantile##S((T)1.5, &out, NULL) == 257); CHECK(out == -123); CHECK(rm_gum_combined_standard_uncertainty##S(c, 2, u, 1, &out, NULL) == 769); \
} \
static void layout##S(void) { \
    CHECK(sizeof(rm_gum_distribution##S) == (DSIZE)); OFFSET(rm_gum_distribution##S, a, 0); OFFSET(rm_gum_distribution##S, b, sizeof(T)); \
    OFFSET(rm_gum_distribution##S, c, 2 * sizeof(T)); OFFSET(rm_gum_distribution##S, kind, 3 * sizeof(T)); \
    CHECK(sizeof(((rm_gum_distribution##S *)0)->kind) == sizeof(int32_t)); CHECK(sizeof(rm_gum_mc_summary_values##S) == 6 * sizeof(T)); \
    OFFSET(rm_gum_mc_summary_values##S, mean, 0); OFFSET(rm_gum_mc_summary_values##S, standard_uncertainty, sizeof(T)); \
    OFFSET(rm_gum_mc_summary_values##S, symmetric_low, 2 * sizeof(T)); OFFSET(rm_gum_mc_summary_values##S, symmetric_high, 3 * sizeof(T)); \
    OFFSET(rm_gum_mc_summary_values##S, shortest_low, 4 * sizeof(T)); OFFSET(rm_gum_mc_summary_values##S, shortest_high, 5 * sizeof(T)); CHECK(sizeof(rm_gum_mc_result##S) == (RSIZE)); OFFSET(rm_gum_mc_result##S, summary, 0); \
    OFFSET(rm_gum_mc_result##S, trials, 6 * sizeof(T)); OFFSET(rm_gum_mc_result##S, batches, 6 * sizeof(T) + 8); OFFSET(rm_gum_mc_result##S, numerical_tolerance, 6 * sizeof(T) + 16); \
} \
static void monte_carlo##S(void) { \
    static T values[400000]; T small[] = {3, 1, 2, 5, 4}; T x[1]; T out = 0; \
    rm_gum_mc_summary_values##S summary; rm_gum_mc_result##S result; \
    rm_gum_distribution##S d = {10, 2, 0, RM_GUM_DIST_NORMAL}; \
    uint64_t seed = 11; CHECK(rm_gum_mc_summary##S(small, 5, (T)0.5, &summary, NULL) == 0); CHECK(summary.mean == 3); \
    for (size_t i = 0; i < 5; ++i) { CHECK(small[i] == (T)(i + 1)); } \
    CHECK(rm_gum_monte_carlo_fixed##S(first##S, NULL, &d, 1, splitmix, &seed, (T)0.95, x, 1, values, 20000, &summary, NULL) == 0); \
    CHECK(fabs((double)summary.mean - 10) < 0.1); CHECK(fabs((double)summary.standard_uncertainty - 2) < 0.1); \
    seed = 21; CHECK(rm_gum_monte_carlo_adaptive##S(first##S, NULL, &d, 1, splitmix, &seed, (T)0.95, 2, x, 1, values, 400000, &result, NULL) == 0); \
    for (int32_t kind = RM_GUM_DIST_RECTANGULAR; kind <= RM_GUM_DIST_ARCSINE; ++kind) { \
        d.a = -1; d.b = kind == RM_GUM_DIST_TRIANGULAR ? 0 : 1; d.c = 1; d.kind = kind; \
        CHECK(rm_gum_sample##S(&d, splitmix, &seed, &out, NULL) == 0); CHECK(out >= -1 && out <= 1); \
    } \
    CHECK(rm_gum_sample##S(&d, NULL, NULL, &out, NULL) == 516); \
    d.kind = 7; CHECK(rm_gum_sample##S(&d, splitmix, &seed, &out, NULL) == 257); \
}
/* Given a square model, both exports return exact derivatives in both types. */
#define DERIVATIVE_TEST(T, S) \
static T dual_square##S(const T *x, size_t n, void *ctx, T d[]) { \
    (void)ctx; size_t j = n == 1 ? 0 : 2; \
    d[0] = x[1] * x[j] + x[0] * x[j+1]; return x[0] * x[j]; \
} \
static T jet_square##S(const T *x, size_t n, void *ctx, T d[]) { \
    (void)n; (void)ctx; \
    const unsigned ps[] = {0,1,0,2,1,0,3,2,1,0}; const unsigned pt[] = {0,0,1,0,1,2,0,1,2,3}; \
    for (size_t k = 1; k < 10; ++k) { d[k-1] = 0; \
        for (size_t i = 0; i < 10; ++i) { for (size_t j = 0; j < 10; ++j) { \
            if (ps[i]+ps[j] == ps[k] && pt[i]+pt[j] == pt[k]) { d[k-1] += x[i]*x[j]; } \
        } } \
    } return x[0]*x[0]; \
} \
static T jet_polynomial##S(const T *x, size_t n, void *ctx, T d[]) { \
    T a[10]; a[0] = jet_square##S(x, n, ctx, &a[1]); const T *b = n == 1 ? x : x+10; \
    const unsigned ps[] = {0,1,0,2,1,0,3,2,1,0}; const unsigned pt[] = {0,0,1,0,1,2,0,1,2,3}; \
    for (size_t k = 1; k < 10; ++k) { d[k-1] = 0; \
        for (size_t i = 0; i < 10; ++i) { for (size_t j = 0; j < 10; ++j) { \
            if (ps[i]+ps[j] == ps[k] && pt[i]+pt[j] == pt[k]) { d[k-1] += a[i]*b[j]; } \
        } } \
    } return a[0]*b[0]; \
} \
static T no_value##S(const T *x, size_t n, void *ctx, T d[]) { \
    (void)x; (void)n; (void)ctx; d[0] = (T)NAN; return 1; \
} \
static void derivatives##S(void) { \
    const T x[] = {3}; T c[] = {-1}; T y = -1; T out[10] = {0}; rm_gum_error_detail detail; \
    CHECK(rm_gum_sensitivity_coefficients##S(dual_square##S, NULL, x, 1, c, 1, &y, &detail) == 0); \
    CHECK(y == 9 && c[0] == 6); \
    CHECK(rm_gum_mixed_derivatives##S(jet_square##S, NULL, x, 1, 0, 0, out, &detail) == 0); \
    CHECK(out[0] == 9 && out[1] == 6 && out[2] == 6 && out[3] == 2 && out[4] == 2 && out[9] == 0); \
    CHECK(rm_gum_sensitivity_coefficients##S(NULL, NULL, x, 1, c, 1, &y, &detail) == 260); \
    CHECK(rm_gum_sensitivity_coefficients##S(dual_square##S, NULL, x, 1, c, 0, &y, &detail) == 1281); \
    CHECK(rm_gum_mixed_derivatives##S(jet_square##S, NULL, x, 1, 1, 0, out, &detail) == 1281); \
    CHECK(strcmp(detail.field, "i") == 0); \
    CHECK(rm_gum_mixed_derivatives##S(jet_polynomial##S, NULL, x, 1, 0, 0, out, &detail) == 0); \
    CHECK(out[0] == 27 && out[3] == 18 && out[6] == 6 && out[7] == 6 && out[8] == 6 && out[9] == 6); \
    { const T pair[] = {2, 3}; T cs[2]; \
      CHECK(rm_gum_sensitivity_coefficients##S(dual_square##S, NULL, pair, 2, cs, 2, &y, &detail) == 0); \
      CHECK(y == 6 && cs[0] == 3 && cs[1] == 2); \
      CHECK(rm_gum_mixed_derivatives##S(jet_polynomial##S, NULL, pair, 2, 0, 1, out, &detail) == 0); \
      CHECK(out[0] == 12 && out[1] == 12 && out[2] == 4 && out[3] == 6 && out[4] == 4 && out[7] == 2 && out[8] == 0); } \
    y = -1; c[0] = -2; out[0] = -3; \
    CHECK(rm_gum_sensitivity_coefficients##S(no_value##S, NULL, x, 1, c, 1, &y, &detail) == 2); \
    CHECK(y == -1 && c[0] == -2); \
    CHECK(rm_gum_mixed_derivatives##S(no_value##S, NULL, x, 1, 0, 0, out, &detail) == 2); \
    CHECK(out[0] == -3); \
}
DERIVATIVE_TEST(double, )
DERIVATIVE_TEST(float, _f32)
TEST_TYPE(double, , 1e-14, 32, 72)
TEST_TYPE(float, _f32, 1e-6, 16, 48)
/* Given invalid inputs, details identify the core field; success clears every byte. */
static void error_details(void) {
    rm_gum_error_detail detail;
    const unsigned char *bytes = (const unsigned char *)&detail;
    static const double c[] = {1, 2};
    static const double u[] = {0.1};
    double out = 0;
    CHECK(sizeof(rm_gum_error_detail) == 208);
    OFFSET(rm_gum_error_detail, code, 0); OFFSET(rm_gum_error_detail, set, 4);
    OFFSET(rm_gum_error_detail, expected, 8); OFFSET(rm_gum_error_detail, found, 16);
    OFFSET(rm_gum_error_detail, index, 24); OFFSET(rm_gum_error_detail, expected_value, 32);
    OFFSET(rm_gum_error_detail, found_value, 40); OFFSET(rm_gum_error_detail, field, 48);
    OFFSET(rm_gum_error_detail, reason, 80);
    memset(&detail, 0xff, sizeof(detail));
    CHECK(rm_gum_normal_quantile(1.5, &out, &detail) == 257);
    CHECK(detail.code == 257); CHECK(strcmp(detail.field, "p") == 0);
    CHECK(detail.reason[0] != '\0'); CHECK(detail.set == 0);
    CHECK(rm_gum_combined_standard_uncertainty(c, 2, u, 1, &out, &detail) == 769);
    CHECK(detail.code == 769); CHECK(strcmp(detail.field, "u") == 0);
    CHECK(rm_gum_normal_cdf(0, &out, &detail) == 0);
    for (size_t i = 0; i < sizeof(detail); ++i) { CHECK(bytes[i] == 0); }
}
/* Given the additional functions, both precisions expose the core results. */
#define ADDITIONS(T, S) \
static void additions##S(void) { \
    T out = 0; const T a[] = {1, 3}; const T u[] = {1, 1}; const T c[] = {1, 1}; const T v[] = {1, 0, 0, 1}; T matrix[4]; T parts[2]; T fields[5]; T work[20]; T values[20]; uint32_t done = 9; rm_gum_error_detail detail; \
    CHECK(rm_gum_type_b_rectangular##S(0, &out, NULL) == 0); CHECK(out == 0); \
    CHECK(rm_gum_type_b_triangular##S(0, &out, NULL) == 0); CHECK(out == 0); \
    CHECK(rm_gum_type_b_arcsine##S(0, &out, NULL) == 0); CHECK(out == 0); \
    CHECK(rm_gum_type_b_trapezoidal##S(0, 0, &out, NULL) == 0); CHECK(out == 0); \
    CHECK(rm_gum_type_b_curvilinear_trapezoidal##S(0, 0, &out, NULL) == 0); CHECK(out == 0); \
    CHECK(rm_gum_coverage_factor_trapezoidal##S((T)0.5, 0, &out, NULL) == 0); CHECK(out > 0); \
    CHECK(rm_gum_coverage_probability_trapezoidal##S(0, 0, &out, NULL) == 0); CHECK(out == 0); \
    CHECK(rm_gum_coverage_factor_arcsine##S((T)0.5, &out, NULL) == 0); CHECK(out > 0); \
    CHECK(rm_gum_coverage_region_probability##S(0, 2, &out, NULL) == 0); CHECK(out == 0); \
    CHECK(rm_gum_coverage_region_factor##S((T)0.5, 2, &out, NULL) == 0); CHECK(out > 0); \
    CHECK(rm_gum_relative_uncertainty_power_model##S(c, 2, a, 2, u, 2, &out, NULL) == 0); CHECK(out > 1); \
    CHECK(rm_gum_uncertainty_contributions##S(c, 2, u, 2, parts, 2, &out, NULL) == 0); CHECK(parts[0] == 1 && parts[1] == 1); \
    CHECK(rm_gum_contribution_shares##S(c, 2, u, 2, parts, 2, &out, NULL) == 0); CHECK(parts[0] == (T)0.5 && parts[1] == (T)0.5); \
    CHECK(rm_gum_output_covariance##S(v, 4, 2, v, 4, matrix, 4, &done, NULL) == 0); CHECK(done == 0 && matrix[0] == 1 && matrix[1] == 0 && matrix[3] == 1); \
    CHECK(rm_gum_output_correlation##S(v, 4, 2, matrix, 4, &done, NULL) == 0); CHECK(matrix[0] == 1 && matrix[3] == 1); \
    CHECK(rm_gum_type_a_evaluation##S(a, 2, fields, NULL) == 0); CHECK(fields[0] == 2 && fields[2] == 1 && fields[3] == 1); \
    CHECK(rm_gum_type_a_covariance_of_means##S(a, 2, a, 2, &out, NULL) == 0); CHECK(out == 1); \
    CHECK(rm_gum_type_a_correlation##S(a, 2, a, 2, &out, NULL) == 0); CHECK(out == 1); \
    CHECK(rm_gum_gum_validation##S(2, 1, 1, 3, 1, 2, fields, NULL) == 0); CHECK(fields[0] == 0 && fields[1] == 0 && fields[3] == 1); \
    CHECK(rm_gum_mc_multivariate_summary##S(a, 2, 1, parts, 1, matrix, 1, &done, NULL) == 0); CHECK(parts[0] == 2 && matrix[0] == 2); \
    CHECK(rm_gum_mc_coverage_region_factor##S(a, 2, 1, parts, 1, matrix, 1, (T)0.5, work, 3, &out, NULL) == 0); CHECK(out > 0); \
    CHECK(rm_gum_second_order_standard_uncertainty##S(jet_square##S, NULL, a, 1, u, 1, &out, NULL) == 0); CHECK(fabs((double)out - sqrt(6)) < 1e-5); \
    { const T pair[] = {2, 3}; CHECK(rm_gum_second_order_standard_uncertainty##S(jet_polynomial##S, NULL, pair, 2, u, 2, &out, NULL) == 0); CHECK(fabs((double)out - sqrt(202)) < 1e-5); } \
    { const T nu[] = {(T)INFINITY}; CHECK(rm_gum_uncertainty_budget##S(dual_square##S, NULL, a, 1, u, 1, nu, 1, v, 0, (T)0.5, parts, 1, fields, NULL) == 0); CHECK(fields[0] == 1 && fields[1] == 2 && parts[0] == 2); } \
    { uint64_t seed = 11; const T mean[] = {2}; const T cov[] = {0}; rm_gum_mc_summary_values##S summary; CHECK(rm_gum_monte_carlo_fixed_correlated##S(first##S, NULL, mean, 1, cov, 1, splitmix, &seed, (T)0.5, work, 20, values, 20, &summary, NULL) == 0); CHECK(summary.mean == 2 && summary.standard_uncertainty == 0); } \
    out = -123; CHECK(rm_gum_type_b_rectangular##S(-1, &out, &detail) == 257); CHECK(out == -123 && strcmp(detail.field, "half_width") == 0); \
    CHECK(rm_gum_coverage_region_factor##S((T)0.5, 0, &out, &detail) == 513); CHECK(out == -123 && strcmp(detail.field, "m") == 0); \
    CHECK(rm_gum_second_order_standard_uncertainty##S(NULL, NULL, a, 1, u, 1, &out, &detail) == 260); CHECK(out == -123); CHECK(rm_gum_contribution_shares##S(c, 2, u, 2, parts, 1, &out, &detail) == 1281); CHECK(strcmp(detail.field, "out") == 0); \
    CHECK(rm_gum_output_correlation##S(v, 4, 2, matrix, 4, NULL, &detail) == 1540); \
}
ADDITIONS(double, )
ADDITIONS(float, _f32)
int main(void) {
    error_details(); derivatives(); derivatives_f32(); additions(); additions_f32();
    static const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence",
                                       "null_pointer", "panic", "unknown_error"};
    layout(); layout_f32(); scalar(); scalar_f32(); monte_carlo(); monte_carlo_f32();
    for (int32_t i = 0; i < 7; ++i) { CHECK(strcmp(rm_gum_error_kind_name(i), names[i]) == 0); }
    CHECK(rm_gum_error_kind(769) == 1); CHECK(strcmp(rm_gum_error_kind_name(257), "invalid_input") == 0);
    CHECK(strcmp(rm_gum_error_kind_name(99), "unknown") == 0); CHECK(rm_gum_version()[0] != '\0');
    printf("%u checks\n", checks); return failed;
}
