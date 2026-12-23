/* Own declarations of the parts of the Excel C API that this XLL uses.
 * Source: the public Excel C API reference (interface facts only, see PROVENANCE.md).
 * This file is own text. No file of the Excel SDK is used or copied.
 * 64-bit Windows only: the layout and the size checks below are those of the 64-bit XLOPER12. */
#ifndef RICEMATH_XLL_ABI_H
#define RICEMATH_XLL_ABI_H

#include <stddef.h>
#include <stdint.h>

#ifndef _WIN64
#error "excel-xll/src/xll_abi.h: 64-bit Windows only"
#endif

typedef wchar_t XCHAR;

struct xloper12;

typedef struct {
    struct xloper12 *lparray;
    int32_t rows;
    int32_t columns;
} xll_array12;

/* The union of the XLOPER12 values has 24 bytes: the widest member is the flow member
 * (an 8-byte sheet id, two 4-byte ints and a byte, padded to 24 bytes). */
typedef struct xloper12 {
    union {
        double num;
        XCHAR *str;
        int32_t xbool;
        int32_t err;
        int32_t w;
        xll_array12 array;
        unsigned char pad[24];
    } val;
    uint32_t xltype;
} XLOPER12;

/* Derivation: val is 24 bytes at offset 0, xltype is a 4-byte int at offset 24,
 * the size 28 rounds up to 32 because the union has 8-byte alignment. */
_Static_assert(sizeof(XLOPER12) == 32, "XLOPER12 must have 32 bytes on 64-bit Windows");
_Static_assert(offsetof(XLOPER12, xltype) == 24, "xltype must be at offset 24");
_Static_assert(offsetof(XLOPER12, val) == 0, "val must be at offset 0");

enum {
    xltypeNum = 0x0001,
    xltypeStr = 0x0002,
    xltypeBool = 0x0004,
    xltypeRef = 0x0008,
    xltypeErr = 0x0010,
    xltypeMulti = 0x0040,
    xltypeMissing = 0x0080,
    xltypeNil = 0x0100,
    xltypeSRef = 0x0400,
    xltypeInt = 0x0800,
    xlbitXLFree = 0x1000,
    xlbitDLLFree = 0x4000
};

enum {
    xlerrNull = 0,
    xlerrDiv0 = 7,
    xlerrValue = 15,
    xlerrRef = 23,
    xlerrName = 29,
    xlerrNum = 36,
    xlerrNA = 42
};

enum { xlretSuccess = 0 };

/* Function numbers. The special numbers have the bit xlSpecial set. */
enum {
    xlSpecial = 0x4000,
    xlfRegister = 149,
    xlFree = xlSpecial, /* function number 0 */
    xlCoerce = 2 | xlSpecial,
    xlGetName = 9 | xlSpecial
};

/* Entry point of the host: int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *res). */
typedef int (*xll_excel12v_fn)(int, int, XLOPER12 **, XLOPER12 *);

#endif
