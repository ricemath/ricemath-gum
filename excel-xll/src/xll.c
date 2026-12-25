/* Clang's size_t typedef is in this private fragment. include-cleaner on some
   versions does not treat stddef.h as the provider. GCC keeps the public header. */
#ifdef __clang__
#include <__stddef_size_t.h>
#endif
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_gum.h"
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <math.h>
#include <string.h>
#define CAP ((size_t)1048576)
static Excel12vFn excel;
static _Thread_local double inputs[4][CAP], work[CAP], trials[CAP], numbers[RM_GUM_MAX_INPUTS * RM_GUM_MAX_INPUTS + RM_GUM_MAX_INPUTS + 10];

static _Thread_local XLOPER12 result, output[RM_GUM_MAX_INPUTS * RM_GUM_MAX_INPUTS + RM_GUM_MAX_INPUTS + 10];
static XLOPER12 *failure(int32_t code) {
    int32_t kind = rm_gum_error_kind(code);
    result.xltype = xltypeErr;
    result.val.err = kind == RM_GUM_INVALID_INPUT || kind == RM_GUM_NO_VALUE ? xlerrNum : xlerrValue;
    return &result;
}
static XLOPER12 *scalar(int32_t code, double value) {
    if (code != 0) { return failure(code); }
    result.xltype = xltypeNum; result.val.num = value; return &result;
}
static int slice(XLOPER12 *input, double *values, size_t *len) {
    XLOPER12 coerced = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type}; int ok = 0;
    if (excel == NULL || input == NULL || excel(xlCoerce, &coerced, 2, args) != xlretSuccess) { return 0; }
    if ((coerced.xltype & 0xfffU) == xltypeMulti && coerced.val.array.rows >= 0 &&
        coerced.val.array.columns > 0 && coerced.val.array.lparray != NULL) {
        size_t count = (size_t)coerced.val.array.rows * (size_t)coerced.val.array.columns;
        if (count <= CAP) {
            ok = 1; *len = count;
            for (size_t i = 0; i < count; ++i) {
                const XLOPER12 *cell = &coerced.val.array.lparray[i];
                if (cell->xltype == xltypeNum) { values[i] = cell->val.num; }
                else if (cell->xltype == xltypeInt) { values[i] = cell->val.w; }
                else { ok = 0; break; }
            }
        }
    }
    XLOPER12 *release[] = {&coerced}; excel(xlFree, NULL, 1, release); return ok;
}
typedef int32_t (*PairFn)(const double *, size_t, const double *, size_t, double *, rm_gum_error_detail *);
typedef int32_t (*TripleFn)(const double *, size_t, const double *, size_t, const double *, size_t, double *, rm_gum_error_detail *);
static XLOPER12 *pair(PairFn fn, XLOPER12 *a, XLOPER12 *b) {
    double *x = inputs[0]; double *y = inputs[1]; double value = 0; size_t nx = 0; size_t ny = 0;
    if (!slice(a, x, &nx) || !slice(b, y, &ny)) { return failure(RM_GUM_INVALID_INPUT); }
    int32_t code = fn(x, nx, y, ny, &value, NULL); return scalar(code, value);
}
static XLOPER12 *triple(TripleFn fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c) {
    double *x = inputs[0]; double *y = inputs[1]; double *z = inputs[2]; double value = 0; size_t nx = 0; size_t ny = 0; size_t nz = 0;
    if (!slice(a, x, &nx) || !slice(b, y, &ny) || !slice(c, z, &nz)) { return failure(RM_GUM_INVALID_INPUT); }
    int32_t code = fn(x, nx, y, ny, z, nz, &value, NULL); return scalar(code, value);
}
static XLOPER12 *matrix(XLOPER12 *a, double m, XLOPER12 *b) {
    double *x = inputs[0]; double *y = inputs[1]; double *values = numbers; size_t nx = 0; size_t ny = 0; uint32_t ignored = 0;
    if (!(m >= 1 && m <= RM_GUM_MAX_INPUTS) || m != floor(m)) { return failure(RM_GUM_INVALID_INPUT); }
    size_t count = (size_t)m; size_t len = count * count;
    if (!slice(a, x, &nx) || !slice(b, y, &ny)) { return failure(RM_GUM_INVALID_INPUT); }
    int32_t code = rm_gum_output_covariance(x, nx, count, y, ny, values, len, &ignored, NULL);
    if (code != 0) { return failure(code); }
    for (size_t i = 0; i < len; ++i) { output[i].xltype = xltypeNum; output[i].val.num = values[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = output;
    result.val.array.rows = (int32_t)count; result.val.array.columns = (int32_t)count; return &result;
}
#define DECL_pair(fn) (XLOPER12 *a, XLOPER12 *b)
#define DECL_triple(fn) (XLOPER12 *a, XLOPER12 *b, XLOPER12 *c)
#define DECL_matrix(fn) (XLOPER12 *a, double m, XLOPER12 *b)
#define CALL_pair(fn) pair(rm_gum_##fn, a, b)
#define CALL_triple(fn) triple(rm_gum_##fn, a, b, c)
#define CALL_matrix(fn) matrix(a, m, b)
/* Scratch and results belong to the calling Excel thread. */
static int integer(double value, double maximum) { return value >= 0 && value <= maximum && value == floor(value); }
static XLOPER12 *record(int32_t code, size_t n) {
    if (code != 0) { return failure(code); }
    for (size_t i = 0; i < n; ++i) { output[i].xltype = xltypeNum; output[i].val.num = numbers[i]; }
    result.xltype = xltypeMulti; result.val.array.lparray = output; result.val.array.rows = 1; result.val.array.columns = (int32_t)n; return &result;
}
#define READ(arg, slot, len) size_t len = 0; if (!slice(arg, inputs[slot], &(len))) { return failure(RM_GUM_INVALID_INPUT); }
#define CHECK_INT(arg, max) if (!integer(arg, max)) { return failure(RM_GUM_INVALID_INPUT); }
#define NUMBER(expr) int32_t code = (expr); return scalar(code, numbers[0])
#define RECORD(expr, n) int32_t code = (expr); return record(code, n)
static XLOPER12 *one(int32_t (*fn)(double, double *, rm_gum_error_detail *), double a) { NUMBER(fn(a, numbers, NULL)); }
static XLOPER12 *two(int32_t (*fn)(double, double, double *, rm_gum_error_detail *), double a, double b) { NUMBER(fn(a, b, numbers, NULL)); }
static XLOPER12 *three(int32_t (*fn)(double, double, double, double *, rm_gum_error_detail *), double a, double b, double c) { NUMBER(fn(a, b, c, numbers, NULL)); }
static XLOPER12 *dimension(int32_t (*fn)(double, uint32_t, double *, rm_gum_error_detail *), double a, double b) { CHECK_INT(b, UINT32_MAX); NUMBER(fn(a, (uint32_t)b, numbers, NULL)); }
static XLOPER12 *four(int32_t (*fn)(double, double, double, double, double *, rm_gum_error_detail *), double a, double b, double c, double d) { NUMBER(fn(a, b, c, d, numbers, NULL)); }
static XLOPER12 *five(int32_t (*fn)(double, double, double, double, double, double *, rm_gum_error_detail *), double a, double b, double c, double d, double e) { NUMBER(fn(a, b, c, d, e, numbers, NULL)); }
static XLOPER12 *seven(int32_t (*fn)(double, double, double, double, double, double, double, double *, rm_gum_error_detail *), double a, double b, double c, double d, double e, double f, double g) { NUMBER(fn(a, b, c, d, e, f, g, numbers, NULL)); }
static XLOPER12 *limits4(int32_t (*fn)(double, double, double, double, double *, rm_gum_error_detail *), double a, double b, double c, double d) { RECORD(fn(a, b, c, d, numbers, NULL), 2); }
static XLOPER12 *limits3(int32_t (*fn)(double, double, double, double *, rm_gum_error_detail *), double a, double b, double c) { RECORD(fn(a, b, c, numbers, NULL), 2); }
static XLOPER12 *equiv4(int32_t (*fn)(double, double, double, double, double *, rm_gum_error_detail *), double a, double b, double c, double d) { RECORD(fn(a, b, c, d, numbers, NULL), 3); }
static XLOPER12 *equiv5(int32_t (*fn)(double, double, double, double, double, double *, rm_gum_error_detail *), double a, double b, double c, double d, double e) { RECORD(fn(a, b, c, d, e, numbers, NULL), 3); }
/* Rule 0 simple acceptance, 1 guard band, 2 minimum probability; returns decision (0 accept, 1 reject) then probability. */
static XLOPER12 *decide(double a, double b, double c, double d, double e, double f) {
    int32_t decision = 0; CHECK_INT(e, INT32_MAX);
    int32_t code = rm_gum_conformity_decision(a, b, c, d, (int32_t)e, f, &decision, &numbers[1], NULL); numbers[0] = (double)decision; return record(code, 2);
}
static XLOPER12 *grade(double a, double b) {
    int32_t out = 0; CHECK_INT(b, INT32_MAX);
    int32_t code = rm_gum_score_class(a, (int32_t)b, &out, NULL); return scalar(code, (double)out);
}
typedef int32_t (*ConsensusFn)(const double *, size_t, const double *, size_t, double *, rm_gum_error_detail *);
static XLOPER12 *consensus(ConsensusFn fn, XLOPER12 *a, XLOPER12 *b) { READ(a, 0, n); READ(b, 1, k); RECORD(fn(inputs[0], n, inputs[1], k, numbers, NULL), 3); }
static XLOPER12 *equivmean(double c, XLOPER12 *a, XLOPER12 *b) {
    CHECK_INT(c, CAP); READ(a, 0, n); READ(b, 1, k); RECORD(rm_gum_degree_of_equivalence_to_weighted_mean(inputs[0], n, inputs[1], k, (size_t)c, numbers, NULL), 3);
}
static uint64_t word_bits(double a) { uint64_t bits; memcpy(&bits, &a, sizeof bits); return bits; }
static XLOPER12 *word(int32_t (*fn)(uint64_t, double *, rm_gum_error_detail *), double a) { NUMBER(fn(word_bits(a), numbers, NULL)); }
static XLOPER12 *vector(int32_t (*fn)(const double *, size_t, double *, rm_gum_error_detail *), XLOPER12 *a) { READ(a, 0, n); RECORD(fn(inputs[0], n, numbers, NULL), 4); }
static XLOPER12 *summary(int32_t (*fn)(double *, size_t, double, rm_gum_mc_summary_values *, rm_gum_error_detail *), XLOPER12 *a, double b) {
    READ(a, 0, n); rm_gum_mc_summary_values s = {0}; int32_t code = fn(inputs[0], n, b, &s, NULL); memcpy(numbers, &s, sizeof s); return record(code, 6);
}
static XLOPER12 *correlation(int32_t (*fn)(const double *, size_t, size_t, double *, size_t, uint32_t *, rm_gum_error_detail *), XLOPER12 *a, double b) {
    CHECK_INT(b, RM_GUM_MAX_INPUTS); READ(a, 0, n); size_t m = (size_t)b; uint32_t ignored = 0; RECORD(fn(inputs[0], n, m, numbers, m*m, &ignored, NULL), m*m);
}
static XLOPER12 *contributions(int32_t (*fn)(const double *, size_t, const double *, size_t, double *, size_t, double *, rm_gum_error_detail *), XLOPER12 *a, XLOPER12 *b) {
    READ(a, 0, n); READ(b, 1, k); if (n > RM_GUM_MAX_INPUTS) { return failure(RM_GUM_INVALID_INPUT); } RECORD(fn(inputs[0], n, inputs[1], k, numbers+1, n, numbers, NULL), n+1);
}
/* Models: 0 sum, 1 product, 2 sum of squares, matching the numbered fixture ABI. */
typedef struct { unsigned model; size_t width; } Model;
static Model *model_context(void *ctx) { return ctx; }
static void multiply(const double *a, const double *b, double *out, size_t width) {
    static const unsigned s[] = {0,1,0,2,1,0,3,2,1,0}; static const unsigned t[] = {0,0,1,0,1,2,0,1,2,3};
    if (width == 2) { out[0] = a[0]*b[0]; out[1] = a[1]*b[0] + a[0]*b[1]; return; }
    memset(out, 0, width * sizeof *out);
    for (size_t i = 0; i < width; ++i) { for (size_t j = 0; j < width; ++j) { for (size_t k = 0; k < width; ++k) {
        if (s[k] == s[i]+s[j] && t[k] == t[i]+t[j]) { out[k] = out[k] + a[i]*b[j]; }
    } } }
}
static double taylor(const double *x, size_t n, void *ctx, double *out) {
    const Model *m = model_context(ctx); double acc[10] = {0}; acc[0] = m->model == 1 ? 1 : 0;
    for (size_t i = 0; i < n; ++i) { double next[10]; const double *v = x+i*m->width;
        if (m->model == 1) { multiply(acc, v, next, m->width); memcpy(acc, next, m->width*sizeof *acc); }
        else { if (m->model == 2) { multiply(v, v, next, m->width); v = next; } for (size_t k = 0; k < m->width; ++k) { acc[k] = acc[k] + v[k]; } }
    }
    memcpy(out, acc+1, (m->width-1)*sizeof *out); return acc[0];
}
static double model_value(const double *x, size_t n, void *ctx) {
    const Model *m = model_context(ctx); double v = m->model == 1 ? 1 : 0;
    for (size_t i = 0; i < n; ++i) { if (m->model == 1) { v = v*x[i]; } else { v = v + (m->model == 0 ? x[i] : x[i]*x[i]); } } return v;
}
static uint64_t random_word(void *ctx) { uint64_t *state = ctx; *state += UINT64_C(0x9e3779b97f4a7c15); uint64_t z = *state; z = (z^(z>>30))*UINT64_C(0xbf58476d1ce4e5b9); z = (z^(z>>27))*UINT64_C(0x94d049bb133111eb); return z^(z>>31); }
static XLOPER12 *sensitivity(int32_t (*fn)(rm_gum_taylor_fn, void *, const double *, size_t, double *, size_t, double *, rm_gum_error_detail *), double a, XLOPER12 *b) {
    CHECK_INT(a, 2); READ(b, 0, n); if (n > RM_GUM_MAX_INPUTS) { return failure(RM_GUM_INVALID_INPUT); } Model m = {(unsigned)a, 2}; RECORD(fn(taylor, &m, inputs[0], n, numbers+1, n, numbers, NULL), n+1);
}
static XLOPER12 *mixed(int32_t (*fn)(rm_gum_taylor_fn, void *, const double *, size_t, size_t, size_t, double *, rm_gum_error_detail *), double a, XLOPER12 *b, double c, double d) {
    CHECK_INT(a, 2); CHECK_INT(c, CAP); CHECK_INT(d, CAP); READ(b, 0, n); Model m = {(unsigned)a, 10}; RECORD(fn(taylor, &m, inputs[0], n, (size_t)c, (size_t)d, numbers, NULL), 10);
}
static XLOPER12 *second(int32_t (*fn)(rm_gum_taylor_fn, void *, const double *, size_t, const double *, size_t, double *, rm_gum_error_detail *), double a, XLOPER12 *b, XLOPER12 *c) {
    CHECK_INT(a, 2); READ(b, 0, n); READ(c, 1, k); Model m = {(unsigned)a, 10}; NUMBER(fn(taylor, &m, inputs[0], n, inputs[1], k, numbers, NULL));
}
static XLOPER12 *validation(int32_t (*fn)(double, double, double, double, double, uint32_t, double *, rm_gum_error_detail *), double a, double b, double c, double d, double e, double f) { CHECK_INT(f, UINT32_MAX); RECORD(fn(a,b,c,d,e,(uint32_t)f,numbers,NULL),4); }
static XLOPER12 *multi(int32_t (*fn)(const double *, size_t, size_t, double *, size_t, double *, size_t, uint32_t *, rm_gum_error_detail *), XLOPER12 *a, double b) {
    CHECK_INT(b, RM_GUM_MAX_INPUTS); READ(a, 0, n); size_t m = (size_t)b; uint32_t ignored = 0; RECORD(fn(inputs[0],n,m,numbers,m,numbers+m,m*m,&ignored,NULL),m+m*m);
}
static XLOPER12 *region(int32_t (*fn)(const double *, size_t, size_t, const double *, size_t, const double *, size_t, double, double *, size_t, double *, rm_gum_error_detail *), XLOPER12 *a, double b, XLOPER12 *c, XLOPER12 *d, double e) {
    CHECK_INT(b, RM_GUM_MAX_INPUTS); READ(a, 0, n); READ(c, 1, ne); READ(d, 2, nc); size_t m = (size_t)b; size_t nw = m*m+(m == 0 ? 0 : n/m); if (nw > CAP) { return failure(RM_GUM_INVALID_INPUT); } NUMBER(fn(inputs[0],n,m,inputs[1],ne,inputs[2],nc,e,work,nw,numbers,NULL));
}
static XLOPER12 *budget(int32_t (*fn)(rm_gum_taylor_fn, void *, const double *, size_t, const double *, size_t, const double *, size_t, const double *, size_t, double, double *, size_t, double *, rm_gum_error_detail *), double a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, double f) {
    CHECK_INT(a, 2); READ(b, 0, n); READ(c, 1, nu); READ(d, 2, nd); READ(e, 3, nr); if (n > RM_GUM_MAX_INPUTS) { return failure(RM_GUM_INVALID_INPUT); } Model m = {(unsigned)a, 2}; RECORD(fn(taylor,&m,inputs[0],n,inputs[1],nu,inputs[2],nd,inputs[3],nr,f,numbers+5,n,numbers,NULL),n+5);
}
static int distributions(const double *v, size_t n, rm_gum_distribution *d) {
    if (n%4 != 0 || n/4 > RM_GUM_MAX_INPUTS) { return 0; }
    for (size_t i = 0; i < n/4; ++i) { if (!integer(v[i*4], INT32_MAX)) { return 0; } d[i] = (rm_gum_distribution){v[i*4+1],v[i*4+2],v[i*4+3],(int32_t)v[i*4]}; } return 1;
}
static XLOPER12 *draw(int32_t (*fn)(const rm_gum_distribution *, rm_gum_random_fn, void *, double *, rm_gum_error_detail *), XLOPER12 *a, double b) {
    READ(a, 0, n); rm_gum_distribution d[RM_GUM_MAX_INPUTS]; if (n != 4 || !distributions(inputs[0],n,d)) { return failure(RM_GUM_INVALID_INPUT); } uint64_t seed = word_bits(b); NUMBER(fn(d,random_word,&seed,numbers,NULL));
}
static XLOPER12 *mc_run(unsigned mode, double a, XLOPER12 *b, XLOPER12 *c, double seed_value, double p, double count, double digits) {
    CHECK_INT(a,2); CHECK_INT(count,CAP); CHECK_INT(digits,UINT32_MAX); READ(b,0,n); Model m = {(unsigned)a,1}; uint64_t seed = word_bits(seed_value); rm_gum_mc_result r = {0}; int32_t code;
    if (mode == 2) { READ(c,1,nv); if (n > RM_GUM_MAX_INPUTS) { return failure(RM_GUM_INVALID_INPUT); } code = rm_gum_monte_carlo_fixed_correlated(model_value,&m,inputs[0],n,inputs[1],nv,random_word,&seed,p,work,n*n+2*n,trials,(size_t)count,&r.summary,NULL); }
    else { rm_gum_distribution d[RM_GUM_MAX_INPUTS]; if (!distributions(inputs[0],n,d)) { return failure(RM_GUM_INVALID_INPUT); } size_t ni = n/4;
        if (mode == 0) { code = rm_gum_monte_carlo_fixed(model_value,&m,d,ni,random_word,&seed,p,work,ni,trials,(size_t)count,&r.summary,NULL); }
        else { code = rm_gum_monte_carlo_adaptive(model_value,&m,d,ni,random_word,&seed,p,(uint32_t)digits,work,ni,trials,(size_t)count,&r,NULL); }
    }
    memcpy(numbers,&r.summary,sizeof r.summary); numbers[6]=(double)r.trials; numbers[7]=(double)r.batches; numbers[8]=r.numerical_tolerance; return record(code,mode == 1 ? 9 : 6);
}
#define monte(fn, a, b, c, d, e) mc_run(0,a,b,NULL,c,d,e,0)
#define adaptive(fn, a, b, c, d, e, f) mc_run(1,a,b,NULL,c,d,e,f)
#define correlated(fn, a, b, c, d, e, f) mc_run(2,a,b,c,d,e,f,0)

#define DECL_one(fn) (double a)
#define CALL_one(fn) one(rm_gum_##fn, a)
#define DECL_two(fn) (double a, double b)
#define CALL_two(fn) two(rm_gum_##fn, a, b)
#define DECL_three(fn) (double a, double b, double c)
#define CALL_three(fn) three(rm_gum_##fn, a, b, c)
#define DECL_dimension(fn) (double a, double b)
#define CALL_dimension(fn) dimension(rm_gum_##fn, a, b)
#define DECL_word(fn) (double a)
#define CALL_word(fn) word(rm_gum_##fn, a)
#define DECL_vector(fn) (XLOPER12 *a)
#define CALL_vector(fn) vector(rm_gum_##fn, a)
#define DECL_summary(fn) (XLOPER12 *a, double b)
#define CALL_summary(fn) summary(rm_gum_##fn, a, b)
#define DECL_correlation(fn) (XLOPER12 *a, double b)
#define CALL_correlation(fn) correlation(rm_gum_##fn, a, b)
#define DECL_contributions(fn) (XLOPER12 *a, XLOPER12 *b)
#define CALL_contributions(fn) contributions(rm_gum_##fn, a, b)
#define DECL_sensitivity(fn) (double a, XLOPER12 *b)
#define CALL_sensitivity(fn) sensitivity(rm_gum_##fn, a, b)
#define DECL_mixed(fn) (double a, XLOPER12 *b, double c, double d)
#define CALL_mixed(fn) mixed(rm_gum_##fn, a, b, c, d)
#define DECL_second(fn) (double a, XLOPER12 *b, XLOPER12 *c)
#define CALL_second(fn) second(rm_gum_##fn, a, b, c)
#define DECL_validation(fn) (double a, double b, double c, double d, double e, double f)
#define CALL_validation(fn) validation(rm_gum_##fn, a, b, c, d, e, f)
#define DECL_multi(fn) (XLOPER12 *a, double b)
#define CALL_multi(fn) multi(rm_gum_##fn, a, b)
#define DECL_region(fn) (XLOPER12 *a, double b, XLOPER12 *c, XLOPER12 *d, double e)
#define CALL_region(fn) region(rm_gum_##fn, a, b, c, d, e)
#define DECL_budget(fn) (double a, XLOPER12 *b, XLOPER12 *c, XLOPER12 *d, XLOPER12 *e, double f)
#define CALL_budget(fn) budget(rm_gum_##fn, a, b, c, d, e, f)
#define DECL_draw(fn) (XLOPER12 *a, double b)
#define CALL_draw(fn) draw(rm_gum_##fn, a, b)
#define DECL_monte(fn) (double a, XLOPER12 *b, double c, double d, double e)
#define CALL_monte(fn) monte(rm_gum_##fn, a, b, c, d, e)
#define DECL_adaptive(fn) (double a, XLOPER12 *b, double c, double d, double e, double f)
#define CALL_adaptive(fn) adaptive(rm_gum_##fn, a, b, c, d, e, f)
#define DECL_correlated(fn) (double a, XLOPER12 *b, XLOPER12 *c, double d, double e, double f)
#define CALL_correlated(fn) correlated(rm_gum_##fn, a, b, c, d, e, f)
#define DECL_four(fn) (double a, double b, double c, double d)
#define CALL_four(fn) four(rm_gum_##fn, a, b, c, d)
#define DECL_five(fn) (double a, double b, double c, double d, double e)
#define CALL_five(fn) five(rm_gum_##fn, a, b, c, d, e)
#define DECL_seven(fn) (double a, double b, double c, double d, double e, double f, double g)
#define CALL_seven(fn) seven(rm_gum_##fn, a, b, c, d, e, f, g)
#define DECL_limits4(fn) (double a, double b, double c, double d)
#define CALL_limits4(fn) limits4(rm_gum_##fn, a, b, c, d)
#define DECL_limits3(fn) (double a, double b, double c)
#define CALL_limits3(fn) limits3(rm_gum_##fn, a, b, c)
#define DECL_equiv4(fn) (double a, double b, double c, double d)
#define CALL_equiv4(fn) equiv4(rm_gum_##fn, a, b, c, d)
#define DECL_equiv5(fn) (double a, double b, double c, double d, double e)
#define CALL_equiv5(fn) equiv5(rm_gum_##fn, a, b, c, d, e)
#define DECL_decide(fn) (double a, double b, double c, double d, double e, double f)
#define CALL_decide(fn) decide(a, b, c, d, e, f)
#define DECL_grade(fn) (double a, double b)
#define CALL_grade(fn) grade(a, b)
#define DECL_consensus(fn) (XLOPER12 *a, XLOPER12 *b)
#define CALL_consensus(fn) consensus(rm_gum_##fn, a, b)
#define DECL_equivmean(fn) (double c, XLOPER12 *a, XLOPER12 *b)
#define CALL_equivmean(fn) equivmean(c, a, b)
#define UDF(fn, id, shape, help) \
    __declspec(dllexport) XLOPER12 *WINAPI xll_##fn DECL_##shape(fn); \
    XLOPER12 *WINAPI xll_##fn DECL_##shape(fn) { return CALL_##shape(fn); }
#include "udf_list.h"
#undef UDF
static void text(XLOPER12 *value, XCHAR *buffer, const char *ascii) {
    size_t len = strlen(ascii);
    if (len > 255) { len = 255; }
    for (size_t i = 0; i < len; ++i) { buffer[i + 1] = (unsigned char)ascii[i]; }
    buffer[0] = (XCHAR)len; value->xltype = xltypeStr; value->val.str = buffer;
}
static int registration(XLOPER12 *module, const char *proc, const char *types, const char *name, const char *help) {
    const char *strings[] = {proc, types, name, "", "", "ricemath gum", "", "", help};
    XLOPER12 values[9] = {0}; XLOPER12 answer = {0}; XCHAR buffers[9][256]; XLOPER12 *args[10];
    args[0] = module;
    for (size_t i = 0; i < 9; ++i) {
        if (i == 4) { values[i].xltype = xltypeNum; values[i].val.num = 1; }
        else { text(&values[i], buffers[i], strings[i]); } args[i + 1] = &values[i]; }
    return excel(xlfRegister, &answer, 10, args) == xlretSuccess && answer.xltype == xltypeNum;
}
__declspec(dllexport) int WINAPI xlAutoOpen(void);
int WINAPI xlAutoOpen(void) {
    FARPROC callback = GetProcAddress(GetModuleHandleW(NULL), "MdCallBack12");
    if (callback == NULL) { return 0; } memcpy((void *)&excel, (const void *)&callback, sizeof excel);
    XLOPER12 module = {0};
    if (excel(xlGetName, &module, 0, NULL) != xlretSuccess) { return 0; }
    int ok = 1;
#define UDF(fn, id, shape, help) {"xll_" #fn, TYPE_##shape, "GUM." #id, help},
    static const struct { const char *proc, *types, *name, *help; } registrations[] = {
#include "udf_list.h"
    };
#undef UDF
    for (size_t i=0; i<sizeof registrations/sizeof registrations[0]; ++i) { if (!registration(&module,registrations[i].proc,registrations[i].types,registrations[i].name,registrations[i].help)) { ok=0; } }
    XLOPER12 *release[] = {&module}; excel(xlFree, NULL, 1, release); return ok;
}
__declspec(dllexport) int WINAPI xlAutoClose(void);
int WINAPI xlAutoClose(void) { return 1; }
__declspec(dllexport) XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action);
XLOPER12 *WINAPI xlAddInManagerInfo12(const XLOPER12 *action) {
    static _Thread_local XCHAR name[256];
    if (action == NULL || action->xltype != xltypeNum || action->val.num != 1) { return failure(RM_GUM_UNKNOWN_ERROR); }
    text(&result, name, "ricemath gum"); return &result;
}
