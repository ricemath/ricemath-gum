/* Copyright (c) 2026 Kevin J. Rice */
/* .Call wrappers over the C library of capi/ (ricemath_gum.h). */
#include <stdlib.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Random.h>
#include <R_ext/Rdynload.h>
#include "ricemath_gum.h"

enum {
    ID_normal_cdf,
    ID_normal_quantile,
    ID_student_t_cdf,
    ID_student_t_quantile,
    ID_coverage_factor,
    ID_expanded_uncertainty,
    ID_coverage_probability,
    ID_type_b_degrees_of_freedom,
    ID_coverage_factor_trapezoidal,
    ID_coverage_probability_trapezoidal,
    ID_coverage_factor_arcsine,
    ID_type_b_rectangular,
    ID_type_b_triangular,
    ID_type_b_arcsine,
    ID_type_b_trapezoidal,
    ID_type_b_curvilinear_trapezoidal,
    ID_combined_standard_uncertainty,
    ID_combined_standard_uncertainty_correlated,
    ID_combined_standard_uncertainty_covariance,
    ID_effective_degrees_of_freedom,
    ID_relative_uncertainty_power_model,
    ID_type_a_covariance_of_means,
    ID_type_a_correlation,
    ID_coverage_region_probability,
    ID_coverage_region_factor,
    ID_uniform_open,
    ID_mc_summary,
    ID_sample,
    ID_monte_carlo_fixed,
    ID_monte_carlo_adaptive,
    ID_monte_carlo_fixed_correlated,
    ID_sensitivity_coefficients,
    ID_mixed_derivatives,
    ID_second_order_standard_uncertainty,
    ID_uncertainty_budget,
    ID_uncertainty_contributions,
    ID_contribution_shares,
    ID_output_covariance,
    ID_output_correlation,
    ID_type_a_evaluation,
    ID_gum_validation,
    ID_mc_multivariate_summary,
    ID_mc_coverage_region_factor,
    ID_conformity_probability,
    ID_nonconformance_probability,
    ID_acceptance_limits,
    ID_guard_band_simple,
    ID_acceptance_limits_guarded,
    ID_conformity_decision,
    ID_measurement_capability_index,
    ID_test_uncertainty_ratio,
    ID_consumer_risk,
    ID_producer_risk,
    ID_en_number,
    ID_zeta_score,
    ID_z_score,
    ID_z_prime_score,
    ID_score_class,
    ID_degree_of_equivalence,
    ID_pairwise_degree_of_equivalence,
    ID_degree_of_equivalence_to_weighted_mean,
    ID_consistency_chi_square,
    ID_consensus_dersimonian_laird,
    ID_consensus_mandel_paule,
    ID_COUNT
};
static const char *const NAMES[] = {
    "normal_cdf",
    "normal_quantile",
    "student_t_cdf",
    "student_t_quantile",
    "coverage_factor",
    "expanded_uncertainty",
    "coverage_probability",
    "type_b_degrees_of_freedom",
    "coverage_factor_trapezoidal",
    "coverage_probability_trapezoidal",
    "coverage_factor_arcsine",
    "type_b_rectangular",
    "type_b_triangular",
    "type_b_arcsine",
    "type_b_trapezoidal",
    "type_b_curvilinear_trapezoidal",
    "combined_standard_uncertainty",
    "combined_standard_uncertainty_correlated",
    "combined_standard_uncertainty_covariance",
    "effective_degrees_of_freedom",
    "relative_uncertainty_power_model",
    "type_a_covariance_of_means",
    "type_a_correlation",
    "coverage_region_probability",
    "coverage_region_factor",
    "uniform_open",
    "mc_summary",
    "sample",
    "monte_carlo_fixed",
    "monte_carlo_adaptive",
    "monte_carlo_fixed_correlated",
    "sensitivity_coefficients",
    "mixed_derivatives",
    "second_order_standard_uncertainty",
    "uncertainty_budget",
    "uncertainty_contributions",
    "contribution_shares",
    "output_covariance",
    "output_correlation",
    "type_a_evaluation",
    "gum_validation",
    "mc_multivariate_summary",
    "mc_coverage_region_factor",
    "conformity_probability",
    "nonconformance_probability",
    "acceptance_limits",
    "guard_band_simple",
    "acceptance_limits_guarded",
    "conformity_decision",
    "measurement_capability_index",
    "test_uncertainty_ratio",
    "consumer_risk",
    "producer_risk",
    "en_number",
    "zeta_score",
    "z_score",
    "z_prime_score",
    "score_class",
    "degree_of_equivalence",
    "pairwise_degree_of_equivalence",
    "degree_of_equivalence_to_weighted_mean",
    "consistency_chi_square",
    "consensus_dersimonian_laird",
    "consensus_mandel_paule",
};

/* The model is an R function. An R error never crosses the library: it is kept and raised after. */
typedef struct { SEXP fn; int width; int failed; } model_ctx;
typedef struct { int seeded; uint64_t state; } rng_state;

static void call_model(model_ctx *m, const double *in, size_t n, double *out, int want)
{
    int err = 0, i;
    SEXP x, call, y;
    for (i = 0; i < want; i++) out[i] = R_NaN;
    if (m->failed) return;
    x = PROTECT(allocVector(REALSXP, (R_xlen_t)n));
    if (n > 0) memcpy(REAL(x), in, n * sizeof(double));
    call = PROTECT(lang2(m->fn, x));
    y = PROTECT(R_tryEvalSilent(call, R_GlobalEnv, &err));
    if (err || TYPEOF(y) != REALSXP || XLENGTH(y) != want) m->failed = 1;
    else memcpy(out, REAL(y), (size_t)want * sizeof(double));
    UNPROTECT(3);
}
static uint64_t next_random(void *ctx)
{
    rng_state *g = (rng_state *)ctx;
    uint64_t z, hi, lo;
    if (g->seeded) { /* SplitMix64 */
        z = (g->state += UINT64_C(0x9E3779B97F4A7C15));
        z = (z ^ (z >> 30)) * UINT64_C(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)) * UINT64_C(0x94D049BB133111EB);
        return z ^ (z >> 31);
    }
    GetRNGstate();
    hi = (uint64_t)(unif_rand() * 4294967296.0);
    lo = (uint64_t)(unif_rand() * 4294967296.0);
    PutRNGstate();
    return (hi << 32) | lo;
}
static uint64_t parse_u64(SEXP s)
{
    if (TYPEOF(s) == STRSXP) return (uint64_t)strtoull(CHAR(STRING_ELT(s, 0)), NULL, 10);
    return (uint64_t)asReal(s);
}
static uint32_t count32(SEXP s)
{
    double v = asReal(s);
    return (v >= 0 && v <= 4294967295.0) ? (uint32_t)v : 0;
}
/* list(code, argument, reason, value) */
static SEXP result(int32_t code, const rm_gum_error_detail *d, SEXP value)
{
    SEXP out, field, reason;
    PROTECT(value);
    out = PROTECT(allocVector(VECSXP, 4));
    field = PROTECT(mkString(d->field));
    reason = PROTECT(mkString(d->reason));
    SET_VECTOR_ELT(out, 0, ScalarInteger(code));
    SET_VECTOR_ELT(out, 1, field);
    SET_VECTOR_ELT(out, 2, reason);
    SET_VECTOR_ELT(out, 3, value);
    UNPROTECT(4);
    return out;
}
#define A(i) VECTOR_ELT(args, i)

#define T double
#define F(name) rm_gum_##name
#define W(name) name##_f64
#define F_DIST rm_gum_distribution
#define F_SUMMARY rm_gum_mc_summary_values
#define F_RESULT rm_gum_mc_result
#include "gum_impl.h"
#undef T
#undef F
#undef W
#undef F_DIST
#undef F_SUMMARY
#undef F_RESULT

#define T float
#define F(name) rm_gum_##name##_f32
#define W(name) name##_f32
#define F_DIST rm_gum_distribution_f32
#define F_SUMMARY rm_gum_mc_summary_values_f32
#define F_RESULT rm_gum_mc_result_f32
#include "gum_impl.h"

static SEXP gum_call(SEXP name, SEXP args, SEXP model, SEXP seed, SEXP single)
{
    const char *wanted = CHAR(STRING_ELT(name, 0));
    model_ctx m = {model, 0, 0};
    rng_state g = {0, 0};
    SEXP out;
    int id;
    for (id = 0; id < ID_COUNT; id++)
        if (strcmp(NAMES[id], wanted) == 0) break;
    if (seed != R_NilValue) {
        g.seeded = 1;
        g.state = parse_u64(seed);
    }
    out = PROTECT(asLogical(single) == 1 ? run_f32(id, args, &m, &g) : run_f64(id, args, &m, &g));
    if (m.failed) {
        SEXP text = PROTECT(eval(lang1(install("geterrmessage")), R_BaseEnv));
        error("the model function failed or did not return a number: %s", CHAR(STRING_ELT(text, 0)));
    }
    UNPROTECT(1);
    return out;
}
static SEXP gum_version(void) { return mkString(rm_gum_version()); }
static SEXP gum_error_kind(SEXP code) { return ScalarInteger(rm_gum_error_kind(asInteger(code))); }
static SEXP gum_error_kind_name(SEXP code) { return mkString(rm_gum_error_kind_name(asInteger(code))); }

static const R_CallMethodDef methods[] = {
    {"gum_call", (DL_FUNC)&gum_call, 5},
    {"gum_version", (DL_FUNC)&gum_version, 0},
    {"gum_error_kind", (DL_FUNC)&gum_error_kind, 1},
    {"gum_error_kind_name", (DL_FUNC)&gum_error_kind_name, 1},
    {NULL, NULL, 0}
};
void R_init_ricemathgum(DllInfo *dll)
{
    R_registerRoutines(dll, NULL, methods, NULL, NULL);
    R_useDynamicSymbols(dll, FALSE);
}
