/* C99 example: first-order propagation and independent Monte Carlo inputs. */
#include "ricemath_gum.h"
#include <stdio.h>

static uint64_t splitmix(void *ctx) {
    uint64_t *state = ctx;
    uint64_t z = (*state += UINT64_C(0x9E3779B97F4A7C15));
    z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
    z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
    return z ^ (z >> 31);
}

static double product(const double *x, size_t n, void *ctx) {
    (void)n;
    (void)ctx;
    return x[0] * x[1];
}

int main(void) {
    static const double c[] = {1, 2, -1};
    static const double u[] = {0.1, 0.2, 0.3};
    static const double nu[] = {9, 4, 50};
    static const rm_gum_distribution inputs[] = {
        {10, 0.2, 0, RM_GUM_DIST_NORMAL},
        {1, 3, 0, RM_GUM_DIST_RECTANGULAR}
    };
    static double values[20000];
    double x[2];
    double uc;
    double degrees;
    double factor;
    double expanded;
    double out;
    float factor_f32;
    uint64_t seed = 1;
    rm_gum_mc_summary_values summary;
    rm_gum_error_detail detail;
    int32_t status;
    if (rm_gum_combined_standard_uncertainty(c, 3, u, 3, &uc, NULL) != 0) { return 1; }
    printf("combined_standard_uncertainty: %.15g\n", uc);
    if (rm_gum_effective_degrees_of_freedom(c, 3, u, 3, nu, 3, &degrees, NULL) != 0) { return 1; }
    printf("effective_degrees_of_freedom: %.15g\n", degrees);
    if (rm_gum_coverage_factor(0.95, degrees, &factor, NULL) != 0) { return 1; }
    printf("coverage_factor: %.15g\n", factor);
    if (rm_gum_expanded_uncertainty(uc, 0.95, degrees, &expanded, NULL) != 0) { return 1; }
    printf("expanded_uncertainty: %.15g\n", expanded);
    if (rm_gum_monte_carlo_fixed(product, NULL, inputs, 2, splitmix, &seed,
                                0.95, x, 2, values, 20000, &summary, NULL) != 0) { return 1; }
    printf("monte_carlo_fixed: %.15g %.15g %.15g %.15g\n", summary.mean,
           summary.standard_uncertainty, summary.symmetric_low, summary.symmetric_high);
    if (rm_gum_coverage_factor_f32(0.95f, 10, &factor_f32, NULL) != 0) { return 1; }
    printf("coverage_factor_f32: %.6g\n", (double)factor_f32);
    status = rm_gum_normal_quantile(1.5, &out, &detail);
    printf("normal_quantile: %d %d %s %d %s\n", (int)status,
           (int)rm_gum_error_kind(status), rm_gum_error_kind_name(status),
           (int)((status >> 8) - 1), detail.field);
    return 0;
}
