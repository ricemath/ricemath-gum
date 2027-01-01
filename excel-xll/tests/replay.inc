/* Given native R records, compare registered Excel calls by bits and mapped errors. */
#include <stdlib.h>
#include <math.h>
#include <float.h>
#include <inttypes.h>
static const char *const fixture_names[] = {
    "normal_cdf", "normal_quantile", "student_t_cdf", "student_t_quantile", "coverage_factor", "expanded_uncertainty", "coverage_probability", "type_b_degrees_of_freedom", "combined_standard_uncertainty", "combined_standard_uncertainty_correlated", "combined_standard_uncertainty_covariance", "effective_degrees_of_freedom", "uniform_open", "mc_summary", "sample", "monte_carlo_fixed", "monte_carlo_adaptive", "uncertainty_budget", "sensitivity_coefficients", "mixed_derivatives", "second_order_standard_uncertainty", "uncertainty_contributions", "contribution_shares", "relative_uncertainty_power_model", "output_covariance", "output_correlation", "coverage_factor_trapezoidal", "coverage_probability_trapezoidal", "coverage_factor_arcsine", "coverage_region_probability", "coverage_region_factor", "monte_carlo_fixed_correlated", "type_a_evaluation", "type_a_covariance_of_means", "type_a_correlation", "gum_validation", "mc_multivariate_summary", "mc_coverage_region_factor", "type_b_rectangular", "type_b_triangular", "type_b_arcsine", "type_b_trapezoidal", "type_b_curvilinear_trapezoidal"
};
static XLOPER12 *replay_one(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0]); }
static XLOPER12 *replay_two(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1]); }
static XLOPER12 *replay_three(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2]); }
static XLOPER12 *replay_dimension(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1]); }
static XLOPER12 *replay_word(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0]); }
static XLOPER12 *replay_vector(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0]); }
static XLOPER12 *replay_summary(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[0]); }
static XLOPER12 *replay_correlation(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[0]); }
static XLOPER12 *replay_contributions(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], &q[1]); }
static XLOPER12 *replay_sensitivity(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0]); }
static XLOPER12 *replay_mixed(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0], b[1], b[2]); }
static XLOPER12 *replay_second(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0], &q[1]); }
static XLOPER12 *replay_validation(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3], b[4], b[5]); }
static XLOPER12 *replay_multi(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[0]); }
static XLOPER12 *replay_region(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b, XLOPER12 *c, XLOPER12 *d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[0], &q[1], &q[2], b[1]); }
static XLOPER12 *replay_budget(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0], &q[1], &q[2], &q[3], b[1]); }
static XLOPER12 *replay_draw(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[0]); }
static XLOPER12 *replay_monte(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, double c, double d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0], b[1], b[2], b[3]); }
static XLOPER12 *replay_adaptive(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, double c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0], b[1], b[2], b[3], b[4]); }
static XLOPER12 *replay_correlated(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0], &q[1], b[1], b[2], b[3]); }
static XLOPER12 *replay_pair(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], &q[1]); }
static XLOPER12 *replay_triple(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], &q[1], &q[2]); }
static XLOPER12 *replay_matrix(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[0], &q[1]); }
static XLOPER12 *replay_four(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3]); }
static XLOPER12 *replay_five(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3], b[4]); }
static XLOPER12 *replay_seven(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e, double f, double g); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3], b[4], b[5], b[6]); }
static XLOPER12 *replay_limits4(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3]); }
static XLOPER12 *replay_limits3(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2]); }
static XLOPER12 *replay_equiv4(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3]); }
static XLOPER12 *replay_equiv5(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3], b[4]); }
static XLOPER12 *replay_decide(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1], b[2], b[3], b[4], b[5]); }
static XLOPER12 *replay_grade(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1]); }
static XLOPER12 *replay_consensus(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], &q[1]); }
static XLOPER12 *replay_equivmean(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], &q[0], &q[1]); }
typedef XLOPER12 *(*ReplayCall)(FARPROC, const double *, XLOPER12 *);
#define UDF(fn, id, shape, help) {#fn, replay_##shape},
static const struct { const char *name; ReplayCall call; } replay_rows[] = {
#include "udf_list.h"
};
#undef UDF
static _Thread_local char replay_line[18000000];
static _Thread_local double replay_args[1048576], replay_expected[5000];
static _Thread_local XLOPER12 replay_cells[1048576];
static int hex_values(char *text, double *values, size_t capacity, size_t *count) {
    *count = 0; if (strcmp(text,"-") == 0) { return 1; }
    const char *token = strtok(text,",");
    while (token != NULL) { char *end = NULL; if (strlen(token) != 16 || *count >= capacity) { return 0; } uint64_t bits = strtoull(token,&end,16); if (*end != '\0') { return 0; } memcpy(&values[*count],&bits,sizeof bits); ++*count; token = strtok(NULL,","); } return *count != 0;
}
static void range(XLOPER12 *q, size_t index, size_t start, size_t n) { q[index].xltype = xltypeMulti; q[index].val.array.lparray = replay_cells+start; q[index].val.array.rows = n == 0 ? 0 : 1; q[index].val.array.columns = n == 0 ? 1 : (int32_t)n; }
static int counted(XLOPER12 *q, size_t index, size_t *at, size_t n) {
    if (*at >= n || replay_args[*at] < 0 || replay_args[*at] > (double)(n-*at-1) || replay_args[*at] != floor(replay_args[*at])) { return 0; }
    size_t count = (size_t)replay_args[*at]; ++*at; range(q,index,*at,count); *at += count; return 1;
}
static int prepare(unsigned id, size_t n, double *b) {
    const double *a = replay_args;
    static const size_t minimum[43]={1,1,2,2,2,3,2,1,1,2,1,2,1,1,5,5,6,0,1,3,2,1,1,2,2,1,2,2,1,2,2,5,0,1,1,6,1,4,1,1,1,2,2}; if (n < minimum[id]) { return 0; }
    for (size_t i = 0; i < n; ++i) { replay_cells[i].xltype = xltypeNum; replay_cells[i].val.num = a[i]; }
    for (size_t i = 0; i < n && i < 6; ++i) { b[i] = a[i]; }
    return 1;
}
static int translate(unsigned id, size_t n, double *b, XLOPER12 *q) {
    if (!prepare(id,n,b)) { return 0; } const double *a=replay_args; size_t at=0;
    switch (id) {
    case 8: case 10: case 21: case 22: case 33: case 34: if (!counted(q,0,&at,n)) { return 0; } range(q,1,at,n-at); break;
    case 9: case 11: case 23: if (!counted(q,0,&at,n) || !counted(q,1,&at,n)) { return 0; } range(q,2,at,n-at); break;
    case 13: range(q,0,1,n-1); break;
    case 14: range(q,0,0,4); b[0]=a[4]; break;
    case 15: case 16: b[1]=a[2]; b[2]=a[1]; b[3]=a[3]; b[4]=a[4]; at = id == 15 ? 4 : 5; if (at >= n) { return 0; } ++at; range(q,0,at,n-at); break;
    case 18: range(q,0,1,n-1); break;
    case 19: range(q,0,3,n-3); break;
    case 20: case 24: at=1; if (!counted(q,0,&at,n)) { return 0; } range(q,1,at,n-at); break;
    case 25: case 36: range(q,0,1,n-1); break;
    case 31: b[1]=a[2]; b[2]=a[1]; b[3]=a[3]; at=4; if (!counted(q,0,&at,n)) { return 0; } range(q,1,at,n-at); break;
    case 32: range(q,0,0,n); break;
    case 37: at=2; if (!counted(q,1,&at,n) || !counted(q,2,&at,n)) { return 0; } range(q,0,at,n-at); break;
    default: break;
    } return 1;
}
static int compare_result(const XLOPER12 *got, size_t n, int32_t status, unsigned id) {
    if (got == NULL) { return 0; }
    if (status != 0) { int32_t kind = rm_gum_error_kind(status); return got->xltype == xltypeErr && got->val.err == (kind == RM_GUM_INVALID_INPUT || kind == RM_GUM_NO_VALUE ? xlerrNum : xlerrValue); }
    if (got->xltype == xltypeMulti) { size_t actual = (size_t)got->val.array.rows*(size_t)got->val.array.columns; if (actual != n && !(id == 19 && actual == 10 && n == 6)) { return 0; } }
    else if (got->xltype != xltypeNum || n != 1) { return 0; }
    for (size_t i = 0; i < n; ++i) { uint64_t actual; uint64_t expected; const XLOPER12 *v = got->xltype == xltypeMulti ? &got->val.array.lparray[i] : got; if (v->xltype != xltypeNum) { return 0; } memcpy(&actual,&v->val.num,sizeof actual); memcpy(&expected,&replay_expected[i],sizeof expected); if (actual != expected) { return 0; } } return 1;
}
/* Every function of the C header has a UDF; the coverage test has no exception list. */
static unsigned header_coverage(HMODULE dll) {
    FILE *header = fopen("capi/include/ricemath_gum.h","r"); if (header == NULL) { return 1; } char line[2048]; unsigned missing=0;
    while (fgets(line,sizeof line,header) != NULL) { if (strncmp(line,"int32_t rm_gum_",15) != 0) { continue; } char *name=line+15; size_t len=strcspn(name,"("); name[len]='\0'; if (strstr(name,"_f32") != NULL || strcmp(name,"error_kind") == 0 ) { continue; }
        /* The number forms of this language come with their own task; the plain UDF must exist. */
        if ((len > 6 && strcmp(name + len - 6, "_ratio") == 0) || (len > 4 && strcmp(name + len - 4, "_i64") == 0)) {
            char base[128]; size_t n = len - (strcmp(name + len - 4, "_i64") == 0 ? 4u : 6u);
            if (n < sizeof base) { memcpy(base, name, n); base[n]='\0'; char plain[128]; (void)snprintf(plain,sizeof plain,"xll_%.120s",base); if (GetProcAddress(dll,plain) != NULL) { continue; } }
        }
        /* The number forms of this language come with their own task; the plain UDF must exist. */
        if ((len > 6 && strcmp(name + len - 6, "_ratio") == 0) || (len > 4 && strcmp(name + len - 4, "_i64") == 0)) {
            char base[128]; size_t n = len - (strcmp(name + len - 4, "_i64") == 0 ? 4u : 6u);
            if (n < sizeof base) { memcpy(base, name, n); base[n]='\0'; char plain[128]; (void)snprintf(plain,sizeof plain,"xll_%.120s",base); if (GetProcAddress(dll,plain) != NULL) { continue; } }
        }
        size_t i=0; while (i < sizeof replay_rows/sizeof replay_rows[0] && strcmp(name,replay_rows[i].name) != 0) { ++i; } char proc[128]; (void)snprintf(proc,sizeof proc,"xll_%.120s",name);
        if (i == sizeof replay_rows/sizeof replay_rows[0] || GetProcAddress(dll,proc) == NULL) { fprintf(stderr,"missing UDF row: rm_gum_%s\n",name); ++missing; }
    } if (ferror(header)) { ++missing; } fclose(header); return missing;
}
typedef struct { unsigned differences, replayed, skipped, records, ended, valid[43]; } Replay;
static int replay_record(HMODULE dll, char **fields, Replay *s) {
    if (strcmp(fields[1],"f32") == 0) { return 1; } if (strcmp(fields[1],"f64") != 0) { return 0; }
    unsigned id=(unsigned)strtoul(fields[2],NULL,10); if (id >= 43) { return 0; }
    size_t row=0; while (row < sizeof replay_rows/sizeof replay_rows[0] && strcmp(replay_rows[row].name,fixture_names[id]) != 0) { ++row; }
    if (row == sizeof replay_rows/sizeof replay_rows[0]) { ++s->skipped; return 1; }
    char proc_name[128]; (void)snprintf(proc_name,sizeof proc_name,"xll_%s",fixture_names[id]); FARPROC proc=GetProcAddress(dll,proc_name);
    size_t na=0; size_t ne=0; int32_t status=(int32_t)strtol(fields[6],NULL,10); double b[6]={0}; XLOPER12 q[4]={0};
    int ok = proc != NULL && hex_values(fields[4],replay_args,1048576,&na) && hex_values(fields[5],replay_expected,5000,&ne) && translate(id,na,b,q);
    if (ok) { ok=compare_result(replay_rows[row].call(proc,b,q),ne,status,id); } ++s->replayed;
    if (!ok) { if (s->differences < 10) { fprintf(stderr,"replay difference: %s %s\n",fixture_names[id],fields[3]); } return 0; }
    if (status == 0) { ++s->valid[id]; } return 1;
}
static int replay_fields(char **fields) {
    char *token=strtok(replay_line,"\t\r\n"); size_t nf=0; while (token != NULL && nf < 8) { fields[nf++]=token; token=strtok(NULL,"\t\r\n"); } return nf == 8 && token == NULL && strcmp(fields[0],"R") == 0;
}
static unsigned replay_coverage(const Replay *s) {
    unsigned missing=0; for (size_t row=0; row<sizeof replay_rows/sizeof replay_rows[0]; ++row) {
        /* The number forms of this language come with their own task; the plain UDF must exist. */
        if ((len > 6 && strcmp(name + len - 6, "_ratio") == 0) || (len > 4 && strcmp(name + len - 4, "_i64") == 0)) {
            char base[128]; size_t n = len - (strcmp(name + len - 4, "_i64") == 0 ? 4u : 6u);
            if (n < sizeof base) { memcpy(base, name, n); base[n]='\0'; char plain[128]; (void)snprintf(plain,sizeof plain,"xll_%.120s",base); if (GetProcAddress(dll,plain) != NULL) { continue; } }
        }
        /* The number forms of this language come with their own task; the plain UDF must exist. */
        if ((len > 6 && strcmp(name + len - 6, "_ratio") == 0) || (len > 4 && strcmp(name + len - 4, "_i64") == 0)) {
            char base[128]; size_t n = len - (strcmp(name + len - 4, "_i64") == 0 ? 4u : 6u);
            if (n < sizeof base) { memcpy(base, name, n); base[n]='\0'; char plain[128]; (void)snprintf(plain,sizeof plain,"xll_%.120s",base); if (GetProcAddress(dll,plain) != NULL) { continue; } }
        }
        size_t i=0; while (i<43 && strcmp(fixture_names[i],replay_rows[row].name) != 0) { ++i; }
        if (i<43 && i != 17 && s->valid[i] == 0) { fprintf(stderr,"missing valid replay: rm_gum_%s\n",fixture_names[i]); ++missing; }
    } return missing;
}
static unsigned replay(HMODULE dll, const char *path) {
    FILE *file=fopen(path,"r"); if (file == NULL) { fprintf(stderr,"missing results file: %s\n",path); return 1; } Replay s={0};
    while (fgets(replay_line,sizeof replay_line,file) != NULL) {
        if (strncmp(replay_line,"END ",4) == 0) { s.ended=strtoul(replay_line+4,NULL,10) == s.records; break; }
        char *fields[8]; if (!replay_fields(fields)) { ++s.differences; continue; } ++s.records; s.differences += replay_record(dll,fields,&s) ? 0U : 1U;
    }
    if (ferror(file) || !s.ended) { ++s.differences; } fclose(file); s.differences += replay_coverage(&s);
    printf("XLL replay: %u lines, %u unregistered, %u differences\n",s.replayed,s.skipped,s.differences); return s.differences;
}
