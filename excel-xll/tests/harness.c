/* Given a loaded XLL, verify registration and compare every UDF with the C ABI. */
#include "xll_abi.h"
#include "ricemath_gum.h"
#include <stdint.h>
#include <stddef.h>
#include <windows.h>
#include <stdio.h>
#include <string.h>

#define UDF(fn, id, shape, help) {"xll_" #fn, "GUM." #id, TYPE_##shape},
static const struct { const char *proc, *name, *type; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned seen[sizeof rows / sizeof rows[0]], failures;
static int frees;
static void check(int ok) { if (!ok) { ++failures; } }
static int equals(const XLOPER12 *value, const char *text) {
    size_t len = strlen(text);
    if (value->xltype != xltypeStr || value->val.str == NULL || value->val.str[0] != len) { return 0; }
    for (size_t i = 0; i < len; ++i) { if (value->val.str[i + 1] != (unsigned char)text[i]) { return 0; } }
    return 1;
}
__declspec(dllexport) int WINAPI MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args);
int WINAPI MdCallBack12(int fn, XLOPER12 *out, int count, XLOPER12 **args) {
    static XCHAR name[] = {4, 't', 'e', 's', 't'};
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = name; return xlretSuccess; }
    if (fn == xlFree) { ++frees; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count < 10) { check(0); return 1; }
    unsigned matches = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (equals(args[1], rows[i].proc)) {
            ++seen[i]; ++matches;
            check(equals(args[2], rows[i].type) && equals(args[3], rows[i].name));
            check(equals(args[6], "ricemath gum"));
        }
    }
    check(matches == 1); out->xltype = xltypeNum; out->val.num = 1; return xlretSuccess;
}
typedef XLOPER12 *(WINAPI *Pair)(XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Triple)(XLOPER12 *, XLOPER12 *, XLOPER12 *);
typedef XLOPER12 *(WINAPI *Matrix)(XLOPER12 *, double, XLOPER12 *);
static XLOPER12 *invoke(HMODULE dll, size_t row, XLOPER12 *a, XLOPER12 *b, XLOPER12 *v, double m) {
    FARPROC proc = GetProcAddress(dll, rows[row].proc);
    if (proc == NULL) { check(0); return NULL; }
    if (row == 1) { Triple call; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(a, b, v); }
    if (row == 3) { Matrix call; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(a, m, v); }
    Pair call; memcpy((void *)&call, (const void *)&proc, sizeof call); return call(a, row == 0 ? b : v);
}
static void exercise(HMODULE dll) {
    XLOPER12 cells[4] = {{.val.num = 1, .xltype = xltypeNum}, {.val.num = 0, .xltype = xltypeNum},
                         {.val.num = 0, .xltype = xltypeNum}, {.val.num = 1, .xltype = xltypeNum}};
    XLOPER12 a = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 b = {.val.array = {cells, 1, 2}, .xltype = xltypeMulti};
    XLOPER12 v = {.val.array = {cells, 2, 2}, .xltype = xltypeMulti};
    const double c[] = {1, 0}; const double u[] = {1, 0}; const double cov[] = {1, 0, 0, 1};
    double expected[4] = {0}; uint32_t ignored = 0;
    check(rm_gum_combined_standard_uncertainty(c, 2, u, 2, &expected[0], NULL) == 0);
    check(rm_gum_combined_standard_uncertainty_correlated(c, 2, u, 2, cov, 4, &expected[1], NULL) == 0);
    check(rm_gum_combined_standard_uncertainty_covariance(c, 2, cov, 4, &expected[2], NULL) == 0);
    check(rm_gum_output_covariance(c, 2, 1, cov, 4, &expected[3], 1, &ignored, NULL) == 0);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        XLOPER12 *result = invoke(dll, i, &a, &b, &v, 1);
        check(result != NULL && result->xltype == (i == 3 ? xltypeMulti : xltypeNum));
        if (result != NULL) {
            const double *number = i == 3 ? &result->val.array.lparray[0].val.num : &result->val.num;
            uint64_t actual_bits; uint64_t expected_bits;
            memcpy(&actual_bits, number, sizeof actual_bits); memcpy(&expected_bits, &expected[i], sizeof expected_bits);
            check(actual_bits == expected_bits);
        }
        a.val.array.rows = 0; result = invoke(dll, i, &a, &b, &v, 1);
        check(result != NULL && result->xltype == xltypeErr && result->val.err == xlerrNum);
        a.val.array.rows = 1;
    }
}
int main(int argc, char **argv) {
    if (argc < 2) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    FARPROC proc = GetProcAddress(dll, "xlAutoOpen"); int (WINAPI *open_addin)(void);
    if (proc == NULL) { return 1; } memcpy((void *)&open_addin, (const void *)&proc, sizeof open_addin);
    check(open_addin() == 1);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(seen[i] == 1); }
    exercise(dll); check(frees > 0); check(FreeLibrary(dll) != 0);
    printf("XLL: %u registrations, four UDFs, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
