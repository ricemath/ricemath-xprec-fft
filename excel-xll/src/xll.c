/* Excel add-in (XLL, 64-bit Windows) over the static library of capi/.
 * Registration, error mapping and the UDFs of udf_list.h. Only msvcrt functions are used. */
#include <stdint.h>
#include <string.h>
#include <windows.h>

#include "ricemath_xprec_fft.h"
#include "xll_abi.h"

#define XLL_EXPORT __declspec(dllexport)
#define XLTYPE_MASK 0x0FFFu
#define MAX_N ((size_t)1024) /* largest count of complex items in x and out */
#define MAX_SCRATCH ((size_t)8192) /* largest scratch count */
#define MAX_IN ((size_t)2 * MAX_N) /* largest count of numbers read from a range */
#define MAX_CELLS ((size_t)2 * MAX_N)
#define TWO_53 9007199254740992.0
#define TWO_32 4294967295.0
#define NO_COUNT ((size_t)-1)
#define REG_ARGS 10u
#define REG_CAP 256u /* counted string: one length item and at most 255 items */

static const char k_category[] = "ricemath xprecfft";

typedef struct {
    const char *proc;
    const char *types;
    const char *name;
    const char *args;
    const char *help;
} reg_row;

static const reg_row k_rows[] = {
#define XLL_UDF(fn, id, shape, types, args, help) {"xll_" #fn, types, "XPRECFFT." id, args, help},
#include "udf_list.h"
#undef XLL_UDF
};

static xll_excel12v_fn g_callback;

static int excel12v(int fn, XLOPER12 *res, int count, XLOPER12 **args)
{
    if (g_callback == NULL) {
        return -1;
    }
    return g_callback(fn, count, args, res);
}

static void bind_callback(void)
{
    union {
        FARPROC raw;
        xll_excel12v_fn typed;
    } cast;
    const HMODULE host = GetModuleHandleW(NULL);
    cast.raw = NULL;
    if (host != NULL) {
        cast.raw = GetProcAddress(host, "MdCallBack12");
    }
    g_callback = cast.raw != NULL ? cast.typed : NULL;
}

/* Makes a counted string in buf from the text s. Gives 0 when s is too long. */
static int set_str(XLOPER12 *o, XCHAR *buf, const char *s)
{
    size_t len = strlen(s);
    if (len >= REG_CAP) {
        return 0;
    }
    buf[0] = (XCHAR)len;
    for (size_t i = 0; i < len; i++) {
        buf[i + 1u] = (XCHAR)(unsigned char)s[i];
    }
    o->xltype = xltypeStr;
    o->val.str = buf;
    return 1;
}

static int register_row(const XLOPER12 *dll, const reg_row *row)
{
    static XCHAR bufs[REG_ARGS][REG_CAP];
    XLOPER12 opers[REG_ARGS];
    XLOPER12 *ptrs[REG_ARGS];
    XLOPER12 res;
    memset(opers, 0, sizeof opers);
    memset(&res, 0, sizeof res);
    opers[0] = *dll;
    int ok = set_str(&opers[1], bufs[1], row->proc) && set_str(&opers[2], bufs[2], row->types) &&
             set_str(&opers[3], bufs[3], row->name) && set_str(&opers[4], bufs[4], row->args) &&
             set_str(&opers[6], bufs[6], k_category) && set_str(&opers[9], bufs[9], row->help);
    if (!ok) {
        return 0;
    }
    opers[5].xltype = xltypeNum;
    opers[5].val.num = 1.0; /* a function, not a command */
    opers[7].xltype = xltypeMissing;
    opers[8].xltype = xltypeMissing;
    for (size_t i = 0; i < REG_ARGS; i++) {
        ptrs[i] = &opers[i];
    }
    return excel12v(xlfRegister, &res, (int)REG_ARGS, ptrs) == xlretSuccess;
}

XLL_EXPORT int xlAutoOpen(void);
XLL_EXPORT int xlAutoClose(void);
XLL_EXPORT XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action);

int xlAutoOpen(void)
{
    XLOPER12 dll;
    XLOPER12 *dllptr = &dll;
    XLOPER12 unused;
    int ok = 1;
    bind_callback();
    if (g_callback == NULL) {
        return 0;
    }
    memset(&dll, 0, sizeof dll);
    memset(&unused, 0, sizeof unused);
    if (excel12v(xlGetName, &dll, 0, NULL) != xlretSuccess) {
        return 0;
    }
    for (size_t i = 0; ok && i < sizeof k_rows / sizeof k_rows[0]; i++) {
        ok = register_row(&dll, &k_rows[i]);
    }
    (void)excel12v(xlFree, &unused, 1, &dllptr);
    return ok;
}

int xlAutoClose(void)
{
    return 1;
}

XLOPER12 *xlAddInManagerInfo12(XLOPER12 *action)
{
    static _Thread_local XLOPER12 info;
    static _Thread_local XCHAR buf[REG_CAP];
    int wanted = 0;
    if (action != NULL) {
        const uint32_t type = action->xltype & XLTYPE_MASK;
        wanted = (type == xltypeNum && action->val.num == 1.0) || (type == xltypeInt && action->val.w == 1);
    }
    memset(&info, 0, sizeof info);
    if (wanted && set_str(&info, buf, k_category)) {
        return &info;
    }
    info.xltype = xltypeErr;
    info.val.err = xlerrValue;
    return &info;
}

/* ---- results: one thread local result, never freed by Excel (no xlbitDLLFree) ---- */

static _Thread_local XLOPER12 t_result;
static _Thread_local XLOPER12 t_cells[MAX_CELLS];

static XLOPER12 *res_err(int code)
{
    memset(&t_result, 0, sizeof t_result);
    t_result.xltype = xltypeErr;
    t_result.val.err = code;
    return &t_result;
}

static XLOPER12 *res_num(double v)
{
    memset(&t_result, 0, sizeof t_result);
    t_result.xltype = xltypeNum;
    t_result.val.num = v;
    return &t_result;
}

/* The status of the C library as an Excel error: invalid input is #NUM!, all other is #VALUE!. */
static XLOPER12 *res_status(int32_t status)
{
    return res_err(status == RM_XPRECFFT_INVALID_INPUT ? xlerrNum : xlerrValue);
}

/* Cell i of the result array. Gives NULL when i is out of the cell store. */
static XLOPER12 *cell_at(size_t i)
{
    return i < MAX_CELLS ? &t_cells[i] : NULL;
}

static void set_cell(size_t i, double v)
{
    XLOPER12 *c = cell_at(i);
    if (c != NULL) {
        memset(c, 0, sizeof *c);
        c->xltype = xltypeNum;
        c->val.num = v;
    }
}

static XLOPER12 *res_array(size_t rows, size_t cols)
{
    memset(&t_result, 0, sizeof t_result);
    t_result.xltype = xltypeMulti;
    t_result.val.array.lparray = t_cells;
    t_result.val.array.rows = (int32_t)rows;
    t_result.val.array.columns = (int32_t)cols;
    return &t_result;
}

/* ---- arguments ---- */

/* A whole number in 0..max as an unsigned integer. Gives 0 when v is not such a number. */
static int whole(double v, double max, uint64_t *out)
{
    if (!(v >= 0.0 && v <= max)) {
        return 0;
    }
    *out = (uint64_t)v;
    return (double)*out == v;
}

/* Reads a number from a cell. Gives 0 when the cell is not a number. */
static int cell_number(const XLOPER12 *c, double *out)
{
    const uint32_t type = c->xltype & XLTYPE_MASK;
    if (type == xltypeNum) {
        *out = c->val.num;
        return 1;
    }
    if (type == xltypeInt) {
        *out = (double)c->val.w;
        return 1;
    }
    return 0;
}

/* Copies the numbers of a value or of a multi array into dst, row by row. */
static size_t read_values(const XLOPER12 *q, double *dst, size_t cap)
{
    const uint32_t type = q->xltype & XLTYPE_MASK;
    if (type == xltypeMulti) {
        const int64_t rows = q->val.array.rows;
        const int64_t cols = q->val.array.columns;
        const XLOPER12 *cells = q->val.array.lparray;
        if (rows <= 0 || cols <= 0 || cells == NULL || rows * cols > (int64_t)cap) {
            return NO_COUNT;
        }
        const size_t count = (size_t)(rows * cols);
        for (size_t i = 0; i < count; i++) {
            if (!cell_number(&cells[i], &dst[i])) {
                return NO_COUNT;
            }
        }
        return count;
    }
    if (cap > 0u && cell_number(q, &dst[0])) {
        return 1u;
    }
    return NO_COUNT;
}

/* Reads the numbers of a range argument. A reference is coerced to a multi array first. */
static size_t collect(XLOPER12 *q, double *dst, size_t cap)
{
    const uint32_t type = q->xltype & XLTYPE_MASK;
    if (type != xltypeRef && type != xltypeSRef) {
        return read_values(q, dst, cap);
    }
    XLOPER12 want;
    XLOPER12 got;
    XLOPER12 *args[2];
    XLOPER12 *freed = &got;
    XLOPER12 unused;
    memset(&want, 0, sizeof want);
    memset(&got, 0, sizeof got);
    memset(&unused, 0, sizeof unused);
    want.xltype = xltypeInt;
    want.val.w = xltypeMulti;
    args[0] = q;
    args[1] = &want;
    if (excel12v(xlCoerce, &got, 2, args) != xlretSuccess) {
        return NO_COUNT;
    }
    const size_t count = read_values(&got, dst, cap);
    (void)excel12v(xlFree, &unused, 1, &freed);
    return count;
}

/* ---- thread local work space ---- */

static _Thread_local double t_in[MAX_IN];
static _Thread_local rm_xprecfft_complex t_cx[MAX_N];
static _Thread_local rm_xprecfft_double t_re[MAX_N];
static _Thread_local rm_xprecfft_complex t_out[MAX_N];
static _Thread_local rm_xprecfft_complex t_scratch[MAX_SCRATCH];

/* Reads the counts of out and scratch. Gives 0 when one is not a whole number in its range. */
static int read_counts(double out_n, double scratch_n, size_t *out_len, size_t *scratch_len)
{
    uint64_t o = 0;
    uint64_t s = 0;
    if (!whole(out_n, (double)MAX_N, &o) || !whole(scratch_n, (double)MAX_SCRATCH, &s)) {
        return 0;
    }
    *out_len = (size_t)o;
    *scratch_len = (size_t)s;
    return 1;
}

static XLOPER12 *result_column(size_t out_len)
{
    for (size_t i = 0; i < out_len && i < MAX_N; i++) {
        set_cell(2u * i, t_out[i].re.hi);
        set_cell(2u * i + 1u, t_out[i].im.hi);
    }
    return res_array(2u * out_len, 1u);
}

/* ---- one helper for each shape ---- */

typedef int32_t (*unit_fn)(uint64_t, uint64_t, rm_xprecfft_complex *, rm_xprecfft_detail *);
typedef int32_t (*size_fn)(size_t, size_t *, rm_xprecfft_detail *);
typedef int32_t (*fft_fn)(const rm_xprecfft_complex *, size_t, int32_t, rm_xprecfft_complex *, size_t,
                          rm_xprecfft_complex *, size_t, rm_xprecfft_detail *);
typedef int32_t (*rfft_fn)(const rm_xprecfft_double *, size_t, rm_xprecfft_complex *, size_t,
                           rm_xprecfft_complex *, size_t, rm_xprecfft_detail *);

static XLOPER12 *shape_unit(unit_fn fn, double k, double n)
{
    uint64_t kk = 0;
    uint64_t nn = 0;
    rm_xprecfft_complex z;
    rm_xprecfft_detail detail;
    memset(&z, 0, sizeof z);
    memset(&detail, 0, sizeof detail);
    if (!whole(k, TWO_53, &kk) || !whole(n, TWO_53, &nn)) {
        return res_err(xlerrNum);
    }
    const int32_t status = fn(kk, nn, &z, &detail);
    if (status != RM_XPRECFFT_SUCCESS) {
        return res_status(status);
    }
    set_cell(0, z.re.hi);
    set_cell(1, z.re.lo);
    set_cell(2, z.im.hi);
    set_cell(3, z.im.lo);
    return res_array(1u, 4u);
}

static XLOPER12 *shape_size(size_fn fn, double n)
{
    uint64_t nn = 0;
    size_t len = 0;
    rm_xprecfft_detail detail;
    memset(&detail, 0, sizeof detail);
    if (!whole(n, TWO_32, &nn)) {
        return res_err(xlerrNum);
    }
    const int32_t status = fn((size_t)nn, &len, &detail);
    if (status != RM_XPRECFFT_SUCCESS) {
        return res_status(status);
    }
    return res_num((double)len);
}

static XLOPER12 *shape_fft(fft_fn fn, XLOPER12 *x, double direction, double out_n, double scratch_n)
{
    size_t out_len = 0;
    size_t scratch_len = 0;
    rm_xprecfft_detail detail;
    memset(&detail, 0, sizeof detail);
    if (!(direction == -1.0 || direction == 1.0) || !read_counts(out_n, scratch_n, &out_len, &scratch_len)) {
        return res_err(xlerrNum);
    }
    const size_t count = collect(x, t_in, MAX_IN);
    if (count == NO_COUNT) {
        return res_err(xlerrValue);
    }
    if (count % 2u != 0u) {
        return res_err(xlerrNum);
    }
    const size_t len = count / 2u;
    for (size_t i = 0; i < len && i < MAX_N; i++) {
        t_cx[i].re.hi = t_in[2u * i];
        t_cx[i].re.lo = 0.0;
        t_cx[i].im.hi = t_in[2u * i + 1u];
        t_cx[i].im.lo = 0.0;
    }
    memset(t_scratch, 0, sizeof t_scratch);
    const int32_t status = fn(t_cx, len, direction < 0.0 ? -1 : 1, t_out, out_len, t_scratch, scratch_len, &detail);
    if (status != RM_XPRECFFT_SUCCESS) {
        return res_status(status);
    }
    return result_column(out_len);
}

static XLOPER12 *shape_rfft(rfft_fn fn, XLOPER12 *x, double out_n, double scratch_n)
{
    size_t out_len = 0;
    size_t scratch_len = 0;
    rm_xprecfft_detail detail;
    memset(&detail, 0, sizeof detail);
    if (!read_counts(out_n, scratch_n, &out_len, &scratch_len)) {
        return res_err(xlerrNum);
    }
    const size_t count = collect(x, t_in, MAX_N);
    if (count == NO_COUNT) {
        return res_err(xlerrValue);
    }
    for (size_t i = 0; i < count && i < MAX_N; i++) {
        t_re[i].hi = t_in[i];
        t_re[i].lo = 0.0;
    }
    memset(t_scratch, 0, sizeof t_scratch);
    const int32_t status = fn(t_re, count, t_out, out_len, t_scratch, scratch_len, &detail);
    if (status != RM_XPRECFFT_SUCCESS) {
        return res_status(status);
    }
    return result_column(out_len);
}

/* ---- the UDFs: one signature and one body for each shape ---- */

#define XLL_SIG_UNIT(fn) XLOPER12 *xll_##fn(double k, double n) // NOLINT(bugprone-macro-parentheses): a function head cannot have parentheses
#define XLL_CALL_UNIT(fn) (shape_unit(rm_xprecfft_##fn, k, n))
#define XLL_SIG_SIZE(fn) XLOPER12 *xll_##fn(double n) // NOLINT(bugprone-macro-parentheses): a function head cannot have parentheses
#define XLL_CALL_SIZE(fn) (shape_size(rm_xprecfft_##fn, n))
#define XLL_SIG_FFT(fn) XLOPER12 *xll_##fn(XLOPER12 *x, double direction, double out, double scratch) // NOLINT(bugprone-macro-parentheses): a function head cannot have parentheses
#define XLL_CALL_FFT(fn) (shape_fft(rm_xprecfft_##fn, x, direction, out, scratch))
#define XLL_SIG_RFFT(fn) XLOPER12 *xll_##fn(XLOPER12 *x, double out, double scratch) // NOLINT(bugprone-macro-parentheses): a function head cannot have parentheses
#define XLL_CALL_RFFT(fn) (shape_rfft(rm_xprecfft_##fn, x, out, scratch))

#define XLL_UDF(fn, id, shape, types, args, help) XLL_EXPORT XLL_SIG_##shape(fn);
#include "udf_list.h"
#undef XLL_UDF

#define XLL_UDF(fn, id, shape, types, args, help) \
    XLL_SIG_##shape(fn)                           \
    {                                             \
        return XLL_CALL_##shape(fn);              \
    }
#include "udf_list.h"
#undef XLL_UDF
