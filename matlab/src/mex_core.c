/* Scalar gateway; generated adapters contain no numerical formulas. */
#include <mex.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_gum.h"
typedef int32_t (*adapter)(const mxArray *const *, mwIndex, int, void *, rm_gum_error_detail *);
typedef struct { const char *name; int nargs; adapter call; } binding;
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
static mxArray *evaluate(const binding *b, const mxArray *const *a) {
    const int single = precision(b->nargs, a);
    mxArray *out = mxCreateNumericArray(mxGetNumberOfDimensions(a[0]), mxGetDimensions(a[0]),
                                      single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (mwIndex i = 0; (size_t)i < mxGetNumberOfElements(a[0]); ++i) {
        rm_gum_error_detail detail = {0};
        void *slot = single ? (void *)((float *)mxGetData(out) + i) :
                              (void *)((double *)mxGetData(out) + i);
        const int32_t status = b->call(a, i, single, slot, &detail);
        if (status != 0) {
            char id[80];
            (void)snprintf(id, sizeof(id), "ricemath:gum:%s", rm_gum_error_kind_name(status));
            mxDestroyArray(out);
            mexErrMsgIdAndTxt(id, "%s: %s", detail.field, detail.reason);
        }
    }
    return out;
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) { invalid("Expected function name"); }
    if (strcmp(name, "version") == 0 || strcmp(name, "functions") == 0) {
        if (nrhs != 1) { invalid("Command takes no arguments"); }
        plhs[0] = strcmp(name, "version") == 0 ? mxCreateString(rm_gum_version()) : functions();
    } else {
        const binding *b = lookup(name);
        if (b == NULL) { invalid("Unknown function"); return; }
        if (nrhs - 1 != b->nargs) { invalid("Incorrect argument count"); }
        plhs[0] = evaluate(b, prhs + 1);
    }
}
