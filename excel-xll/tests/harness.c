/* Console harness for the XLL: a fake host (MdCallBack12) that records the registrations,
 * then calls each UDF through GetProcAddress and compares the bits with the C library.
 * Usage: harness.exe <xll> [more arguments for later parts, not used here]. */
#include <math.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <windows.h>

#include "ricemath_xprec_fft.h"
#include "xll_abi.h"

#define MAX_REG 64u
#define TEXT_CAP 300u

typedef struct {
    char proc[TEXT_CAP];
    char types[TEXT_CAP];
    char name[TEXT_CAP];
    char args[TEXT_CAP];
    char category[TEXT_CAP];
    char help[TEXT_CAP];
} reg_record;

static reg_record g_reg[MAX_REG];
static size_t g_reg_count;
static int g_free_count;
static int g_bad_register;
static int g_checks;
static int g_failures;

static XCHAR g_dll_name[] = {11, 'h', 'a', 'r', 'n', 'e', 's', 's', '.', 'x', 'l', 'l'};
static XLOPER12 g_coerce_cells[4];

static void check(int ok, const char *what)
{
    g_checks++;
    if (!ok) {
        g_failures++;
        (void)printf("FAIL: %s\n", what);
    }
}

static void decode(const XLOPER12 *o, char *dst)
{
    dst[0] = '\0';
    if ((o->xltype & 0x0FFFu) != xltypeStr || o->val.str == NULL) {
        g_bad_register = 1;
        return;
    }
    size_t len = (size_t)o->val.str[0];
    if (len >= TEXT_CAP) {
        g_bad_register = 1;
        return;
    }
    for (size_t i = 0; i < len; i++) {
        dst[i] = (char)o->val.str[i + 1u];
    }
    dst[len] = '\0';
}

static int record_register(int count, XLOPER12 **args)
{
    if (count != 10 || g_reg_count >= MAX_REG) {
        g_bad_register = 1;
        return 1;
    }
    reg_record *r = &g_reg[g_reg_count++];
    decode(args[1], r->proc);
    decode(args[2], r->types);
    decode(args[3], r->name);
    decode(args[4], r->args);
    decode(args[6], r->category);
    decode(args[9], r->help);
    return 0;
}

__declspec(dllexport) int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *res);

int MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *res)
{
    memset(res, 0, sizeof *res);
    if (fn == xlGetName) {
        res->xltype = xltypeStr | xlbitXLFree;
        res->val.str = g_dll_name;
        return xlretSuccess;
    }
    if (fn == xlfRegister) {
        res->xltype = xltypeNum;
        res->val.num = 1.0;
        return record_register(count, args);
    }
    if (fn == xlCoerce) {
        res->xltype = xltypeMulti | xlbitXLFree;
        res->val.array.lparray = g_coerce_cells;
        res->val.array.rows = 2;
        res->val.array.columns = 2;
        return xlretSuccess;
    }
    if (fn == xlFree) {
        g_free_count++;
        return xlretSuccess;
    }
    return 1;
}

typedef XLOPER12 *(*unit_udf)(double, double);
typedef XLOPER12 *(*size_udf)(double);
typedef XLOPER12 *(*fft_udf)(XLOPER12 *, double, double, double);
typedef XLOPER12 *(*rfft_udf)(XLOPER12 *, double, double);
typedef XLOPER12 *(*size2_udf)(double, double);
typedef XLOPER12 *(*pair_udf)(XLOPER12 *, XLOPER12 *, double, double);
typedef XLOPER12 *(*czt_udf)(XLOPER12 *, double, double, double, double);

/* Copies the address of an exported function into a typed function pointer. */
#define LOAD(var, name)                                 \
    do {                                                \
        union {                                         \
            FARPROC raw;                                \
            __typeof__(var) typed;                      \
        } cast_;                                        \
        cast_.raw = GetProcAddress(xll, name);          \
        (var) = cast_.typed;                            \
    } while (0)

static uint64_t bits(double v)
{
    uint64_t u = 0;
    memcpy(&u, &v, sizeof u);
    return u;
}

static void set_num(XLOPER12 *o, double v)
{
    memset(o, 0, sizeof *o);
    o->xltype = xltypeNum;
    o->val.num = v;
}

static void set_multi(XLOPER12 *o, XLOPER12 *cells, const double *v, int rows, int cols)
{
    for (int i = 0; i < rows * cols; i++) {
        set_num(&cells[i], v[i]);
    }
    memset(o, 0, sizeof *o);
    o->xltype = xltypeMulti;
    o->val.array.lparray = cells;
    o->val.array.rows = rows;
    o->val.array.columns = cols;
}

static int is_err(const XLOPER12 *r, int code)
{
    return r != NULL && r->xltype == xltypeErr && r->val.err == code;
}

static int cell_is(const XLOPER12 *r, size_t i, double want)
{
    return r->xltype == xltypeMulti && r->val.array.lparray[i].xltype == xltypeNum &&
           bits(r->val.array.lparray[i].val.num) == bits(want);
}

/* The replay is a second source file of the harness; the gate compiles only this file, so it is included. */
#include "replay.c" // NOLINT(bugprone-suspicious-include): replay.c is part of this unit and needs its helpers

static void check_registration(void)
{
    static const reg_record want[] = {
#define XLL_UDF(fn, id, shape, types, args, help) {"xll_" #fn, types, "XPRECFFT." id, args, "ricemath xprecfft", help},
#include "udf_list.h"
#undef XLL_UDF
    };
    check(!g_bad_register, "every registration has 10 well formed arguments");
    check(g_reg_count == sizeof want / sizeof want[0], "number of registrations");
    for (size_t i = 0; i < sizeof want / sizeof want[0]; i++) {
        int found = 0;
        for (size_t j = 0; j < g_reg_count; j++) {
            if (strcmp(g_reg[j].name, want[i].name) == 0) {
                found++;
                check(strcmp(g_reg[j].proc, want[i].proc) == 0, want[i].name);
                check(strcmp(g_reg[j].types, want[i].types) == 0, want[i].name);
                check(strcmp(g_reg[j].args, want[i].args) == 0, want[i].name);
                check(strcmp(g_reg[j].category, want[i].category) == 0, want[i].name);
                check(strcmp(g_reg[j].help, want[i].help) == 0, want[i].name);
            }
        }
        check(found == 1, want[i].name);
    }
    check(g_free_count >= 1, "xlFree for the name of the DLL");
}

static void check_unit(HMODULE xll)
{
    unit_udf f = NULL;
    LOAD(f, "xll_unit");
    rm_xprecfft_complex z;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    check(f != NULL, "xll_unit exported");
    if (f == NULL || rm_xprecfft_unit(1u, 8u, &z, &d) != 0) {
        check(0, "unit reference");
        return;
    }
    const XLOPER12 *r = f(1.0, 8.0);
    check(cell_is(r, 0, z.re.hi) && cell_is(r, 1, z.re.lo) && cell_is(r, 2, z.im.hi) && cell_is(r, 3, z.im.lo),
          "unit(1, 8) bits");
    check(r->val.array.rows == 1 && r->val.array.columns == 4, "unit gives one row of 4");
    check(is_err(f(1.0, 0.0), xlerrNum), "unit(1, 0) is #NUM!");
    check(is_err(f(0.5, 8.0), xlerrNum), "unit(0.5, 8) is #NUM!");
    check(is_err(f(-1.0, 8.0), xlerrNum), "unit(-1, 8) is #NUM!");
    check(is_err(f(1.0, 9007199254740994.0), xlerrNum), "unit above 2^53 is #NUM!");
}

static size_t check_scratch(HMODULE xll)
{
    size_udf f = NULL;
    LOAD(f, "xll_fft_scratch_len");
    size_t want = 0;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    check(f != NULL, "xll_fft_scratch_len exported");
    if (f == NULL || rm_xprecfft_fft_scratch_len(4u, &want, &d) != 0) {
        check(0, "scratch reference");
        return 0;
    }
    const XLOPER12 *r = f(4.0);
    check(r->xltype == xltypeNum && bits(r->val.num) == bits((double)want), "fft_scratch_len(4) bits");
    check(f(0.0)->xltype == xltypeNum && f(0.0)->val.num == 0.0, "fft_scratch_len(0) is 0");
    check(is_err(f(0.5), xlerrNum), "fft_scratch_len(0.5) is #NUM!");
    check(is_err(f(-1.0), xlerrNum), "fft_scratch_len(-1) is #NUM!");
    return want;
}

static void check_fft(HMODULE xll, size_t scratch)
{
    fft_udf f = NULL;
    LOAD(f, "xll_fft");
    const double v[8] = {1.0, 0.5, 2.0, -1.0, 3.0, 0.25, 4.0, 2.0};
    XLOPER12 cells[8];
    XLOPER12 x;
    rm_xprecfft_complex in[4];
    rm_xprecfft_complex out[4];
    rm_xprecfft_complex work[256];
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    memset(in, 0, sizeof in);
    memset(work, 0, sizeof work);
    check(f != NULL && scratch > 0 && scratch <= 256u, "xll_fft exported");
    if (f == NULL || scratch == 0 || scratch > 256u) {
        return;
    }
    for (size_t i = 0; i < 4u; i++) {
        in[i].re.hi = v[2u * i];
        in[i].im.hi = v[2u * i + 1u];
    }
    check(rm_xprecfft_fft(in, 4u, -1, out, 4u, work, scratch, &d) == 0, "fft reference");
    set_multi(&x, cells, v, 4, 2);
    XLOPER12 *r = f(&x, -1.0, 4.0, (double)scratch);
    int same = r->xltype == xltypeMulti && r->val.array.rows == 8 && r->val.array.columns == 1;
    for (size_t i = 0; i < 4u && same; i++) {
        same = cell_is(r, 2u * i, out[i].re.hi) && cell_is(r, 2u * i + 1u, out[i].im.hi);
    }
    check(same, "fft forward bits");
    check(is_err(f(&x, 0.0, 4.0, (double)scratch), xlerrNum), "fft direction 0 is #NUM!");
    check(is_err(f(&x, -1.0, 3.0, (double)scratch), xlerrValue), "fft wrong out length is #VALUE!");
    cells[3].val.num = __builtin_nan("");
    check(is_err(f(&x, -1.0, 4.0, (double)scratch), xlerrNum), "fft with NaN is #NUM!");
    /* a reference is coerced by the host; the fake host gives a 2 by 2 array */
    memset(&x, 0, sizeof x);
    x.xltype = xltypeSRef;
    for (int i = 0; i < 4; i++) {
        set_num(&g_coerce_cells[i], v[i]);
    }
    const int before = g_free_count;
    r = f(&x, -1.0, 2.0, (double)scratch);
    check(r->xltype == xltypeMulti && g_free_count == before + 1, "fft of a reference coerces and frees");
}

static void check_rfft(HMODULE xll, size_t scratch)
{
    rfft_udf f = NULL;
    LOAD(f, "xll_rfft");
    const double v[4] = {1.0, 2.0, 3.0, 4.5};
    XLOPER12 cells[4];
    XLOPER12 x;
    rm_xprecfft_double in[4];
    rm_xprecfft_complex out[3];
    rm_xprecfft_complex work[256];
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    memset(in, 0, sizeof in);
    memset(work, 0, sizeof work);
    check(f != NULL && scratch > 0 && scratch <= 256u, "xll_rfft exported");
    if (f == NULL || scratch == 0 || scratch > 256u) {
        return;
    }
    for (size_t i = 0; i < 4u; i++) {
        in[i].hi = v[i];
    }
    check(rm_xprecfft_rfft(in, 4u, out, 3u, work, scratch, &d) == 0, "rfft reference");
    set_multi(&x, cells, v, 1, 4);
    XLOPER12 *r = f(&x, 3.0, (double)scratch);
    int same = r->xltype == xltypeMulti && r->val.array.rows == 6 && r->val.array.columns == 1;
    for (size_t i = 0; i < 3u && same; i++) {
        same = cell_is(r, 2u * i, out[i].re.hi) && cell_is(r, 2u * i + 1u, out[i].im.hi);
    }
    check(same, "rfft bits");
    cells[1].val.num = __builtin_nan("");
    check(is_err(f(&x, 3.0, (double)scratch), xlerrNum), "rfft with NaN is #NUM!");
    check(is_err(f(&x, 3.5, (double)scratch), xlerrNum), "rfft with a fractional out count is #NUM!");
}

int main(int argc, char **argv)
{
    wchar_t path[MAX_PATH];
    if (argc < 2 || MultiByteToWideChar(CP_UTF8, 0, argv[1], -1, path, MAX_PATH) == 0) {
        (void)fprintf(stderr, "usage: harness.exe <xll> [arguments of later parts]\n");
        return 2;
    }
    HMODULE xll = LoadLibraryW(path);
    if (xll == NULL) {
        (void)fprintf(stderr, "harness: cannot load %s (error %lu)\n", argv[1], GetLastError());
        return 1;
    }
    int (*auto_open)(void) = NULL;
    LOAD(auto_open, "xlAutoOpen");
    check(auto_open != NULL && auto_open() == 1, "xlAutoOpen returns 1");
    check_registration();
    check_unit(xll);
    const size_t scratch = check_scratch(xll);
    check_fft(xll, scratch);
    check_rfft(xll, scratch);
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
