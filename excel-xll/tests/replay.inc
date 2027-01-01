/* Given native R records, compare registered Excel calls by bits and mapped errors. */
#include <stdlib.h>
#include <math.h>
#include <float.h>
#include <inttypes.h>
static const char *const fixture_names[] = {
    "normal_cdf", "normal_quantile", "student_t_cdf", "student_t_quantile", "coverage_factor", "expanded_uncertainty", "coverage_probability", "type_b_degrees_of_freedom", "combined_standard_uncertainty", "combined_standard_uncertainty_corr <<cut 854 chars by kit>>
};
static XLOPER12 *replay_one(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0]); }
static XLOPER12 *replay_two(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1]); }
static XLOPER12 *replay_three(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[ <<cut 18 chars by kit>>
static XLOPER12 *replay_dimension(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[ <<cut 6 chars by kit>>
static XLOPER12 *replay_word(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0]); }
static XLOPER12 *replay_vector(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0]); }
static XLOPER12 *replay_summary(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0],  <<cut 8 chars by kit>>
static XLOPER12 *replay_correlation(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[ <<cut 12 chars by kit>>
static XLOPER12 *replay_contributions(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return cal <<cut 18 chars by kit>>
static XLOPER12 *replay_sensitivity(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0 <<cut 12 chars by kit>>
static XLOPER12 *replay_mixed(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); r <<cut 38 chars by kit>>
static XLOPER12 *replay_second(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return  <<cut 27 chars by kit>>
static XLOPER12 *replay_validation(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *) <<cut 71 chars by kit>>
static XLOPER12 *replay_multi(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[ <<cut 6 chars by kit>>
static XLOPER12 *replay_region(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b, XLOPER12 *c, XLOPER12 *d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc <<cut 63 chars by kit>>
static XLOPER12 *replay_budget(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const <<cut 83 chars by kit>>
static XLOPER12 *replay_draw(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0], b[0 <<cut 5 chars by kit>>
static XLOPER12 *replay_monte(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, double c, double d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeo <<cut 54 chars by kit>>
static XLOPER12 *replay_adaptive(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, double c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void * <<cut 73 chars by kit>>
static XLOPER12 *replay_correlated(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const v <<cut 79 chars by kit>>
static XLOPER12 *replay_pair(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q[0],  <<cut 9 chars by kit>>
static XLOPER12 *replay_triple(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); retu <<cut 31 chars by kit>>
static XLOPER12 *replay_matrix(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, double b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return  <<cut 27 chars by kit>>
static XLOPER12 *replay_four(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); retur <<cut 33 chars by kit>>
static XLOPER12 *replay_five(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof ca <<cut 49 chars by kit>>
static XLOPER12 *replay_seven(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e, double f, double g); Call call; (void)b; (void)q; memcpy((void *)&call, (const vo <<cut 82 chars by kit>>
static XLOPER12 *replay_limits4(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); re <<cut 36 chars by kit>>
static XLOPER12 *replay_limits3(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call( <<cut 20 chars by kit>>
static XLOPER12 *replay_equiv4(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); ret <<cut 35 chars by kit>>
static XLOPER12 *replay_equiv5(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof  <<cut 51 chars by kit>>
static XLOPER12 *replay_decide(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b, double c, double d, double e, double f); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&pro <<cut 67 chars by kit>>
static XLOPER12 *replay_grade(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, double b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(b[0], b[1]); <<cut 2 chars by kit>>
static XLOPER12 *replay_consensus(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(XLOPER12 *a, XLOPER12 *b); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(&q <<cut 14 chars by kit>>
static XLOPER12 *replay_equivmean(FARPROC proc, const double *b, XLOPER12 *q) { typedef XLOPER12 *(WINAPI *Call)(double a, XLOPER12 *b, XLOPER12 *c); Call call; (void)b; (void)q; memcpy((void *)&call, (const void *)&proc, sizeof call); retu <<cut 30 chars by kit>>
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
    while (token != NULL) { char *end = NULL; if (strlen(token) != 16 || *count >= capacity) { return 0; } uint64_t bits = strtoull(token,&end,16); if (*end != '\0') { return 0; } memcpy(&values[*count],&bits,sizeof bits); ++*count; token = <<cut 40 chars by kit>>
}
static void range(XLOPER12 *q, size_t index, size_t start, size_t n) { q[index].xltype = xltypeMulti; q[index].val.array.lparray = replay_cells+start; q[index].val.array.rows = n == 0 ? 0 : 1; q[index].val.array.columns = n == 0 ? 1 : (int3 <<cut 8 chars by kit>>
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
    case 31: b[1]=a[2]; b[2]=a[1]; b[3]=a[3
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 5980 bytes)
