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
    char proc[1100];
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
#include "docs.c" // NOLINT(bugprone-suspicious-include): docs.c is part of this unit and needs its helpers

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

/* ---- the UDFs of the second part: each gives the bits of the C library for one valid input ---- */

#define SCR 256.0
static const double k_real[4] = {1.0, 2.0, 3.0, 4.5};
static const double k_cx[8] = {1.0, 0.5, 2.0, -1.0, 3.0, 0.25, 4.0, 2.0};
static const double k_sdc[8] = {0.01, 0.02, 0.03, 0.04, 0.05, 0.06, 0.07, 0.08};
static const double k_sdr[4] = {0.01, 0.02, 0.03, 0.04};
static const double k_h[4] = {3.0, 1.0, 0.0, 1.0};
static XLOPER12 g_cells[4][8];
static XLOPER12 g_in[4];
static rm_xprecfft_complex g_cx[4];
static rm_xprecfft_complex g_out[8];
static rm_xprecfft_complex g_work[256];
static rm_xprecfft_std_dev g_sd[4];
static rm_xprecfft_variance g_var[8];
static rm_xprecfft_double g_dd_a[4];
static rm_xprecfft_double g_dd_b[4];
static rm_xprecfft_double g_dd_out[8];
static double g_real_var[8];
static double g_factor;

static void mk(int slot, const double *v, int rows, int cols)
{
    set_multi(&g_in[slot], g_cells[slot], v, rows, cols);
}

static void prepare_refs(void)
{
    memset(g_cx, 0, sizeof g_cx);
    memset(g_work, 0, sizeof g_work);
    memset(g_dd_a, 0, sizeof g_dd_a);
    memset(g_dd_b, 0, sizeof g_dd_b);
    for (size_t i = 0; i < 4u; i++) {
        g_cx[i].re.hi = k_cx[2u * i];
        g_cx[i].im.hi = k_cx[2u * i + 1u];
        g_sd[i].re = k_sdc[2u * i];
        g_sd[i].im = k_sdc[2u * i + 1u];
        g_dd_a[i].hi = k_real[i];
    }
}

static int match_cx(const XLOPER12 *r, size_t at, const rm_xprecfft_complex *v, size_t n)
{
    int same = r != NULL && r->xltype == xltypeMulti;
    for (size_t i = 0; i < n && same; i++) {
        same = cell_is(r, at + 2u * i, v[i].re.hi) && cell_is(r, at + 2u * i + 1u, v[i].im.hi);
    }
    return same;
}

static int match_dd(const XLOPER12 *r, size_t at, const rm_xprecfft_double *v, size_t n)
{
    int same = r != NULL && r->xltype == xltypeMulti;
    for (size_t i = 0; i < n && same; i++) {
        same = cell_is(r, at + i, v[i].hi);
    }
    return same;
}

static int match_real(const XLOPER12 *r, size_t at, const double *v, size_t n)
{
    int same = r != NULL && r->xltype == xltypeMulti;
    for (size_t i = 0; i < n && same; i++) {
        same = cell_is(r, at + i, v[i]);
    }
    return same;
}

static int match_var(const XLOPER12 *r, size_t at, const rm_xprecfft_variance *v, size_t n)
{
    int same = r != NULL && r->xltype == xltypeMulti;
    for (size_t i = 0; i < n && same; i++) {
        same = cell_is(r, at + 3u * i, v[i].re) && cell_is(r, at + 3u * i + 1u, v[i].im) &&
               cell_is(r, at + 3u * i + 2u, v[i].cov);
    }
    return same;
}

static int rows_are(const XLOPER12 *r, int rows)
{
    return r != NULL && r->xltype == xltypeMulti && r->val.array.rows == rows && r->val.array.columns == 1;
}

static void check_lens(HMODULE xll)
{
    size2_udf conv = NULL;
    size2_udf czt = NULL;
    size_udf dec = NULL;
    size_t want = 0;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    LOAD(conv, "xll_convolve_scratch_len");
    LOAD(czt, "xll_czt_scratch_len");
    LOAD(dec, "xll_deconvolve_scratch_len");
    check(conv != NULL && czt != NULL && dec != NULL, "scratch length UDFs exported");
    if (conv == NULL || czt == NULL || dec == NULL) {
        return;
    }
    check(rm_xprecfft_convolve_scratch_len(4u, 3u, &want, &d) == 0 && bits(conv(4.0, 3.0)->val.num) == bits((double)want),
          "convolve_scratch_len(4, 3) bits");
    check(rm_xprecfft_czt_scratch_len(4u, 6u, &want, &d) == 0 && bits(czt(4.0, 6.0)->val.num) == bits((double)want),
          "czt_scratch_len(4, 6) bits");
    check(rm_xprecfft_deconvolve_scratch_len(4u, &want, &d) == 0 && bits(dec(4.0)->val.num) == bits((double)want),
          "deconvolve_scratch_len(4) bits");
    check(is_err(conv(0.5, 3.0), xlerrNum) && is_err(czt(4.0, -1.0), xlerrNum) && is_err(dec(0.5), xlerrNum),
          "scratch lengths of a fraction or a negative number are #NUM!");
}

static void check_irfft_fft_u(HMODULE xll)
{
    rfft_udf irfft = NULL;
    XLOPER12 *(*fftu)(XLOPER12 *, double, XLOPER12 *, double, double, double) = NULL;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    LOAD(irfft, "xll_irfft");
    LOAD(fftu, "xll_fft_u");
    check(irfft != NULL && fftu != NULL, "irfft and fft_u exported");
    if (irfft == NULL || fftu == NULL) {
        return;
    }
    mk(0, k_cx, 3, 2);
    check(rm_xprecfft_irfft(g_cx, 3u, g_dd_out, 4u, g_work, 256u, &d) == 0, "irfft reference");
    const XLOPER12 *r = irfft(&g_in[0], 4.0, SCR);
    check(rows_are(r, 4) && match_dd(r, 0, g_dd_out, 4), "irfft bits");
    mk(1, k_real, 1, 3);
    check(is_err(irfft(&g_in[1], 4.0, SCR), xlerrNum), "irfft of an odd count is #NUM!");
    mk(0, k_cx, 4, 2);
    mk(1, k_sdc, 4, 2);
    memset(g_work, 0, sizeof g_work);
    check(rm_xprecfft_fft_u(g_cx, 4u, -1, g_sd, 4u, g_out, 4u, g_var, 4u, g_work, 256u, &d) == 0, "fft_u reference");
    r = fftu(&g_in[0], -1.0, &g_in[1], 4.0, 4.0, SCR);
    check(rows_are(r, 20) && match_cx(r, 0, g_out, 4) && match_var(r, 8, g_var, 4), "fft_u bits");
    check(is_err(fftu(&g_in[0], 0.0, &g_in[1], 4.0, 4.0, SCR), xlerrNum), "fft_u direction 0 is #NUM!");
}

static void check_rfft_u(HMODULE xll)
{
    XLOPER12 *(*f)(XLOPER12 *, XLOPER12 *, double, double, double) = NULL;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    LOAD(f, "xll_rfft_u");
    check(f != NULL, "rfft_u exported");
    if (f == NULL) {
        return;
    }
    mk(0, k_real, 1, 4);
    mk(1, k_sdc, 4, 2);
    memset(g_work, 0, sizeof g_work);
    check(rm_xprecfft_rfft_u(g_dd_a, 4u, g_sd, 4u, g_out, 3u, g_var, 3u, g_work, 256u, &d) == 0, "rfft_u reference");
    const XLOPER12 *r = f(&g_in[0], &g_in[1], 3.0, 3.0, SCR);
    check(rows_are(r, 15) && match_cx(r, 0, g_out, 3) && match_var(r, 6, g_var, 3), "rfft_u bits");
    check(is_err(f(&g_in[0], &g_in[1], 3.0, 0.5, SCR), xlerrNum), "rfft_u with a fractional variance count is #NUM!");
}

static void check_convolve(HMODULE xll)
{
    pair_udf f = NULL;
    XLOPER12 *(*fu)(XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double) = NULL;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    LOAD(f, "xll_convolve");
    LOAD(fu, "xll_convolve_u");
    check(f != NULL && fu != NULL, "convolve and convolve_u exported");
    if (f == NULL || fu == NULL) {
        return;
    }
    mk(0, k_real, 1, 4);
    mk(1, k_real, 1, 3);
    mk(2, k_sdr, 1, 4);
    mk(3, k_sdr, 1, 3);
    memset(g_work, 0, sizeof g_work);
    memset(g_dd_b, 0, sizeof g_dd_b);
    for (size_t i = 0; i < 3u; i++) {
        g_dd_b[i].hi = k_real[i];
    }
    check(rm_xprecfft_convolve(g_dd_a, 4u, g_dd_b, 3u, g_dd_out, 6u, g_work, 256u, &d) == 0, "convolve reference");
    const XLOPER12 *r = f(&g_in[0], &g_in[1], 6.0, SCR);
    check(rows_are(r, 6) && match_dd(r, 0, g_dd_out, 6), "convolve bits");
    memset(g_work, 0, sizeof g_work);
    check(rm_xprecfft_convolve_u(g_dd_a, 4u, g_dd_b, 3u, k_sdr, 4u, k_sdr, 3u, g_dd_out, 6u, g_real_var, 6u, g_work,
                                 256u, &d) == 0,
          "convolve_u reference");
    r = fu(&g_in[0], &g_in[1], &g_in[2], &g_in[3], 6.0, 6.0, SCR);
    check(rows_are(r, 12) && match_dd(r, 0, g_dd_out, 6) && match_real(r, 6, g_real_var, 6), "convolve_u bits");
    check(is_err(f(&g_in[0], &g_in[1], -1.0, SCR), xlerrNum), "convolve with a negative out count is #NUM!");
}

static void check_czt(HMODULE xll)
{
    czt_udf f = NULL;
    XLOPER12 *(*fu)(XLOPER12 *, double, double, XLOPER12 *, double, double, double) = NULL;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    LOAD(f, "xll_czt");
    LOAD(fu, "xll_czt_u");
    check(f != NULL && fu != NULL, "czt and czt_u exported");
    if (f == NULL || fu == NULL) {
        return;
    }
    mk(0, k_cx, 4, 2);
    mk(1, k_sdc, 4, 2);
    memset(g_work, 0, sizeof g_work);
    check(rm_xprecfft_czt(g_cx, 4u, 0.25, 0.125, g_out, 5u, g_work, 256u, &d) == 0, "czt reference");
    const XLOPER12 *r = f(&g_in[0], 0.25, 0.125, 5.0, SCR);
    check(rows_are(r, 10) && match_cx(r, 0, g_out, 5), "czt bits");
    memset(g_work, 0, sizeof g_work);
    check(rm_xprecfft_czt_u(g_cx, 4u, 0.25, 0.125, g_sd, 4u, g_out, 5u, g_var, 5u, g_work, 256u, &d) == 0,
          "czt_u reference");
    r = fu(&g_in[0], 0.25, 0.125, &g_in[1], 5.0, 5.0, SCR);
    check(rows_are(r, 25) && match_cx(r, 0, g_out, 5) && match_var(r, 10, g_var, 5), "czt_u bits");
    check(is_err(f(&g_in[0], 0.25, 0.125, 5.0, 0.5), xlerrNum), "czt with a fractional scratch count is #NUM!");
}

static void check_deconvolve(HMODULE xll)
{
    pair_udf f = NULL;
    XLOPER12 *(*fu)(XLOPER12 *, XLOPER12 *, XLOPER12 *, double, double, double) = NULL;
    rm_xprecfft_detail d;
    memset(&d, 0, sizeof d);
    LOAD(f, "xll_deconvolve");
    LOAD(fu, "xll_deconvolve_u");
    check(f != NULL && fu != NULL, "deconvolve and deconvolve_u exported");
    if (f == NULL || fu == NULL) {
        return;
    }
    mk(0, k_real, 1, 4);
    mk(1, k_h, 1, 4);
    mk(2, k_sdr, 1, 4);
    memset(g_work, 0, sizeof g_work);
    memset(g_dd_b, 0, sizeof g_dd_b);
    for (size_t i = 0; i < 4u; i++) {
        g_dd_b[i].hi = k_h[i];
    }
    check(rm_xprecfft_deconvolve(g_dd_a, 4u, g_dd_b, 4u, g_dd_out, 4u, g_work, 256u, &g_factor, &d) == 0,
          "deconvolve reference");
    const XLOPER12 *r = f(&g_in[0], &g_in[1], 4.0, SCR);
    check(rows_are(r, 5) && match_dd(r, 0, g_dd_out, 4) && cell_is(r, 4, g_factor), "deconvolve bits");
    memset(g_work, 0, sizeof g_work);
    check(rm_xprecfft_deconvolve_u(g_dd_a, 4u, g_dd_b, 4u, k_sdr, 4u, g_dd_out, 4u, g_real_var, 4u, g_work, 256u,
                                   &g_factor, &d) == 0,
          "deconvolve_u reference");
    r = fu(&g_in[0], &g_in[1], &g_in[2], 4.0, 4.0, SCR);
    check(rows_are(r, 9) && match_dd(r, 0, g_dd_out, 4) && match_real(r, 4, g_real_var, 4) && cell_is(r, 8, g_factor),
          "deconvolve_u bits");
    check(is_err(f(&g_in[0], &g_in[1], 4.5, SCR), xlerrNum), "deconvolve with a fractional out count is #NUM!");
}

/* Exports of the header that no UDF row of this library covers: the scalar double-double functions
 * and the function that takes and gives structures by value. */
static int out_of_scope(const char *name)
{
    static const char *const k_skip[] = {"new", "from", "hi",  "lo",  "is_finite", "add", "sub",
                                         "mul", "div",  "neg", "sqrt", "amplitude_phase_uncertainty",
                                         /* The forms of this language come with its own task. */
                                         "czt_f32", "czt_ratio", "czt_i64", "deconvolve_f32"};
    for (size_t i = 0; i < sizeof k_skip / sizeof k_skip[0]; i++) {
        if (strcmp(name, k_skip[i]) == 0) {
            return 1;
        }
    }
    return 0;
}

static int has_row(const char *name)
{
    char proc[1100];
    (void)snprintf(proc, sizeof proc, "xll_%s", name);
    for (size_t i = 0; i < g_reg_count; i++) {
        if (strcmp(g_reg[i].proc, proc) == 0) {
            return 1;
        }
    }
    return 0;
}

/* Each export of the header in scope (a line without a callback) has a registered UDF; a missing one fails and names it. */
static void check_exports(void)
{
    static const char k_prefix[] = "int32_t rm_xprecfft_";
    FILE *f = fopen("capi/include/ricemath_xprec_fft.h", "r");
    char line[1024];
    char msg[1200];
    check(f != NULL, "the header of the C library is there");
    if (f == NULL) {
        return;
    }
    while (fgets(line, sizeof line, f) != NULL) {
        char *paren = strchr(line, '(');
        if (strncmp(line, k_prefix, sizeof k_prefix - 1u) != 0 || paren == NULL || strstr(line, "(*") != NULL) {
            continue;
        }
        *paren = '\0';
        const char *name = line + sizeof k_prefix - 1u;
        if (!out_of_scope(name)) {
            (void)snprintf(msg, sizeof msg, "export %s has no UDF row", name);
            check(has_row(name), msg);
        }
    }
    (void)fclose(f);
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
    prepare_refs();
    check_lens(xll);
    check_irfft_fft_u(xll);
    check_rfft_u(xll);
    check_convolve(xll);
    check_czt(xll);
    check_deconvolve(xll);
    check_exports();
    check_replay(xll, argc > 2 ? argv[2] : NULL);
    check_docs(xll);
    (void)printf("harness: %d checks, %d failures\n", g_checks, g_failures);
    return g_failures == 0 ? 0 : 1;
}
