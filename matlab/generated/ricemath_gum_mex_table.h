/* Generated; do not edit. */
static mxArray *vector_acceptance_limits(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        mxArray *out = numeric(2, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_acceptance_limits_f32((float)number(a[0], 0), (float)number(a[1], 0), (float)number(a[2], 0), (float)number(a[3], 0), (float *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        mxArray *out = numeric(2, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_acceptance_limits(number(a[0], 0), number(a[1], 0), number(a[2], 0), number(a[3], 0), (double *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_acceptance_limits_guarded(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        mxArray *out = numeric(2, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_acceptance_limits_guarded_f32((float)number(a[0], 0), (float)number(a[1], 0), (float)number(a[2], 0), (float *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        mxArray *out = numeric(2, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_acceptance_limits_guarded(number(a[0], 0), number(a[1], 0), number(a[2], 0), (double *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_combined_standard_uncertainty(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_combined_standard_uncertainty_f32((float *)mxGetData(b_c), nc, (float *)mxGetData(b_u), nu, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_combined_standard_uncertainty((double *)mxGetData(b_c), nc, (double *)mxGetData(b_u), nu, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_combined_standard_uncertainty_correlated(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t nr = vector_length(a[2], 1);
        mxArray *b_r = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_combined_standard_uncertainty_correlated_f32((float *)mxGetData(b_c), nc, (float *)mxGetData(b_u), nu, (float *)mxGetData(b_r), nr, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        mxDestroyArray(b_r);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t nr = vector_length(a[2], 1);
        mxArray *b_r = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_combined_standard_uncertainty_correlated((double *)mxGetData(b_c), nc, (double *)mxGetData(b_u), nu, (double *)mxGetData(b_r), nr, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        mxDestroyArray(b_r);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_combined_standard_uncertainty_covariance(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nv = vector_length(a[1], 1);
        mxArray *b_v = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_combined_standard_uncertainty_covariance_f32((float *)mxGetData(b_c), nc, (float *)mxGetData(b_v), nv, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_v);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nv = vector_length(a[1], 1);
        mxArray *b_v = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_combined_standard_uncertainty_covariance((double *)mxGetData(b_c), nc, (double *)mxGetData(b_v), nv, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_v);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_conformity_decision(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        scalar(a[4]);
        int32_t rule = integer(a[4], 0);
        scalar(a[5]);
        mxArray *out = numeric(2, single);
        rm_gum_error_detail detail = {0};
        int32_t code_out = 0;
        int32_t status = rm_gum_conformity_decision_f32((float)number(a[0], 0), (float)number(a[1], 0), (float)number(a[2], 0), (float)number(a[3], 0), rule, (float)number(a[5], 0), &code_out, ((float *)mxGetData(out)) + 1, &detail);
        ((float *)mxGetData(out))[0] = (float)code_out;
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        scalar(a[4]);
        int32_t rule = integer(a[4], 0);
        scalar(a[5]);
        mxArray *out = numeric(2, single);
        rm_gum_error_detail detail = {0};
        int32_t code_out = 0;
        int32_t status = rm_gum_conformity_decision(number(a[0], 0), number(a[1], 0), number(a[2], 0), number(a[3], 0), rule, number(a[5], 0), &code_out, ((double *)mxGetData(out)) + 1, &detail);
        ((double *)mxGetData(out))[0] = (double)code_out;
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static int32_t call_conformity_probability(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_conformity_probability_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float)number(a[3], i), (float)number(a[4], i), (float *)out, detail); }
    else { return rm_gum_conformity_probability(number(a[0], i), number(a[1], i), number(a[2], i), number(a[3], i), number(a[4], i), (double *)out, detail); }
}
static mxArray *vector_consensus_dersimonian_laird(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_consensus_dersimonian_laird_f32((float *)mxGetData(b_values), nvalues, (float *)mxGetData(b_uncertainties), nuncertainties, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_consensus_dersimonian_laird((double *)mxGetData(b_values), nvalues, (double *)mxGetData(b_uncertainties), nuncertainties, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_consensus_mandel_paule(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_consensus_mandel_paule_f32((float *)mxGetData(b_values), nvalues, (float *)mxGetData(b_uncertainties), nuncertainties, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_consensus_mandel_paule((double *)mxGetData(b_values), nvalues, (double *)mxGetData(b_uncertainties), nuncertainties, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_consistency_chi_square(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_consistency_chi_square_f32((float *)mxGetData(b_values), nvalues, (float *)mxGetData(b_uncertainties), nuncertainties, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_consistency_chi_square((double *)mxGetData(b_values), nvalues, (double *)mxGetData(b_uncertainties), nuncertainties, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static int32_t call_consumer_risk(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_consumer_risk_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float)number(a[3], i), (float)number(a[4], i), (float)number(a[5], i), (float)number(a[6], i), (float *)out, detail); }
    else { return rm_gum_consumer_risk(number(a[0], i), number(a[1], i), number(a[2], i), number(a[3], i), number(a[4], i), number(a[5], i), number(a[6], i), (double *)out, detail); }
}
static mxArray *vector_contribution_shares(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t ncontributions = nc;
        mxArray *b_contributions = numeric(ncontributions > 0 ? ncontributions : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_contribution_shares_f32((float *)mxGetData(b_c), nc, (float *)mxGetData(b_u), nu, (float *)mxGetData(b_contributions), ncontributions, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_contributions, (mwSize)ncontributions);
        const char *fields[] = {"out", "contributions"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "contributions", b_contributions);
        return record;
    }
    else {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t ncontributions = nc;
        mxArray *b_contributions = numeric(ncontributions > 0 ? ncontributions : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_contribution_shares((double *)mxGetData(b_c), nc, (double *)mxGetData(b_u), nu, (double *)mxGetData(b_contributions), ncontributions, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_contributions, (mwSize)ncontributions);
        const char *fields[] = {"out", "contributions"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "contributions", b_contributions);
        return record;
    }
}
static int32_t call_coverage_factor(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_factor_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_factor(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_factor_arcsine(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_factor_arcsine_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_coverage_factor_arcsine(number(a[0], i), (double *)out, detail); }
}
static int32_t call_coverage_factor_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_factor_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_factor_trapezoidal(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_probability(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_probability_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_probability(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_probability_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_probability_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_probability_trapezoidal(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_region_factor(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_region_factor_f32((float)number(a[0], i), count(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_region_factor(number(a[0], i), count(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_region_probability(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_region_probability_f32((float)number(a[0], i), count(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_region_probability(number(a[0], i), count(a[1], i), (double *)out, detail); }
}
static mxArray *vector_degree_of_equivalence(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        scalar(a[4]);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_degree_of_equivalence_f32((float)number(a[0], 0), (float)number(a[1], 0), (float)number(a[2], 0), (float)number(a[3], 0), (float)number(a[4], 0), (float *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        scalar(a[4]);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_degree_of_equivalence(number(a[0], 0), number(a[1], 0), number(a[2], 0), number(a[3], 0), number(a[4], 0), (double *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_degree_of_equivalence_to_weighted_mean(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        scalar(a[2]);
        size_t i = count(a[2], 0);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_degree_of_equivalence_to_weighted_mean_f32((float *)mxGetData(b_values), nvalues, (float *)mxGetData(b_uncertainties), nuncertainties, i, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        size_t nuncertainties = vector_length(a[1], 1);
        mxArray *b_uncertainties = copy_vector(a[1], single);
        scalar(a[2]);
        size_t i = count(a[2], 0);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_degree_of_equivalence_to_weighted_mean((double *)mxGetData(b_values), nvalues, (double *)mxGetData(b_uncertainties), nuncertainties, i, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_uncertainties);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_effective_degrees_of_freedom(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t nnu = vector_length(a[2], 1);
        mxArray *b_nu = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_effective_degrees_of_freedom_f32((float *)mxGetData(b_c), nc, (float *)mxGetData(b_u), nu, (float *)mxGetData(b_nu), nnu, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        mxDestroyArray(b_nu);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t nnu = vector_length(a[2], 1);
        mxArray *b_nu = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_effective_degrees_of_freedom((double *)mxGetData(b_c), nc, (double *)mxGetData(b_u), nu, (double *)mxGetData(b_nu), nnu, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        mxDestroyArray(b_nu);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static int32_t call_en_number(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_en_number_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float)number(a[3], i), (float *)out, detail); }
    else { return rm_gum_en_number(number(a[0], i), number(a[1], i), number(a[2], i), number(a[3], i), (double *)out, detail); }
}
static int32_t call_expanded_uncertainty(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_expanded_uncertainty_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float *)out, detail); }
    else { return rm_gum_expanded_uncertainty(number(a[0], i), number(a[1], i), number(a[2], i), (double *)out, detail); }
}
static int32_t call_guard_band_simple(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_guard_band_simple_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_guard_band_simple(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static mxArray *vector_gum_validation(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        scalar(a[4]);
        scalar(a[5]);
        mxArray *out = numeric(4, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_gum_validation_f32((float)number(a[0], 0), (float)number(a[1], 0), (float)number(a[2], 0), (float)number(a[3], 0), (float)number(a[4], 0), count(a[5], 0), (float *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        scalar(a[4]);
        scalar(a[5]);
        mxArray *out = numeric(4, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_gum_validation(number(a[0], 0), number(a[1], 0), number(a[2], 0), number(a[3], 0), number(a[4], 0), count(a[5], 0), (double *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_mc_coverage_region_factor(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t nestimate = vector_length(a[2], 1);
        mxArray *b_estimate = copy_vector(a[2], single);
        size_t ncovariance = vector_length(a[3], 1);
        mxArray *b_covariance = copy_vector(a[3], single);
        scalar(a[4]);
        size_t nwork = m*m+nvalues/(m > 0 ? m : 1);
        mxArray *b_work = numeric(nwork > 0 ? nwork : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mc_coverage_region_factor_f32((float *)mxGetData(b_values), nvalues, m, (float *)mxGetData(b_estimate), nestimate, (float *)mxGetData(b_covariance), ncovariance, (float)number(a[4], 0), (float *)mxGetData(b_work), nwork, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_estimate);
        mxDestroyArray(b_covariance);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_work, (mwSize)nwork);
        const char *fields[] = {"out", "work"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "work", b_work);
        return record;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t nestimate = vector_length(a[2], 1);
        mxArray *b_estimate = copy_vector(a[2], single);
        size_t ncovariance = vector_length(a[3], 1);
        mxArray *b_covariance = copy_vector(a[3], single);
        scalar(a[4]);
        size_t nwork = m*m+nvalues/(m > 0 ? m : 1);
        mxArray *b_work = numeric(nwork > 0 ? nwork : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mc_coverage_region_factor((double *)mxGetData(b_values), nvalues, m, (double *)mxGetData(b_estimate), nestimate, (double *)mxGetData(b_covariance), ncovariance, number(a[4], 0), (double *)mxGetData(b_work), nwork, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        mxDestroyArray(b_estimate);
        mxDestroyArray(b_covariance);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_work, (mwSize)nwork);
        const char *fields[] = {"out", "work"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "work", b_work);
        return record;
    }
}
static mxArray *vector_mc_multivariate_summary(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t nestimate = m;
        mxArray *b_estimate = numeric(nestimate > 0 ? nestimate : 1, single);
        size_t ncovariance = m*m;
        mxArray *b_covariance = numeric(ncovariance > 0 ? ncovariance : 1, single);
        mxArray *out = numeric(1, single);
        uint32_t ignored = 0;
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mc_multivariate_summary_f32((float *)mxGetData(b_values), nvalues, m, (float *)mxGetData(b_estimate), nestimate, (float *)mxGetData(b_covariance), ncovariance, &ignored, &detail);
        mxDestroyArray(b_values);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_estimate, (mwSize)nestimate);
        mxSetM(b_covariance, (mwSize)ncovariance);
        const char *fields[] = {"out", "estimate", "covariance"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "estimate", b_estimate);
        mxSetField(record, 0, "covariance", b_covariance);
        return record;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t nestimate = m;
        mxArray *b_estimate = numeric(nestimate > 0 ? nestimate : 1, single);
        size_t ncovariance = m*m;
        mxArray *b_covariance = numeric(ncovariance > 0 ? ncovariance : 1, single);
        mxArray *out = numeric(1, single);
        uint32_t ignored = 0;
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mc_multivariate_summary((double *)mxGetData(b_values), nvalues, m, (double *)mxGetData(b_estimate), nestimate, (double *)mxGetData(b_covariance), ncovariance, &ignored, &detail);
        mxDestroyArray(b_values);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_estimate, (mwSize)nestimate);
        mxSetM(b_covariance, (mwSize)ncovariance);
        const char *fields[] = {"out", "estimate", "covariance"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "estimate", b_estimate);
        mxSetField(record, 0, "covariance", b_covariance);
        return record;
    }
}
static mxArray *vector_mc_summary(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        scalar(a[1]);
        rm_gum_mc_summary_values_f32 result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mc_summary_f32((float *)mxGetData(b_values), nvalues, (float)number(a[1], 0), &result, &detail);
        mxArray *out = numeric(6, single);
        ((float *)mxGetData(out))[0] = result.mean;
        ((float *)mxGetData(out))[1] = result.standard_uncertainty;
        ((float *)mxGetData(out))[2] = result.symmetric_low;
        ((float *)mxGetData(out))[3] = result.symmetric_high;
        ((float *)mxGetData(out))[4] = result.shortest_low;
        ((float *)mxGetData(out))[5] = result.shortest_high;
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        scalar(a[1]);
        rm_gum_mc_summary_values result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mc_summary((double *)mxGetData(b_values), nvalues, number(a[1], 0), &result, &detail);
        mxArray *out = numeric(6, single);
        ((double *)mxGetData(out))[0] = result.mean;
        ((double *)mxGetData(out))[1] = result.standard_uncertainty;
        ((double *)mxGetData(out))[2] = result.symmetric_low;
        ((double *)mxGetData(out))[3] = result.symmetric_high;
        ((double *)mxGetData(out))[4] = result.shortest_low;
        ((double *)mxGetData(out))[5] = result.shortest_high;
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
}
static int32_t call_measurement_capability_index(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_measurement_capability_index_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float *)out, detail); }
    else { return rm_gum_measurement_capability_index(number(a[0], i), number(a[1], i), number(a[2], i), (double *)out, detail); }
}
static mxArray *vector_mixed_derivatives(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        callback ctx_model = make_callback(a[0], 10);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        scalar(a[2]);
        size_t i = count(a[2], 0);
        scalar(a[3]);
        size_t j = count(a[3], 0);
        mxArray *out = numeric(10, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mixed_derivatives_f32(taylor_f32, &ctx_model, (float *)mxGetData(b_x), nx, i, j, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        callback ctx_model = make_callback(a[0], 10);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        scalar(a[2]);
        size_t i = count(a[2], 0);
        scalar(a[3]);
        size_t j = count(a[3], 0);
        mxArray *out = numeric(10, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_mixed_derivatives(taylor, &ctx_model, (double *)mxGetData(b_x), nx, i, j, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_monte_carlo_adaptive(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle") && !mxIsUint64(a[0])) { invalid("Expected callback"); }
        if (mxIsUint64(a[0]) && ctx_model.state > 2) { invalid("Unknown built-in model"); }
        size_t ninputs = vector_length(a[1], 4);
        rm_gum_distribution_f32 *b_inputs = distributions_f32(a[1], ninputs);
        callback ctx_rng = make_callback(a[2], 2);
        if (!mxIsClass(a[2], "function_handle") && !mxIsUint64(a[2])) { invalid("Expected callback"); }
        scalar(a[3]);
        scalar(a[4]);
        size_t nx = ninputs;
        mxArray *b_x = numeric(nx > 0 ? nx : 1, single);
        size_t nvalues = vector_length(a[5], 1);
        mxArray *b_values = copy_vector(a[5], single);
        rm_gum_mc_result_f32 result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_monte_carlo_adaptive_f32(model_f32, &ctx_model, b_inputs, ninputs, rng, &ctx_rng, (float)number(a[3], 0), count(a[4], 0), (float *)mxGetData(b_x), nx, (float *)mxGetData(b_values), nvalues, &result, &detail);
        mxArray *out = numeric(9, single);
        ((float *)mxGetData(out))[0] = result.summary.mean;
        ((float *)mxGetData(out))[1] = result.summary.standard_uncertainty;
        ((float *)mxGetData(out))[2] = result.summary.symmetric_low;
        ((float *)mxGetData(out))[3] = result.summary.symmetric_high;
        ((float *)mxGetData(out))[4] = result.summary.shortest_low;
        ((float *)mxGetData(out))[5] = result.summary.shortest_high;
        ((float *)mxGetData(out))[6] = (float)result.trials;
        ((float *)mxGetData(out))[7] = (float)result.batches;
        ((float *)mxGetData(out))[8] = result.numerical_tolerance;
        mxFree(b_inputs);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_x, (mwSize)nx);
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "x", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "x", b_x);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
    else {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle") && !mxIsUint64(a[0])) { invalid("Expected callback"); }
        if (mxIsUint64(a[0]) && ctx_model.state > 2) { invalid("Unknown built-in model"); }
        size_t ninputs = vector_length(a[1], 4);
        rm_gum_distribution *b_inputs = distributions(a[1], ninputs);
        callback ctx_rng = make_callback(a[2], 2);
        if (!mxIsClass(a[2], "function_handle") && !mxIsUint64(a[2])) { invalid("Expected callback"); }
        scalar(a[3]);
        scalar(a[4]);
        size_t nx = ninputs;
        mxArray *b_x = numeric(nx > 0 ? nx : 1, single);
        size_t nvalues = vector_length(a[5], 1);
        mxArray *b_values = copy_vector(a[5], single);
        rm_gum_mc_result result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_monte_carlo_adaptive(model, &ctx_model, b_inputs, ninputs, rng, &ctx_rng, number(a[3], 0), count(a[4], 0), (double *)mxGetData(b_x), nx, (double *)mxGetData(b_values), nvalues, &result, &detail);
        mxArray *out = numeric(9, single);
        ((double *)mxGetData(out))[0] = result.summary.mean;
        ((double *)mxGetData(out))[1] = result.summary.standard_uncertainty;
        ((double *)mxGetData(out))[2] = result.summary.symmetric_low;
        ((double *)mxGetData(out))[3] = result.summary.symmetric_high;
        ((double *)mxGetData(out))[4] = result.summary.shortest_low;
        ((double *)mxGetData(out))[5] = result.summary.shortest_high;
        ((double *)mxGetData(out))[6] = (double)result.trials;
        ((double *)mxGetData(out))[7] = (double)result.batches;
        ((double *)mxGetData(out))[8] = result.numerical_tolerance;
        mxFree(b_inputs);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_x, (mwSize)nx);
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "x", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "x", b_x);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
}
static mxArray *vector_monte_carlo_fixed(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle") && !mxIsUint64(a[0])) { invalid("Expected callback"); }
        if (mxIsUint64(a[0]) && ctx_model.state > 2) { invalid("Unknown built-in model"); }
        size_t ninputs = vector_length(a[1], 4);
        rm_gum_distribution_f32 *b_inputs = distributions_f32(a[1], ninputs);
        callback ctx_rng = make_callback(a[2], 2);
        if (!mxIsClass(a[2], "function_handle") && !mxIsUint64(a[2])) { invalid("Expected callback"); }
        scalar(a[3]);
        size_t nx = ninputs;
        mxArray *b_x = numeric(nx > 0 ? nx : 1, single);
        size_t nvalues = vector_length(a[4], 1);
        mxArray *b_values = copy_vector(a[4], single);
        rm_gum_mc_summary_values_f32 result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_monte_carlo_fixed_f32(model_f32, &ctx_model, b_inputs, ninputs, rng, &ctx_rng, (float)number(a[3], 0), (float *)mxGetData(b_x), nx, (float *)mxGetData(b_values), nvalues, &result, &detail);
        mxArray *out = numeric(6, single);
        ((float *)mxGetData(out))[0] = result.mean;
        ((float *)mxGetData(out))[1] = result.standard_uncertainty;
        ((float *)mxGetData(out))[2] = result.symmetric_low;
        ((float *)mxGetData(out))[3] = result.symmetric_high;
        ((float *)mxGetData(out))[4] = result.shortest_low;
        ((float *)mxGetData(out))[5] = result.shortest_high;
        mxFree(b_inputs);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_x, (mwSize)nx);
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "x", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "x", b_x);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
    else {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle") && !mxIsUint64(a[0])) { invalid("Expected callback"); }
        if (mxIsUint64(a[0]) && ctx_model.state > 2) { invalid("Unknown built-in model"); }
        size_t ninputs = vector_length(a[1], 4);
        rm_gum_distribution *b_inputs = distributions(a[1], ninputs);
        callback ctx_rng = make_callback(a[2], 2);
        if (!mxIsClass(a[2], "function_handle") && !mxIsUint64(a[2])) { invalid("Expected callback"); }
        scalar(a[3]);
        size_t nx = ninputs;
        mxArray *b_x = numeric(nx > 0 ? nx : 1, single);
        size_t nvalues = vector_length(a[4], 1);
        mxArray *b_values = copy_vector(a[4], single);
        rm_gum_mc_summary_values result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_monte_carlo_fixed(model, &ctx_model, b_inputs, ninputs, rng, &ctx_rng, number(a[3], 0), (double *)mxGetData(b_x), nx, (double *)mxGetData(b_values), nvalues, &result, &detail);
        mxArray *out = numeric(6, single);
        ((double *)mxGetData(out))[0] = result.mean;
        ((double *)mxGetData(out))[1] = result.standard_uncertainty;
        ((double *)mxGetData(out))[2] = result.symmetric_low;
        ((double *)mxGetData(out))[3] = result.symmetric_high;
        ((double *)mxGetData(out))[4] = result.shortest_low;
        ((double *)mxGetData(out))[5] = result.shortest_high;
        mxFree(b_inputs);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_x, (mwSize)nx);
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "x", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "x", b_x);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
}
static mxArray *vector_monte_carlo_fixed_correlated(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle") && !mxIsUint64(a[0])) { invalid("Expected callback"); }
        if (mxIsUint64(a[0]) && ctx_model.state > 2) { invalid("Unknown built-in model"); }
        size_t nmean = vector_length(a[1], 1);
        mxArray *b_mean = copy_vector(a[1], single);
        size_t nv = vector_length(a[2], 1);
        mxArray *b_v = copy_vector(a[2], single);
        callback ctx_rng = make_callback(a[3], 2);
        if (!mxIsClass(a[3], "function_handle") && !mxIsUint64(a[3])) { invalid("Expected callback"); }
        scalar(a[4]);
        size_t nwork = nmean*nmean+2*nmean;
        mxArray *b_work = numeric(nwork > 0 ? nwork : 1, single);
        size_t nvalues = vector_length(a[5], 1);
        mxArray *b_values = copy_vector(a[5], single);
        rm_gum_mc_summary_values_f32 result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_monte_carlo_fixed_correlated_f32(model_f32, &ctx_model, (float *)mxGetData(b_mean), nmean, (float *)mxGetData(b_v), nv, rng, &ctx_rng, (float)number(a[4], 0), (float *)mxGetData(b_work), nwork, (float *)mxGetData(b_values), nvalues, &result, &detail);
        mxArray *out = numeric(6, single);
        ((float *)mxGetData(out))[0] = result.mean;
        ((float *)mxGetData(out))[1] = result.standard_uncertainty;
        ((float *)mxGetData(out))[2] = result.symmetric_low;
        ((float *)mxGetData(out))[3] = result.symmetric_high;
        ((float *)mxGetData(out))[4] = result.shortest_low;
        ((float *)mxGetData(out))[5] = result.shortest_high;
        mxDestroyArray(b_mean);
        mxDestroyArray(b_v);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_work, (mwSize)nwork);
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "work", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "work", b_work);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
    else {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle") && !mxIsUint64(a[0])) { invalid("Expected callback"); }
        if (mxIsUint64(a[0]) && ctx_model.state > 2) { invalid("Unknown built-in model"); }
        size_t nmean = vector_length(a[1], 1);
        mxArray *b_mean = copy_vector(a[1], single);
        size_t nv = vector_length(a[2], 1);
        mxArray *b_v = copy_vector(a[2], single);
        callback ctx_rng = make_callback(a[3], 2);
        if (!mxIsClass(a[3], "function_handle") && !mxIsUint64(a[3])) { invalid("Expected callback"); }
        scalar(a[4]);
        size_t nwork = nmean*nmean+2*nmean;
        mxArray *b_work = numeric(nwork > 0 ? nwork : 1, single);
        size_t nvalues = vector_length(a[5], 1);
        mxArray *b_values = copy_vector(a[5], single);
        rm_gum_mc_summary_values result = {0};
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_monte_carlo_fixed_correlated(model, &ctx_model, (double *)mxGetData(b_mean), nmean, (double *)mxGetData(b_v), nv, rng, &ctx_rng, number(a[4], 0), (double *)mxGetData(b_work), nwork, (double *)mxGetData(b_values), nvalues, &result, &detail);
        mxArray *out = numeric(6, single);
        ((double *)mxGetData(out))[0] = result.mean;
        ((double *)mxGetData(out))[1] = result.standard_uncertainty;
        ((double *)mxGetData(out))[2] = result.symmetric_low;
        ((double *)mxGetData(out))[3] = result.symmetric_high;
        ((double *)mxGetData(out))[4] = result.shortest_low;
        ((double *)mxGetData(out))[5] = result.shortest_high;
        mxDestroyArray(b_mean);
        mxDestroyArray(b_v);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_work, (mwSize)nwork);
        mxSetM(b_values, (mwSize)nvalues);
        const char *fields[] = {"out", "work", "values"};
        mxArray *record = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "work", b_work);
        mxSetField(record, 0, "values", b_values);
        return record;
    }
}
static int32_t call_nonconformance_probability(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_nonconformance_probability_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float)number(a[3], i), (float)number(a[4], i), (float *)out, detail); }
    else { return rm_gum_nonconformance_probability(number(a[0], i), number(a[1], i), number(a[2], i), number(a[3], i), number(a[4], i), (double *)out, detail); }
}
static int32_t call_normal_cdf(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_normal_cdf_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_normal_cdf(number(a[0], i), (double *)out, detail); }
}
static int32_t call_normal_quantile(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_normal_quantile_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_normal_quantile(number(a[0], i), (double *)out, detail); }
}
static mxArray *vector_output_correlation(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nu_y = vector_length(a[0], 1);
        mxArray *b_u_y = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t ncorrelation = m*m;
        mxArray *b_correlation = numeric(ncorrelation > 0 ? ncorrelation : 1, single);
        mxArray *out = numeric(1, single);
        uint32_t ignored = 0;
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_output_correlation_f32((float *)mxGetData(b_u_y), nu_y, m, (float *)mxGetData(b_correlation), ncorrelation, &ignored, &detail);
        mxDestroyArray(b_u_y);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_correlation, (mwSize)ncorrelation);
        const char *fields[] = {"out", "correlation"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "correlation", b_correlation);
        return record;
    }
    else {
        size_t nu_y = vector_length(a[0], 1);
        mxArray *b_u_y = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t ncorrelation = m*m;
        mxArray *b_correlation = numeric(ncorrelation > 0 ? ncorrelation : 1, single);
        mxArray *out = numeric(1, single);
        uint32_t ignored = 0;
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_output_correlation((double *)mxGetData(b_u_y), nu_y, m, (double *)mxGetData(b_correlation), ncorrelation, &ignored, &detail);
        mxDestroyArray(b_u_y);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_correlation, (mwSize)ncorrelation);
        const char *fields[] = {"out", "correlation"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "correlation", b_correlation);
        return record;
    }
}
static mxArray *vector_output_covariance(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t nv = vector_length(a[2], 1);
        mxArray *b_v = copy_vector(a[2], single);
        size_t ncovariance = m*m;
        mxArray *b_covariance = numeric(ncovariance > 0 ? ncovariance : 1, single);
        mxArray *out = numeric(1, single);
        uint32_t ignored = 0;
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_output_covariance_f32((float *)mxGetData(b_c), nc, m, (float *)mxGetData(b_v), nv, (float *)mxGetData(b_covariance), ncovariance, &ignored, &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_v);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_covariance, (mwSize)ncovariance);
        const char *fields[] = {"out", "covariance"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "covariance", b_covariance);
        return record;
    }
    else {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        scalar(a[1]);
        size_t m = count(a[1], 0);
        size_t nv = vector_length(a[2], 1);
        mxArray *b_v = copy_vector(a[2], single);
        size_t ncovariance = m*m;
        mxArray *b_covariance = numeric(ncovariance > 0 ? ncovariance : 1, single);
        mxArray *out = numeric(1, single);
        uint32_t ignored = 0;
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_output_covariance((double *)mxGetData(b_c), nc, m, (double *)mxGetData(b_v), nv, (double *)mxGetData(b_covariance), ncovariance, &ignored, &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_v);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_covariance, (mwSize)ncovariance);
        const char *fields[] = {"out", "covariance"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "covariance", b_covariance);
        return record;
    }
}
static mxArray *vector_pairwise_degree_of_equivalence(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_pairwise_degree_of_equivalence_f32((float)number(a[0], 0), (float)number(a[1], 0), (float)number(a[2], 0), (float)number(a[3], 0), (float *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        scalar(a[0]);
        scalar(a[1]);
        scalar(a[2]);
        scalar(a[3]);
        mxArray *out = numeric(3, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_pairwise_degree_of_equivalence(number(a[0], 0), number(a[1], 0), number(a[2], 0), number(a[3], 0), (double *)mxGetData(out), &detail);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static int32_t call_producer_risk(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_producer_risk_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float)number(a[3], i), (float)number(a[4], i), (float)number(a[5], i), (float)number(a[6], i), (float *)out, detail); }
    else { return rm_gum_producer_risk(number(a[0], i), number(a[1], i), number(a[2], i), number(a[3], i), number(a[4], i), number(a[5], i), number(a[6], i), (double *)out, detail); }
}
static mxArray *vector_relative_uncertainty_power_model(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t np = vector_length(a[0], 1);
        mxArray *b_p = copy_vector(a[0], single);
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nu = vector_length(a[2], 1);
        mxArray *b_u = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_relative_uncertainty_power_model_f32((float *)mxGetData(b_p), np, (float *)mxGetData(b_x), nx, (float *)mxGetData(b_u), nu, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_p);
        mxDestroyArray(b_x);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t np = vector_length(a[0], 1);
        mxArray *b_p = copy_vector(a[0], single);
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nu = vector_length(a[2], 1);
        mxArray *b_u = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_relative_uncertainty_power_model((double *)mxGetData(b_p), np, (double *)mxGetData(b_x), nx, (double *)mxGetData(b_u), nu, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_p);
        mxDestroyArray(b_x);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_sample(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t ndistribution = vector_length(a[0], 4);
        rm_gum_distribution_f32 *b_distribution = distributions_f32(a[0], ndistribution);
        if (ndistribution != 1) { invalid("Expected one distribution"); }
        callback ctx_rng = make_callback(a[1], 2);
        if (!mxIsClass(a[1], "function_handle") && !mxIsUint64(a[1])) { invalid("Expected callback"); }
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_sample_f32(b_distribution, rng, &ctx_rng, (float *)mxGetData(out), &detail);
        mxFree(b_distribution);
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t ndistribution = vector_length(a[0], 4);
        rm_gum_distribution *b_distribution = distributions(a[0], ndistribution);
        if (ndistribution != 1) { invalid("Expected one distribution"); }
        callback ctx_rng = make_callback(a[1], 2);
        if (!mxIsClass(a[1], "function_handle") && !mxIsUint64(a[1])) { invalid("Expected callback"); }
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_sample(b_distribution, rng, &ctx_rng, (double *)mxGetData(out), &detail);
        mxFree(b_distribution);
        if (ctx_rng.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_score_class(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        scalar(a[0]);
        scalar(a[1]);
        int32_t kind = integer(a[1], 0);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t code_out = 0;
        int32_t status = rm_gum_score_class_f32((float)number(a[0], 0), kind, &code_out, &detail);
        ((float *)mxGetData(out))[0] = (float)code_out;
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        scalar(a[0]);
        scalar(a[1]);
        int32_t kind = integer(a[1], 0);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t code_out = 0;
        int32_t status = rm_gum_score_class(number(a[0], 0), kind, &code_out, &detail);
        ((double *)mxGetData(out))[0] = (double)code_out;
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_second_order_standard_uncertainty(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        callback ctx_model = make_callback(a[0], 10);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nu = vector_length(a[2], 1);
        mxArray *b_u = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_second_order_standard_uncertainty_f32(taylor_f32, &ctx_model, (float *)mxGetData(b_x), nx, (float *)mxGetData(b_u), nu, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_u);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        callback ctx_model = make_callback(a[0], 10);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nu = vector_length(a[2], 1);
        mxArray *b_u = copy_vector(a[2], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_second_order_standard_uncertainty(taylor, &ctx_model, (double *)mxGetData(b_x), nx, (double *)mxGetData(b_u), nu, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_u);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_sensitivity_coefficients(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nc = nx;
        mxArray *b_c = numeric(nc > 0 ? nc : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_sensitivity_coefficients_f32(taylor_f32, &ctx_model, (float *)mxGetData(b_x), nx, (float *)mxGetData(b_c), nc, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_c, (mwSize)nc);
        const char *fields[] = {"out", "c"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "c", b_c);
        return record;
    }
    else {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nc = nx;
        mxArray *b_c = numeric(nc > 0 ? nc : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_sensitivity_coefficients(taylor, &ctx_model, (double *)mxGetData(b_x), nx, (double *)mxGetData(b_c), nc, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_c, (mwSize)nc);
        const char *fields[] = {"out", "c"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "c", b_c);
        return record;
    }
}
static int32_t call_student_t_cdf(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_student_t_cdf_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_student_t_cdf(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_student_t_quantile(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_student_t_quantile_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_student_t_quantile(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_test_uncertainty_ratio(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_test_uncertainty_ratio_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float *)out, detail); }
    else { return rm_gum_test_uncertainty_ratio(number(a[0], i), number(a[1], i), number(a[2], i), (double *)out, detail); }
}
static mxArray *vector_type_a_correlation(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nx = vector_length(a[0], 1);
        mxArray *b_x = copy_vector(a[0], single);
        size_t ny = vector_length(a[1], 1);
        mxArray *b_y = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_type_a_correlation_f32((float *)mxGetData(b_x), nx, (float *)mxGetData(b_y), ny, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_y);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nx = vector_length(a[0], 1);
        mxArray *b_x = copy_vector(a[0], single);
        size_t ny = vector_length(a[1], 1);
        mxArray *b_y = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_type_a_correlation((double *)mxGetData(b_x), nx, (double *)mxGetData(b_y), ny, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_y);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_type_a_covariance_of_means(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nx = vector_length(a[0], 1);
        mxArray *b_x = copy_vector(a[0], single);
        size_t ny = vector_length(a[1], 1);
        mxArray *b_y = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_type_a_covariance_of_means_f32((float *)mxGetData(b_x), nx, (float *)mxGetData(b_y), ny, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_y);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nx = vector_length(a[0], 1);
        mxArray *b_x = copy_vector(a[0], single);
        size_t ny = vector_length(a[1], 1);
        mxArray *b_y = copy_vector(a[1], single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_type_a_covariance_of_means((double *)mxGetData(b_x), nx, (double *)mxGetData(b_y), ny, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_y);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static mxArray *vector_type_a_evaluation(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        mxArray *out = numeric(4, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_type_a_evaluation_f32((float *)mxGetData(b_values), nvalues, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
    else {
        size_t nvalues = vector_length(a[0], 1);
        mxArray *b_values = copy_vector(a[0], single);
        mxArray *out = numeric(4, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_type_a_evaluation((double *)mxGetData(b_values), nvalues, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_values);
        detail.code = status;
        *error_detail = detail;
        return out;
    }
}
static int32_t call_type_b_arcsine(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_arcsine_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_arcsine(number(a[0], i), (double *)out, detail); }
}
static int32_t call_type_b_curvilinear_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_curvilinear_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_type_b_curvilinear_trapezoidal(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_type_b_degrees_of_freedom(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_degrees_of_freedom_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_degrees_of_freedom(number(a[0], i), (double *)out, detail); }
}
static int32_t call_type_b_rectangular(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_rectangular_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_rectangular(number(a[0], i), (double *)out, detail); }
}
static int32_t call_type_b_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_type_b_trapezoidal(number(a[0], i), number(a[1], i), (double *)out, detail); }
}
static int32_t call_type_b_triangular(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_triangular_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_triangular(number(a[0], i), (double *)out, detail); }
}
static mxArray *vector_uncertainty_budget(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nu = vector_length(a[2], 1);
        mxArray *b_u = copy_vector(a[2], single);
        size_t nnu = vector_length(a[3], 1);
        mxArray *b_nu = copy_vector(a[3], single);
        size_t nr = vector_length(a[4], 1);
        mxArray *b_r = copy_vector(a[4], single);
        scalar(a[5]);
        size_t nc = nx;
        mxArray *b_c = numeric(nc > 0 ? nc : 1, single);
        mxArray *out = numeric(5, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_uncertainty_budget_f32(taylor_f32, &ctx_model, (float *)mxGetData(b_x), nx, (float *)mxGetData(b_u), nu, (float *)mxGetData(b_nu), nnu, (float *)mxGetData(b_r), nr, (float)number(a[5], 0), (float *)mxGetData(b_c), nc, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_u);
        mxDestroyArray(b_nu);
        mxDestroyArray(b_r);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_c, (mwSize)nc);
        const char *fields[] = {"out", "c"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "c", b_c);
        return record;
    }
    else {
        callback ctx_model = make_callback(a[0], 2);
        if (!mxIsClass(a[0], "function_handle")) { invalid("Expected callback"); }
        size_t nx = vector_length(a[1], 1);
        mxArray *b_x = copy_vector(a[1], single);
        size_t nu = vector_length(a[2], 1);
        mxArray *b_u = copy_vector(a[2], single);
        size_t nnu = vector_length(a[3], 1);
        mxArray *b_nu = copy_vector(a[3], single);
        size_t nr = vector_length(a[4], 1);
        mxArray *b_r = copy_vector(a[4], single);
        scalar(a[5]);
        size_t nc = nx;
        mxArray *b_c = numeric(nc > 0 ? nc : 1, single);
        mxArray *out = numeric(5, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_uncertainty_budget(taylor, &ctx_model, (double *)mxGetData(b_x), nx, (double *)mxGetData(b_u), nu, (double *)mxGetData(b_nu), nnu, (double *)mxGetData(b_r), nr, number(a[5], 0), (double *)mxGetData(b_c), nc, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_x);
        mxDestroyArray(b_u);
        mxDestroyArray(b_nu);
        mxDestroyArray(b_r);
        if (ctx_model.failed) { status = RM_GUM_INVALID_INPUT; }
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_c, (mwSize)nc);
        const char *fields[] = {"out", "c"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "c", b_c);
        return record;
    }
}
static mxArray *vector_uncertainty_contributions(const mxArray *const *a, int single, rm_gum_error_detail *error_detail) {
    if (single) {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t ncontributions = nc;
        mxArray *b_contributions = numeric(ncontributions > 0 ? ncontributions : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_uncertainty_contributions_f32((float *)mxGetData(b_c), nc, (float *)mxGetData(b_u), nu, (float *)mxGetData(b_contributions), ncontributions, (float *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_contributions, (mwSize)ncontributions);
        const char *fields[] = {"out", "contributions"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "contributions", b_contributions);
        return record;
    }
    else {
        size_t nc = vector_length(a[0], 1);
        mxArray *b_c = copy_vector(a[0], single);
        size_t nu = vector_length(a[1], 1);
        mxArray *b_u = copy_vector(a[1], single);
        size_t ncontributions = nc;
        mxArray *b_contributions = numeric(ncontributions > 0 ? ncontributions : 1, single);
        mxArray *out = numeric(1, single);
        rm_gum_error_detail detail = {0};
        int32_t status = rm_gum_uncertainty_contributions((double *)mxGetData(b_c), nc, (double *)mxGetData(b_u), nu, (double *)mxGetData(b_contributions), ncontributions, (double *)mxGetData(out), &detail);
        mxDestroyArray(b_c);
        mxDestroyArray(b_u);
        detail.code = status;
        *error_detail = detail;
        mxSetM(b_contributions, (mwSize)ncontributions);
        const char *fields[] = {"out", "contributions"};
        mxArray *record = mxCreateStructMatrix(1, 1, 2, fields);
        mxSetField(record, 0, "out", out);
        mxSetField(record, 0, "contributions", b_contributions);
        return record;
    }
}
static int32_t call_uniform_open(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_uniform_open_f32(word(a[0], i), (float *)out, detail); }
    else { return rm_gum_uniform_open(word(a[0], i), (double *)out, detail); }
}
static int32_t call_z_prime_score(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_z_prime_score_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float)number(a[3], i), (float *)out, detail); }
    else { return rm_gum_z_prime_score(number(a[0], i), number(a[1], i), number(a[2], i), number(a[3], i), (double *)out, detail); }
}
static int32_t call_z_score(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_z_score_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float *)out, detail); }
    else { return rm_gum_z_score(number(a[0], i), number(a[1], i), number(a[2], i), (double *)out, detail); }
}
static int32_t call_zeta_score(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_zeta_score_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float)number(a[3], i), (float *)out, detail); }
    else { return rm_gum_zeta_score(number(a[0], i), number(a[1], i), number(a[2], i), number(a[3], i), (double *)out, detail); }
}
static const binding bindings[] = {
    {"acceptance_limits", 4, NULL, vector_acceptance_limits},
    {"acceptance_limits_guarded", 3, NULL, vector_acceptance_limits_guarded},
    {"combined_standard_uncertainty", 2, NULL, vector_combined_standard_uncertainty},
    {"combined_standard_uncertainty_correlated", 3, NULL, vector_combined_standard_uncertainty_correlated},
    {"combined_standard_uncertainty_covariance", 2, NULL, vector_combined_standard_uncertainty_covariance},
    {"conformity_decision", 6, NULL, vector_conformity_decision},
    {"conformity_probability", 5, call_conformity_probability, NULL},
    {"consensus_dersimonian_laird", 2, NULL, vector_consensus_dersimonian_laird},
    {"consensus_mandel_paule", 2, NULL, vector_consensus_mandel_paule},
    {"consistency_chi_square", 2, NULL, vector_consistency_chi_square},
    {"consumer_risk", 7, call_consumer_risk, NULL},
    {"contribution_shares", 2, NULL, vector_contribution_shares},
    {"coverage_factor", 2, call_coverage_factor, NULL},
    {"coverage_factor_arcsine", 1, call_coverage_factor_arcsine, NULL},
    {"coverage_factor_trapezoidal", 2, call_coverage_factor_trapezoidal, NULL},
    {"coverage_probability", 2, call_coverage_probability, NULL},
    {"coverage_probability_trapezoidal", 2, call_coverage_probability_trapezoidal, NULL},
    {"coverage_region_factor", 2, call_coverage_region_factor, NULL},
    {"coverage_region_probability", 2, call_coverage_region_probability, NULL},
    {"degree_of_equivalence", 5, NULL, vector_degree_of_equivalence},
    {"degree_of_equivalence_to_weighted_mean", 3, NULL, vector_degree_of_equivalence_to_weighted_mean},
    {"effective_degrees_of_freedom", 3, NULL, vector_effective_degrees_of_freedom},
    {"en_number", 4, call_en_number, NULL},
    {"expanded_uncertainty", 3, call_expanded_uncertainty, NULL},
    {"guard_band_simple", 2, call_guard_band_simple, NULL},
    {"gum_validation", 6, NULL, vector_gum_validation},
    {"mc_coverage_region_factor", 5, NULL, vector_mc_coverage_region_factor},
    {"mc_multivariate_summary", 2, NULL, vector_mc_multivariate_summary},
    {"mc_summary", 2, NULL, vector_mc_summary},
    {"measurement_capability_index", 3, call_measurement_capability_index, NULL},
    {"mixed_derivatives", 4, NULL, vector_mixed_derivatives},
    {"monte_carlo_adaptive", 6, NULL, vector_monte_carlo_adaptive},
    {"monte_carlo_fixed", 5, NULL, vector_monte_carlo_fixed},
    {"monte_carlo_fixed_correlated", 6, NULL, vector_monte_carlo_fixed_correlated},
    {"nonconformance_probability", 5, call_nonconformance_probability, NULL},
    {"normal_cdf", 1, call_normal_cdf, NULL},
    {"normal_quantile", 1, call_normal_quantile, NULL},
    {"output_correlation", 2, NULL, vector_output_correlation},
    {"output_covariance", 3, NULL, vector_output_covariance},
    {"pairwise_degree_of_equivalence", 4, NULL, vector_pairwise_degree_of_equivalence},
    {"producer_risk", 7, call_producer_risk, NULL},
    {"relative_uncertainty_power_model", 3, NULL, vector_relative_uncertainty_power_model},
    {"sample", 2, NULL, vector_sample},
    {"score_class", 2, NULL, vector_score_class},
    {"second_order_standard_uncertainty", 3, NULL, vector_second_order_standard_uncertainty},
    {"sensitivity_coefficients", 2, NULL, vector_sensitivity_coefficients},
    {"student_t_cdf", 2, call_student_t_cdf, NULL},
    {"student_t_quantile", 2, call_student_t_quantile, NULL},
    {"test_uncertainty_ratio", 3, call_test_uncertainty_ratio, NULL},
    {"type_a_correlation", 2, NULL, vector_type_a_correlation},
    {"type_a_covariance_of_means", 2, NULL, vector_type_a_covariance_of_means},
    {"type_a_evaluation", 1, NULL, vector_type_a_evaluation},
    {"type_b_arcsine", 1, call_type_b_arcsine, NULL},
    {"type_b_curvilinear_trapezoidal", 2, call_type_b_curvilinear_trapezoidal, NULL},
    {"type_b_degrees_of_freedom", 1, call_type_b_degrees_of_freedom, NULL},
    {"type_b_rectangular", 1, call_type_b_rectangular, NULL},
    {"type_b_trapezoidal", 2, call_type_b_trapezoidal, NULL},
    {"type_b_triangular", 1, call_type_b_triangular, NULL},
    {"uncertainty_budget", 6, NULL, vector_uncertainty_budget},
    {"uncertainty_contributions", 2, NULL, vector_uncertainty_contributions},
    {"uniform_open", 1, call_uniform_open, NULL},
    {"z_prime_score", 4, call_z_prime_score, NULL},
    {"z_score", 3, call_z_score, NULL},
    {"zeta_score", 4, call_zeta_score, NULL},
};
