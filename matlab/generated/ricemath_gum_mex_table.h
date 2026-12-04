/* Generated; do not edit. */
static int32_t call_coverage_factor(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_factor_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_factor((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_factor_arcsine(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_factor_arcsine_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_coverage_factor_arcsine((double)number(a[0], i), (double *)out, detail); }
}
static int32_t call_coverage_factor_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_factor_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_factor_trapezoidal((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_probability(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_probability_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_probability((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_probability_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_probability_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_probability_trapezoidal((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_region_factor(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_region_factor_f32((float)number(a[0], i), count(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_region_factor((double)number(a[0], i), count(a[1], i), (double *)out, detail); }
}
static int32_t call_coverage_region_probability(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_coverage_region_probability_f32((float)number(a[0], i), count(a[1], i), (float *)out, detail); }
    else { return rm_gum_coverage_region_probability((double)number(a[0], i), count(a[1], i), (double *)out, detail); }
}
static int32_t call_expanded_uncertainty(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_expanded_uncertainty_f32((float)number(a[0], i), (float)number(a[1], i), (float)number(a[2], i), (float *)out, detail); }
    else { return rm_gum_expanded_uncertainty((double)number(a[0], i), (double)number(a[1], i), (double)number(a[2], i), (double *)out, detail); }
}
static int32_t call_normal_cdf(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_normal_cdf_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_normal_cdf((double)number(a[0], i), (double *)out, detail); }
}
static int32_t call_normal_quantile(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_normal_quantile_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_normal_quantile((double)number(a[0], i), (double *)out, detail); }
}
static int32_t call_student_t_cdf(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_student_t_cdf_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_student_t_cdf((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_student_t_quantile(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_student_t_quantile_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_student_t_quantile((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_type_b_arcsine(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_arcsine_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_arcsine((double)number(a[0], i), (double *)out, detail); }
}
static int32_t call_type_b_curvilinear_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_curvilinear_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_type_b_curvilinear_trapezoidal((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_type_b_degrees_of_freedom(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_degrees_of_freedom_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_degrees_of_freedom((double)number(a[0], i), (double *)out, detail); }
}
static int32_t call_type_b_rectangular(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_rectangular_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_rectangular((double)number(a[0], i), (double *)out, detail); }
}
static int32_t call_type_b_trapezoidal(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_trapezoidal_f32((float)number(a[0], i), (float)number(a[1], i), (float *)out, detail); }
    else { return rm_gum_type_b_trapezoidal((double)number(a[0], i), (double)number(a[1], i), (double *)out, detail); }
}
static int32_t call_type_b_triangular(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_type_b_triangular_f32((float)number(a[0], i), (float *)out, detail); }
    else { return rm_gum_type_b_triangular((double)number(a[0], i), (double *)out, detail); }
}
static int32_t call_uniform_open(const mxArray *const *a, mwIndex i, int single, void *out, rm_gum_error_detail *detail) {
    if (single) { return rm_gum_uniform_open_f32(word(a[0], i), (float *)out, detail); }
    else { return rm_gum_uniform_open(word(a[0], i), (double *)out, detail); }
}
static const binding bindings[] = {
    {"coverage_factor", 2, call_coverage_factor},
    {"coverage_factor_arcsine", 1, call_coverage_factor_arcsine},
    {"coverage_factor_trapezoidal", 2, call_coverage_factor_trapezoidal},
    {"coverage_probability", 2, call_coverage_probability},
    {"coverage_probability_trapezoidal", 2, call_coverage_probability_trapezoidal},
    {"coverage_region_factor", 2, call_coverage_region_factor},
    {"coverage_region_probability", 2, call_coverage_region_probability},
    {"expanded_uncertainty", 3, call_expanded_uncertainty},
    {"normal_cdf", 1, call_normal_cdf},
    {"normal_quantile", 1, call_normal_quantile},
    {"student_t_cdf", 2, call_student_t_cdf},
    {"student_t_quantile", 2, call_student_t_quantile},
    {"type_b_arcsine", 1, call_type_b_arcsine},
    {"type_b_curvilinear_trapezoidal", 2, call_type_b_curvilinear_trapezoidal},
    {"type_b_degrees_of_freedom", 1, call_type_b_degrees_of_freedom},
    {"type_b_rectangular", 1, call_type_b_rectangular},
    {"type_b_trapezoidal", 2, call_type_b_trapezoidal},
    {"type_b_triangular", 1, call_type_b_triangular},
    {"uniform_open", 1, call_uniform_open},
};
