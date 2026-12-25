/* Checked gateway; generated adapters contain no numerical formulas. */
#include <mex.h>
#include <stdint.h>
#include <string.h>
#include "ricemath_gum.h"
typedef int32_t (*adapter)(const mxArray *const *, mwIndex, int, void *, rm_gum_error_detail *);
typedef struct { const char *name; int nargs; adapter call; mxArray *(*vector)(const mxArray *const *, int, rm_gum_error_detail *); } binding;
static void invalid(const char *message) {
    mexErrMsgIdAndTxt("ricemath:gum:invalid_input", "%s", message);
}
static double number(const mxArray *a, mwIndex i) {
    if (mxIsSingle(a)) { return (double)((const float *)mxGetData(a))[i]; }
    if (!mxIsDouble(a)) { invalid("Expected double or single"); }
    return ((const double *)mxGetData(a))[i];
}
static uint64_t word(const mxArray *a, mwIndex i) {
    if (!mxIsUint64(a)) { invalid("bits must be uint64"); }
    return ((const uint64_t *)mxGetData(a))[i];
}
static uint32_t count(const mxArray *a, mwIndex i) {
    const double x = number(a, i);
    if (!(x >= 0.0 && x <= (double)UINT32_MAX)) { invalid("Expected uint32 range"); }
    if ((double)(uint32_t)x != x) { invalid("Expected integer"); }
    return (uint32_t)x;
}
static int32_t integer(const mxArray *a, mwIndex i) {
    const double x = number(a, i);
    if (!(x >= -2147483648.0 && x <= 2147483647.0)) { invalid("Expected int32 range"); }
    if ((double)(int32_t)x != x) { invalid("Expected integer"); }
    return (int32_t)x;
}
static void scalar(const mxArray *a) {
    if (mxIsComplex(a) || mxIsSparse(a) || mxGetNumberOfElements(a) != 1) { invalid("Expected scalar"); }
}
static size_t vector_length(const mxArray *a, size_t stride) {
    if (mxIsComplex(a) || mxIsSparse(a) || !(mxIsDouble(a) || mxIsSingle(a)) ||
        mxGetNumberOfDimensions(a) != 2 ||
        (stride == 1 ? (mxGetM(a) > 1 && mxGetN(a) > 1) : mxGetM(a) != stride)) {
        invalid("Expected real vector, or 4-by-n distributions [a;b;c;kind]");
    }
    return mxGetNumberOfElements(a) / stride;
}
static mxArray *numeric(size_t n, int single) {
    return mxCreateNumericMatrix((mwSize)n, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
}
static mxArray *copy_vector(const mxArray *a, int single) {
    size_t n = vector_length(a, 1);
    mxArray *b = numeric(n > 0 ? n : 1, single);
    for (mwIndex i = 0; (size_t)i < n; ++i) {
        if (single) { ((float *)mxGetData(b))[i] = (float)number(a, i); }
        else { ((double *)mxGetData(b))[i] = number(a, i); }
    }
    mxSetM(b, (mwSize)n);
    return b;
}
static mxArray *error_record(const rm_gum_error_detail *d) {
    const char *fields[] = {"status", "kind_name", "field", "reason", "set", "position"};
    mxArray *out = mxCreateStructMatrix(1, 1, 6, fields);
    mxSetField(out, 0, "status", mxCreateDoubleScalar((double)d->code));
    mxSetField(out, 0, "kind_name", mxCreateString(rm_gum_error_kind_name(d->code)));
    mxSetField(out, 0, "field", mxCreateString(d->field));
    mxSetField(out, 0, "reason", mxCreateString(d->reason));
    mxSetField(out, 0, "set", mxCreateDoubleScalar((double)d->set));
    mxSetField(out, 0, "position", d->code > 255 ? mxCreateDoubleScalar((double)((d->code >> 8) - 1)) :
                                               mxCreateDoubleMatrix(0, 0, mxREAL));
    const char *names[] = {"expected", "found", "index", "expected_value", "found_value"};
    const uint64_t integers[] = {d->expected, d->found, d->index};
    const double values[] = {d->expected_value, d->found_value};
    for (unsigned int k = 0; k < 5; ++k) {
        if ((d->set & (1U << k)) != 0) {
            mxArray *value = k < 3 ? mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL) :
                                    mxCreateDoubleScalar(values[k - 3]);
            if (k < 3) { *((uint64_t *)mxGetData(value)) = integers[k]; }
            (void)mxAddField(out, names[k]);
            mxSetField(out, 0, names[k], value);
        }
    }
    return out;
}
typedef struct { const mxArray *fn; size_t stride; int failed; uint64_t state; } callback;
static callback make_callback(const mxArray *fn, size_t stride) {
    callback ctx = {fn, stride, 0, 0};
    if (mxIsUint64(fn)) { scalar(fn); ctx.state = word(fn, 0); }
    return ctx;
}
static mxArray *invoke(callback *ctx, mxArray *input) {
    mxArray *args[2] = {mxDuplicateArray(ctx->fn), input};
    mxArray *result = NULL;
    mxArray *caught = mexCallMATLABWithTrap(1, &result, input == NULL ? 1 : 2, args, "feval");
    mxDestroyArray(args[0]);
    if (input != NULL) { mxDestroyArray(input); }
    if (caught != NULL) { mxDestroyArray(caught); ctx->failed = 1; }
    return result;
}
static uint64_t rng(void *data) {
    callback *ctx = data;
    if (ctx->failed) { return 0; }
    if (mxIsUint64(ctx->fn)) {
        ctx->state += UINT64_C(0x9e3779b97f4a7c15);
        uint64_t z = ctx->state;
        z = (z ^ (z >> 30)) * UINT64_C(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)) * UINT64_C(0x94d049bb133111eb);
        return z ^ (z >> 31);
    }
    mxArray *result = invoke(ctx, NULL);
    uint64_t bits = 0;
    if (result != NULL && mxIsUint64(result) && mxGetNumberOfElements(result) == 1) {
        bits = ((const uint64_t *)mxGetData(result))[0];
    } else { ctx->failed = 1; }
    if (result != NULL) { mxDestroyArray(result); }
    return bits;
}
#define CALLBACKS(SUFFIX, REAL, CLASS) \
static REAL taylor##SUFFIX(const REAL *x, size_t n, void *data, REAL (*out)) { \
    callback *ctx = data; \
    if (ctx->failed) { return (REAL)mxGetNaN(); } \
    mxArray *input = mxCreateNumericMatrix((mwSize)ctx->stride, (mwSize)n, CLASS, mxREAL); \
    if (n > 0) { memcpy(mxGetData(input), x, n * ctx->stride * sizeof(REAL)); } \
    mxArray *result = invoke(ctx, input); \
    REAL value = (REAL)mxGetNaN(); \
    if (result != NULL && !mxIsComplex(result) && !mxIsSparse(result) && \
        (mxIsDouble(result) || mxIsSingle(result)) && \
        mxGetNumberOfElements(result) == ctx->stride) { \
        value = (REAL)number(result, 0); \
        for (size_t k = 1; k < ctx->stride; ++k) { out[k - 1] = (REAL)number(result, (mwIndex)k); } \
    } else { ctx->failed = 1; } \
    if (result != NULL) { mxDestroyArray(result); } \
    return value; \
} \
static REAL model##SUFFIX(const REAL *x, size_t n, void *data) { \
    callback *ctx = data; ctx->stride = 1; \
    if (mxIsUint64(ctx->fn)) { \
        REAL value = ctx->state == 1 ? (REAL)1 : (REAL)0; \
        for (size_t k = 0; k < n; ++k) { \
            if (ctx->state == 1) { value = (REAL)(value * x[k]); } \
            else { REAL term = ctx->state == 2 ? (REAL)(x[k] * x[k]) : x[k]; value = (REAL)(value + term); } \
        } \
        return value; \
    } \
    return taylor##SUFFIX(x, n, data, NULL); \
} \
static rm_gum_distribution##SUFFIX *distributions##SUFFIX(const mxArray *a, size_t n) { \
    rm_gum_distribution##SUFFIX *d = mxCalloc(n > 0 ? n : 1, sizeof(*d)); \
    for (size_t k = 0; k < n; ++k) { \
        d[k].a = (REAL)number(a, (mwIndex)(4*k)); \
        d[k].b = (REAL)number(a, (mwIndex)(4*k+1)); \
        d[k].c = (REAL)number(a, (mwIndex)(4*k+2)); \
        uint32_t tag = count(a, (mwIndex)(4*k+3)); \
        if (tag > 4) { invalid("Unknown distribution kind"); } \
        d[k].kind = (int32_t)tag; \
    } \
    return d; \
}
CALLBACKS(, double, mxDOUBLE_CLASS)
CALLBACKS(_f32, float, mxSINGLE_CLASS)
#include "ricemath_gum_mex_table.h"
static size_t binding_count(void) { return sizeof(bindings) / sizeof(bindings[0]); }
static mxArray *functions(void) {
    mxArray *out = mxCreateCellMatrix((mwSize)(binding_count() + 1U), 1);
    for (size_t i = 0; i < binding_count(); ++i) {
        mxSetCell(out, (mwIndex)i, mxCreateString(bindings[i].name));
    }
    mxSetCell(out, (mwIndex)binding_count(), mxCreateString("version"));
    return out;
}
static const binding *lookup(const char *name) {
    for (size_t i = 0; i < binding_count(); ++i) {
        if (strcmp(name, bindings[i].name) == 0) { return &bindings[i]; }
    }
    return NULL;
}
static int precision(int n, const mxArray *const *a) {
    int single = 0;
    for (int i = 0; i < n; ++i) {
        if (mxIsComplex(a[i]) || mxIsSparse(a[i]) ||
            !(mxIsDouble(a[i]) || mxIsSingle(a[i]) || mxIsUint64(a[i]))) {
            invalid("Expected full real numeric arrays");
        }
        if (mxIsSingle(a[i])) { single = 1; }
        if (mxGetNumberOfDimensions(a[i]) != mxGetNumberOfDimensions(a[0]) ||
            memcmp(mxGetDimensions(a[i]), mxGetDimensions(a[0]),
                   (size_t)mxGetNumberOfDimensions(a[0]) * sizeof(mwSize)) != 0) {
            invalid("Inputs must have the same broadcast shape");
        }
    }
    return single;
}
static mxArray *evaluate(const binding *b, const mxArray *const *a, rm_gum_error_detail *detail, int force_single) {
    const int single = precision(b->nargs, a) || force_single;
    mxArray *out = mxCreateNumericArray(mxGetNumberOfDimensions(a[0]), mxGetDimensions(a[0]),
                                      single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (mwIndex i = 0; (size_t)i < mxGetNumberOfElements(a[0]); ++i) {
        void *slot = single ? (void *)((float *)mxGetData(out) + i) :
                              (void *)((double *)mxGetData(out) + i);
        const int32_t status = b->call(a, i, single, slot, detail);
        if (status != 0) {
            detail->code = status;
            mxDestroyArray(out);
            return mxCreateDoubleMatrix(0, 0, mxREAL);
        }
    }
    return out;
}
static mxArray *dispatch(const binding *b, const mxArray *const *a, rm_gum_error_detail *detail, int force_single) {
    if (b->vector == NULL) { return evaluate(b, a, detail, force_single); }
    int single = force_single;
    for (int k = 0; k < b->nargs; ++k) { if (mxIsSingle(a[k])) { single = 1; } }
    return b->vector(a, single, detail);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 2 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected function name"); }
    const size_t length = strlen(name);
    const int force_single = length > 4 && strcmp(name + length - 4, "_f32") == 0;
    if (force_single) { name[length - 4] = '\0'; }
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { invalid("Command takes no arguments"); }
        plhs[0] = strcmp(name, "version") == 0 ? mxCreateString(rm_gum_version()) : functions();
        if (nlhs > 1) { plhs[1] = mxCreateDoubleMatrix(0, 0, mxREAL); }
        return;
    }
    const binding *b = lookup(name);
    if (b == NULL) { invalid("Unknown function"); return; }
    if (nrhs - 1 != b->nargs) { invalid("Incorrect argument count"); }
    rm_gum_error_detail detail = {0};
    plhs[0] = dispatch(b, prhs + 1, &detail, force_single);
    if (detail.code != 0) {
        mxDestroyArray(plhs[0]);
        plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
    }
    if (nlhs > 1) { plhs[1] = detail.code == 0 ? mxCreateDoubleMatrix(0, 0, mxREAL) : error_record(&detail); }
}
