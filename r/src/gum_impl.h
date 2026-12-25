/* Copyright (c) 2026 Kevin J. Rice */
/* Included two times by gum.c: T is the number type, F(name) the C name, W(name) the wrapper. */

static T *W(vec)(SEXP s, size_t *n)
{
    R_xlen_t len = XLENGTH(s), i;
    T *out = (T *)R_alloc((size_t)(len > 0 ? len : 1), sizeof(T));
    for (i = 0; i < len; i++) out[i] = (T)REAL(s)[i];
    *n = (size_t)len;
    return out;
}
static T *W(room)(size_t n)
{
    T *out = (T *)R_alloc(n > 0 ? n : 1, sizeof(T));
    memset(out, 0, (n > 0 ? n : 1) * sizeof(T));
    return out;
}
static SEXP W(give)(const T *x, size_t n)
{
    SEXP out = allocVector(REALSXP, (R_xlen_t)n);
    size_t i;
    for (i = 0; i < n; i++) REAL(out)[i] = (double)x[i];
    return out;
}
#define ONE(s) ((T)asReal(s))
#define VEC(name, s) size_t name##_n; T *name = W(vec)(s, &name##_n)
#define DONE(x, n) return result(code, &d, code ? R_NilValue : W(give)(x, n))
#define SCALAR1(name) case ID_##name: { code = F(name)(ONE(A(0)), &y, &d); DONE(&y, 1); }
#define SCALAR2(name) case ID_##name: { code = F(name)(ONE(A(0)), ONE(A(1)), &y, &d); DONE(&y, 1); }
#define SCALAR3(name) case ID_##name: { code = F(name)(ONE(A(0)), ONE(A(1)), ONE(A(2)), &y, &d); DONE(&y, 1); }
#define SCV(name, nout, ...) case ID_##name: { T o[3] = {0, 0, 0}; code = F(name)(__VA_ARGS__, o, &d); DONE(o, nout); }
#define SLICE2(name) case ID_##name: { VEC(a, A(0)); VEC(b, A(1)); code = F(name)(a, a_n, b, b_n, &y, &d); DONE(&y, 1); }
#define SLICE3(name) case ID_##name: { VEC(a, A(0)); VEC(b, A(1)); VEC(c, A(2)); code = F(name)(a, a_n, b, b_n, c, c_n, &y, &d); DONE(&y, 1); }

static T W(model)(const T *x, size_t n, void *ctx)
{
    double v = 0;
    double *in = (double *)R_alloc(n > 0 ? n : 1, sizeof(double));
    size_t i;
    for (i = 0; i < n; i++) in[i] = (double)x[i];
    call_model((model_ctx *)ctx, in, n, &v, 1);
    return (T)v;
}
/* width 2: dual numbers; width 10: jets. The callback gives value and coefficients. */
static T W(taylor)(const T *x, size_t n, void *ctx, T *out)
{
    model_ctx *m = (model_ctx *)ctx;
    double v[10] = {0};
    size_t len = n * (size_t)m->width, i;
    double *in = (double *)R_alloc(len > 0 ? len : 1, sizeof(double));
    for (i = 0; i < len; i++) in[i] = (double)x[i];
    call_model(m, in, len, v, m->width);
    for (i = 1; i < (size_t)m->width; i++) out[i - 1] = (T)v[i];
    return (T)v[0];
}
static F_DIST *W(dists)(SEXP s, size_t *n)
{
    size_t k = (size_t)nrows(s), i;
    F_DIST *out = (F_DIST *)R_alloc(k > 0 ? k : 1, sizeof(F_DIST));
    for (i = 0; i < k; i++) {
        out[i].kind = (int32_t)REAL(s)[i];
        out[i].a = (T)REAL(s)[i + k];
        out[i].b = (T)REAL(s)[i + 2 * k];
        out[i].c = (T)REAL(s)[i + 3 * k];
    }
    *n = k;
    return out;
}

static SEXP W(run)(int id, SEXP args, model_ctx *m, rng_state *g)
{
    rm_gum_error_detail d;
    int32_t code = 0;
    T y = 0;
    memset(&d, 0, sizeof d);
    switch (id) {
    SCALAR1(normal_cdf)
    SCALAR1(normal_quantile)
    SCALAR2(student_t_cdf)
    SCALAR2(student_t_quantile)
    SCALAR2(coverage_factor)
    SCALAR3(expanded_uncertainty)
    SCALAR2(coverage_probability)
    SCALAR1(type_b_degrees_of_freedom)
    SCALAR2(coverage_factor_trapezoidal)
    SCALAR2(coverage_probability_trapezoidal)
    SCALAR1(coverage_factor_arcsine)
    SCALAR1(type_b_rectangular)
    SCALAR1(type_b_triangular)
    SCALAR1(type_b_arcsine)
    SCALAR2(type_b_trapezoidal)
    SCALAR2(type_b_curvilinear_trapezoidal)
    SLICE2(combined_standard_uncertainty)
    SLICE3(combined_standard_uncertainty_correlated)
    SLICE2(combined_standard_uncertainty_covariance)
    SLICE3(effective_degrees_of_freedom)
    SLICE3(relative_uncertainty_power_model)
    SLICE2(type_a_covariance_of_means)
    SLICE2(type_a_correlation)
    case ID_coverage_region_probability: { code = F(coverage_region_probability)(ONE(A(0)), count32(A(1)), &y, &d); DONE(&y, 1); }
    case ID_coverage_region_factor: { code = F(coverage_region_factor)(ONE(A(0)), count32(A(1)), &y, &d); DONE(&y, 1); }
    case ID_uniform_open: { code = F(uniform_open)(parse_u64(A(0)), &y, &d); DONE(&y, 1); }
    case ID_mc_summary: {
        VEC(v, A(0));
        F_SUMMARY s;
        code = F(mc_summary)(v, v_n, ONE(A(1)), &s, &d);
        { T o[6] = {s.mean, s.standard_uncertainty, s.symmetric_low, s.symmetric_high, s.shortest_low, s.shortest_high}; DONE(o, 6); }
    }
    case ID_sample: {
        size_t n, count = (size_t)asReal(A(1)), i;
        F_DIST *dist = W(dists)(A(0), &n);
        T *o = W(room)(count);
        for (i = 0; i < count && !code; i++) code = F(sample)(dist, next_random, g, &o[i], &d);
        DONE(o, count);
    }
    case ID_monte_carlo_fixed: {
        size_t n, trials = (size_t)asReal(A(2));
        F_DIST *in = W(dists)(A(0), &n);
        T *x = W(room)(n), *values = W(room)(trials);
        F_SUMMARY s;
        code = F(monte_carlo_fixed)(W(model), m, in, n, next_random, g, ONE(A(1)), x, n, values, trials, &s, &d);
        { T o[6] = {s.mean, s.standard_uncertainty, s.symmetric_low, s.symmetric_high, s.shortest_low, s.shortest_high}; DONE(o, 6); }
    }
    case ID_monte_carlo_adaptive: {
        size_t n, trials = (size_t)asReal(A(3));
        F_DIST *in = W(dists)(A(0), &n);
        T *x = W(room)(n), *values = W(room)(trials);
        F_RESULT r;
        code = F(monte_carlo_adaptive)(W(model), m, in, n, next_random, g, ONE(A(1)), count32(A(2)), x, n, values, trials, &r, &d);
        if (code) return result(code, &d, R_NilValue);
        {
            double o[9] = {r.summary.mean, r.summary.standard_uncertainty, r.summary.symmetric_low, r.summary.symmetric_high,
                           r.summary.shortest_low, r.summary.shortest_high, (double)r.trials, (double)r.batches, r.numerical_tolerance};
            SEXP out = PROTECT(allocVector(REALSXP, 9));
            memcpy(REAL(out), o, sizeof o);
            out = result(code, &d, out);
            UNPROTECT(1);
            return out;
        }
    }
    case ID_monte_carlo_fixed_correlated: {
        VEC(mean, A(0)); VEC(v, A(1));
        size_t trials = (size_t)asReal(A(3)), work_n = 2 * mean_n * mean_n + 4 * mean_n;
        T *work = W(room)(work_n), *values = W(room)(trials);
        F_SUMMARY s;
        code = F(monte_carlo_fixed_correlated)(W(model), m, mean, mean_n, v, v_n, next_random, g, ONE(A(2)), work, work_n, values, trials, &s, &d);
        { T o[6] = {s.mean, s.standard_uncertainty, s.symmetric_low, s.symmetric_high, s.shortest_low, s.shortest_high}; DONE(o, 6); }
    }
    case ID_sensitivity_coefficients: {
        VEC(x, A(0));
        T *o = W(room)(x_n + 1);
        m->width = 2;
        code = F(sensitivity_coefficients)(W(taylor), m, x, x_n, o + 1, x_n, o, &d);
        DONE(o, x_n + 1);
    }
    case ID_mixed_derivatives: {
        VEC(x, A(0));
        T o[10] = {0};
        m->width = 10;
        code = F(mixed_derivatives)(W(taylor), m, x, x_n, (size_t)asReal(A(1)), (size_t)asReal(A(2)), o, &d);
        DONE(o, 10);
    }
    case ID_second_order_standard_uncertainty: {
        VEC(x, A(0)); VEC(u, A(1));
        m->width = 10;
        code = F(second_order_standard_uncertainty)(W(taylor), m, x, x_n, u, u_n, &y, &d);
        DONE(&y, 1);
    }
    case ID_uncertainty_budget: {
        VEC(x, A(0)); VEC(u, A(1)); VEC(nu, A(2)); VEC(r, A(3));
        T *o = W(room)(x_n + 5);
        m->width = 2;
        code = F(uncertainty_budget)(W(taylor), m, x, x_n, u, u_n, nu, nu_n, r, r_n, ONE(A(4)), o + 5, x_n, o, &d);
        DONE(o, x_n + 5);
    }
    case ID_uncertainty_contributions: {
        VEC(c, A(0)); VEC(u, A(1));
        T *o = W(room)(c_n + 1);
        code = F(uncertainty_contributions)(c, c_n, u, u_n, o + 1, c_n, o, &d);
        DONE(o, c_n + 1);
    }
    case ID_contribution_shares: {
        VEC(c, A(0)); VEC(u, A(1));
        T *o = W(room)(c_n + 1);
        code = F(contribution_shares)(c, c_n, u, u_n, o + 1, c_n, o, &d);
        DONE(o, c_n + 1);
    }
    case ID_output_covariance: {
        VEC(c, A(0)); VEC(v, A(2));
        size_t k = count32(A(1));
        uint32_t flag = 0;
        T *o = W(room)(k * k);
        code = F(output_covariance)(c, c_n, k, v, v_n, o, k * k, &flag, &d);
        DONE(o, k * k);
    }
    case ID_output_correlation: {
        VEC(u, A(0));
        size_t k = count32(A(1));
        uint32_t flag = 0;
        T *o = W(room)(k * k);
        code = F(output_correlation)(u, u_n, k, o, k * k, &flag, &d);
        DONE(o, k * k);
    }
    case ID_type_a_evaluation: {
        VEC(v, A(0));
        T o[4] = {0};
        code = F(type_a_evaluation)(v, v_n, o, &d);
        DONE(o, 4);
    }
    case ID_gum_validation: {
        T o[4] = {0};
        code = F(gum_validation)(ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)), ONE(A(4)), count32(A(5)), o, &d);
        DONE(o, 4);
    }
    case ID_mc_multivariate_summary: {
        VEC(v, A(0));
        size_t k = count32(A(1));
        uint32_t flag = 0;
        T *o = W(room)(k + k * k);
        code = F(mc_multivariate_summary)(v, v_n, k, o, k, o + k, k * k, &flag, &d);
        DONE(o, k + k * k);
    }
    case ID_mc_coverage_region_factor: {
        VEC(v, A(0)); VEC(e, A(2)); VEC(cov, A(3));
        size_t k = count32(A(1)), work_n = k > 0 ? k * k + v_n / k : 0;
        T *work = W(room)(work_n);
        code = F(mc_coverage_region_factor)(v, v_n, k, e, e_n, cov, cov_n, ONE(A(4)), work, work_n, &y, &d);
        DONE(&y, 1);
    }
    SCV(conformity_probability, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)), ONE(A(4)))
    SCV(nonconformance_probability, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)), ONE(A(4)))
    SCV(acceptance_limits, 2, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)))
    SCV(guard_band_simple, 1, ONE(A(0)), ONE(A(1)))
    SCV(acceptance_limits_guarded, 2, ONE(A(0)), ONE(A(1)), ONE(A(2)))
    SCV(measurement_capability_index, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)))
    SCV(test_uncertainty_ratio, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)))
    SCV(consumer_risk, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)), ONE(A(4)), ONE(A(5)), ONE(A(6)))
    SCV(producer_risk, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)), ONE(A(4)), ONE(A(5)), ONE(A(6)))
    SCV(en_number, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)))
    SCV(zeta_score, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)))
    SCV(z_score, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)))
    SCV(z_prime_score, 1, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)))
    SCV(degree_of_equivalence, 3, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)), ONE(A(4)))
    SCV(pairwise_degree_of_equivalence, 3, ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)))
    case ID_conformity_decision: {
        int32_t verdict = 0;
        T o[2] = {0, 0};
        code = F(conformity_decision)(ONE(A(0)), ONE(A(1)), ONE(A(2)), ONE(A(3)), (int32_t)asInteger(A(4)), ONE(A(5)), &verdict, &o[1], &d);
        o[0] = (T)verdict;
        DONE(o, 2);
    }
    case ID_score_class: {
        int32_t cls = 0;
        T o[1] = {0};
        code = F(score_class)(ONE(A(0)), (int32_t)asInteger(A(1)), &cls, &d);
        o[0] = (T)cls;
        DONE(o, 1);
    }
    case ID_degree_of_equivalence_to_weighted_mean: {
        T o[3] = {0, 0, 0};
        VEC(a, A(0)); VEC(b, A(1));
        code = F(degree_of_equivalence_to_weighted_mean)(a, a_n, b, b_n, (size_t)asReal(A(2)), o, &d);
        DONE(o, 3);
    }
    case ID_consistency_chi_square: { T o[3] = {0, 0, 0}; VEC(a, A(0)); VEC(b, A(1)); code = F(consistency_chi_square)(a, a_n, b, b_n, o, &d); DONE(o, 3); }
    case ID_consensus_dersimonian_laird: { T o[3] = {0, 0, 0}; VEC(a, A(0)); VEC(b, A(1)); code = F(consensus_dersimonian_laird)(a, a_n, b, b_n, o, &d); DONE(o, 3); }
    case ID_consensus_mandel_paule: { T o[3] = {0, 0, 0}; VEC(a, A(0)); VEC(b, A(1)); code = F(consensus_mandel_paule)(a, a_n, b, b_n, o, &d); DONE(o, 3); }
    default:
        error("unknown function id %d", id);
    }
    return R_NilValue;
}
#undef ONE
#undef VEC
#undef DONE
#undef SCALAR1
#undef SCALAR2
#undef SCALAR3
#undef SLICE2
#undef SLICE3
