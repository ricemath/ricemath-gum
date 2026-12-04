/* Given a loaded XLL, verify registration and compare every UDF with the C ABI. */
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
#include <winnt.h>
#include <stringapiset.h>
#include <winnls.h>
#include <errhandlingapi.h>
#include <stdio.h>
#include <string.h>

#define UDF(fn, id, shape, help) {"xll_" #fn, "GUM." #id, TYPE_##shape, help},
static const struct { const char *proc, *name, *type, *help; } rows[] = {
#include "udf_list.h"
};
#undef UDF
static unsigned seen[sizeof rows / sizeof rows[0]], failures;
static int frees, coerce_failure;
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
    if (fn == xlCoerce && count == 2) { check(args[1]->val.w == xltypeMulti);
        if (coerce_failure) { return 1; } *out = *args[0]; return xlretSuccess; }
    if (fn != xlfRegister || count < 10) { check(0); return 1; }
    unsigned matches = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        if (equals(args[1], rows[i].proc)) {
            ++seen[i]; ++matches;
            check(equals(args[2], rows[i].type) && equals(args[3], rows[i].name));
            check(equals(args[6], "ricemath gum") && equals(args[9], rows[i].help));
            check(args[5]->xltype == xltypeNum && args[5]->val.num == 1);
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
static void same_bits(double actual, double expected) {
    uint64_t a; uint64_t b; memcpy(&a, &actual, sizeof a); memcpy(&b, &expected, sizeof b); check(a == b);
}
static void numeric_error(const XLOPER12 *value) {
    check(value != NULL && value->xltype == xltypeErr && value->val.err == xlerrNum);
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
    for (size_t i = 0; i < 4; ++i) {
        XLOPER12 *result = invoke(dll, i, &a, &b, &v, 1);
        check(result != NULL && result->xltype == (i == 3 ? xltypeMulti : xltypeNum));
        if (result != NULL && result->xltype == (i == 3 ? xltypeMulti : xltypeNum)) {
            const double *number = i == 3 ? &result->val.array.lparray[0].val.num : &result->val.num;
            same_bits(*number, expected[i]);
        }
        a.val.array.rows = 0; result = invoke(dll, i, &a, &b, &v, 1);
        numeric_error(result);
        a.val.array.rows = 1;
    }
}
static void edges(HMODULE dll) {
    const double c[] = {1, 2, 3, 4}; const double v[] = {4, 1, 1, 9}; double expected[4]; uint32_t ignored = 0;
    XLOPER12 cs[4]; XLOPER12 vs[4];
    for (size_t i = 0; i < 4; ++i) { cs[i].xltype = xltypeNum; cs[i].val.num = c[i]; vs[i].xltype = xltypeNum; vs[i].val.num = v[i]; }
    XLOPER12 a = {.val.array = {cs, 2, 2}, .xltype = xltypeMulti};
    XLOPER12 b = {.val.array = {vs, 2, 2}, .xltype = xltypeMulti};
    check(rm_gum_output_covariance(c, 4, 2, v, 4, expected, 4, &ignored, NULL) == 0);
    const XLOPER12 *answer = invoke(dll, 3, &a, &b, &b, 2);
    if (answer != NULL && answer->xltype == xltypeMulti && answer->val.array.rows == 2 && answer->val.array.columns == 2) {
        for (size_t i = 0; i < 4; ++i) { same_bits(answer->val.array.lparray[i].val.num, expected[i]); }
    } else { check(0); }
    numeric_error(invoke(dll, 3, &a, &b, &b, 0)); numeric_error(invoke(dll, 3, &a, &b, &b, 1.5));
    numeric_error(invoke(dll, 3, &a, &b, &b, 65));
    a.val.array.rows = 2147483647; numeric_error(invoke(dll, 0, &a, &b, &b, 1)); a.val.array.rows = 2;
    coerce_failure = 1; numeric_error(invoke(dll, 0, &a, &b, &b, 1)); coerce_failure = 0;
    XLOPER12 bad = {.xltype = xltypeErr}; XLOPER12 bad_range = {.val.array = {&bad, 1, 1}, .xltype = xltypeMulti};
    numeric_error(invoke(dll, 0, &bad_range, &b, &b, 1));
    a.val.array.lparray = NULL; numeric_error(invoke(dll, 0, &a, &b, &b, 1));
}
#include "replay.c" // NOLINT(bugprone-suspicious-include): Replay shares the harness callback and checks in this translation unit.
#include "docs.c" // NOLINT(bugprone-suspicious-include): Docs check shares the harness registration table in this translation unit.
static double budget_sum(const double *x, size_t n, void *ctx, double *out) {
    (void)ctx; double value=0; double derivative=0; for (size_t i=0; i<n; ++i) { value += x[2*i]; derivative += x[2*i+1]; } *out=derivative; return value;
}
static void budget_check(HMODULE dll) {
    const double x[]={2}; const double u[]={0.3}; const double nu[]={8}; double c[1]; double expected[6];
    check(rm_gum_uncertainty_budget(budget_sum,NULL,x,1,u,1,nu,1,x,0,0.9,c,1,expected,NULL) == 0); expected[5]=c[0];
    XLOPER12 cells[3]={{.val.num=2,.xltype=xltypeNum},{.val.num=0.3,.xltype=xltypeNum},{.val.num=8,.xltype=xltypeNum}};
    XLOPER12 q[4]={0}; for (size_t i=0; i<4; ++i) { q[i].xltype=xltypeMulti; q[i].val.array.lparray=&cells[i%3]; q[i].val.array.rows=i==3 ? 0 : 1; q[i].val.array.columns=1; }
    FARPROC proc=GetProcAddress(dll,"xll_uncertainty_budget"); if (proc == NULL) { check(0); return; } double b[]={0,0.9}; const XLOPER12 *got=replay_budget(proc,b,q); check(got->xltype==xltypeMulti && got->val.array.columns==6);
    if (got->xltype==xltypeMulti && got->val.array.columns==6) { for (size_t i=0; i<6; ++i) { same_bits(got->val.array.lparray[i].val.num,expected[i]); } }
    b[0]=0.5; numeric_error(replay_budget(proc,b,q)); size_t n=1; check(hex_values("-",expected,6,&n) && n==0);
}
int main(int argc, char **argv) {
    if (argc < 3) { return 1; }
    WCHAR path[1024];
    if (MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, 1024) == 0) { return 1; }
    HMODULE dll = LoadLibraryW(path);
    if (dll == NULL) { fprintf(stderr, "LoadLibrary failed: %lu\n", GetLastError()); return 1; }
    FARPROC proc = GetProcAddress(dll, "xlAutoOpen"); int (WINAPI *open_addin)(void);
    if (proc == NULL) { return 1; } memcpy((void *)&open_addin, (const void *)&proc, sizeof open_addin);
    check(open_addin() == 1);
    failures += docs_check(dll);
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) { check(seen[i] == 1); }
    exercise(dll); edges(dll); check(frees > 0); failures += header_coverage(dll); budget_check(dll); failures += replay(dll, argv[2]);
    proc = GetProcAddress(dll, "xlAddInManagerInfo12"); XLOPER12 *(WINAPI *info)(const XLOPER12 *);
    check(proc != NULL);
    if (proc != NULL) {
        memcpy((void *)&info, (const void *)&proc, sizeof info);
        XLOPER12 action = {.val.num = 1, .xltype = xltypeNum};
        check(equals(info(&action), "ricemath gum"));
        const XLOPER12 *error = info(NULL); check(error->xltype == xltypeErr && error->val.err == xlerrValue);
    }
    proc = GetProcAddress(dll, "xlAutoClose"); check(proc != NULL);
    if (proc != NULL) { memcpy((void *)&open_addin, (const void *)&proc, sizeof open_addin); check(open_addin() == 1); }
    check(FreeLibrary(dll) != 0);
    printf("XLL: %u registrations, all UDFs, %u failures\n", (unsigned)(sizeof rows / sizeof rows[0]), failures);
    return failures == 0 ? 0 : 1;
}
