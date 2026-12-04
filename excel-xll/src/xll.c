#include <corecrt.h>
#include <stddef.h>
#include "xll_abi.h"
#include "ricemath_gum.h"
#include <stdint.h>
#include <minwindef.h>
#include <libloaderapi.h>
#include <math.h>
#include <string.h>
#define CAP ((size_t)RM_GUM_MAX_INPUTS * RM_GUM_MAX_INPUTS)
static Excel12vFn excel;
static _Thread_local XLOPER12 result, output[CAP];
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
    XLOPER12 multi = {0}; XLOPER12 type = {.val.w = xltypeMulti, .xltype = xltypeInt};
    XLOPER12 *args[] = {input, &type}; int ok = 0;
    if (excel == NULL || input == NULL || excel(xlCoerce, &multi, 2, args) != xlretSuccess) { return 0; }
    if ((multi.xltype & 0xfffU) == xltypeMulti && multi.val.array.rows > 0 &&
        multi.val.array.columns > 0 && multi.val.array.lparray != NULL) {
        size_t count = (size_t)multi.val.array.rows * (size_t)multi.val.array.columns;
        if (count <= CAP) {
            ok = 1; *len = count;
            for (size_t i = 0; i < count; ++i) {
                const XLOPER12 *cell = &multi.val.array.lparray[i];
                if (cell->xltype == xltypeNum) { values[i] = cell->val.num; }
                else if (cell->xltype == xltypeInt) { values[i] = cell->val.w; }
                else { ok = 0; break; }
            }
        }
    }
    XLOPER12 *release[] = {&multi}; excel(xlFree, NULL, 1, release); return ok;
}
typedef int32_t (*PairFn)(const double *, size_t, const double *, size_t, double *, rm_gum_error_detail *);
typedef int32_t (*TripleFn)(const double *, size_t, const double *, size_t, const double *, size_t, double *, rm_gum_error_detail *);
static XLOPER12 *pair(PairFn fn, XLOPER12 *a, XLOPER12 *b) {
    double x[CAP]; double y[CAP]; double value = 0; size_t nx = 0; size_t ny = 0;
    if (!slice(a, x, &nx) || !slice(b, y, &ny)) { return failure(RM_GUM_INVALID_INPUT); }
    int32_t code = fn(x, nx, y, ny, &value, NULL); return scalar(code, value);
}
static XLOPER12 *triple(TripleFn fn, XLOPER12 *a, XLOPER12 *b, XLOPER12 *c) {
    double x[CAP]; double y[CAP]; double z[CAP]; double value = 0; size_t nx = 0; size_t ny = 0; size_t nz = 0;
    if (!slice(a, x, &nx) || !slice(b, y, &ny) || !slice(c, z, &nz)) { return failure(RM_GUM_INVALID_INPUT); }
    int32_t code = fn(x, nx, y, ny, z, nz, &value, NULL); return scalar(code, value);
}
static XLOPER12 *matrix(XLOPER12 *a, double m, XLOPER12 *b) {
    double x[CAP]; double y[CAP]; double values[CAP]; size_t nx = 0; size_t ny = 0; uint32_t ignored = 0;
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
#define UDF(fn, id, shape, help) ok = registration(&module, "xll_" #fn, TYPE_##shape, "GUM." #id, help) && ok;
#include "udf_list.h"
#undef UDF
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
