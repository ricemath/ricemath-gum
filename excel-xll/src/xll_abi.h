/* Own declarations for the 64-bit Windows Excel C ABI; no SDK header required. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H
#include <windows.h> // IWYU pragma: export
#include <stddef.h>
#include <stdint.h>
#ifndef _WIN64
#error This XLL supports 64-bit Windows only.
#endif
typedef uint16_t XCHAR;
typedef struct XLOPER12 {
    union {
        double num;
        XCHAR *str;
        int32_t err;
        int32_t w;
        struct { struct XLOPER12 *lparray; int32_t rows, columns; } array;
        unsigned char padding[24];
    } val;
    uint32_t xltype;
} XLOPER12;
/* The reference/flow alternatives occupy 24 bytes; the 4-byte tag follows.
 * Eight-byte union alignment rounds 24 + 4 up to 32 on Windows x64. */
_Static_assert(sizeof(XCHAR) == 2, "UTF-16 code unit");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "Excel tag offset");
_Static_assert(sizeof(XLOPER12) == 32, "Excel x64 operand size");
enum { xltypeNum = 1, xltypeStr = 2, xltypeErr = 16, xltypeMulti = 64,
       xltypeInt = 2048, xlerrValue = 15, xlerrNum = 36, xlretSuccess = 0,
       xlSpecial = 0x4000, xlFree = xlSpecial, xlGetName = xlSpecial | 9,
       xlCoerce = 2, xlfRegister = 149 };
typedef int (WINAPI *Excel12vFn)(int, XLOPER12 *, int, XLOPER12 **);
#define TYPE_pair "QQQ$"
#define TYPE_triple "QQQQ$"
#define TYPE_matrix "QQBQ$"
#endif
