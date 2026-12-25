/*
 * MEX gateway of the MATLAB/Octave functions ricemath.xprecfft over the C library.
 *
 * The call is ricemath_xprecfft_mex(name, arg1, ...). The table in
 * ricemath_xprecfft_mex_table.h (written by tools/matlab/gen_mex.py) lists each function with
 * the leaves of its arguments. This file checks the arguments, broadcasts scalars, loops over
 * the elements, calls the C function and builds the result. The commands "version" and
 * "functions" need no arguments.
 *
 * Copyright (c) 2026 Kevin J. Rice
 */
#include <math.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

#include "mex.h"
#include "ricemath_xprec_fft.h"

enum { RM_MAX_LEAVES = 16, RM_NAME_LEN = 64 };

#define RM_ID_INVALID "ricemath:xprecfft:invalid_input"
#define RM_ID_LENGTH "ricemath:xprecfft:length"
#define RM_MAX_EXACT_INTEGER 9007199254740992.0

typedef struct {
    size_t arg;
    const char *group;
    const char *field;
    int is_uint;
} rm_leaf_in;

typedef struct {
    const char *group;
    const char *field;
} rm_leaf_out;

typedef int32_t (*rm_call_fn)(const double *in, double *out, rm_xprecfft_detail *detail);

/* Functions with slice arguments: every slice is a flat array of doubles, width doubles per item. */
typedef enum {
    RM_K_DD,
    RM_K_CPLX,
    RM_K_SD,
    RM_K_REAL,
    RM_K_VAR,
    RM_K_I32,
    RM_K_DOUBLE,
    RM_K_COUNT
} rm_kind;

typedef struct {
    const double *data;
    size_t len;
    double num;
} rm_vin;

typedef struct {
    double *data;
    size_t len;
    rm_kind kind;
} rm_vout;

typedef int32_t (*rm_vcall_fn)(const rm_vin *in, rm_vout *out, rm_xprecfft_detail *detail);

typedef struct {
    const char *name;
    size_t n_args;
    size_t n_out;
    const rm_kind *kinds;
    rm_vcall_fn call;
} rm_ventry;

enum { RM_MAX_VARGS = 8, RM_MAX_VOUTS = 3 };

static size_t rm_width(rm_kind kind)
{
    size_t width = 1U;
    if (kind == RM_K_DD || kind == RM_K_SD) {
        width = 2U;
    } else if (kind == RM_K_CPLX) {
        width = 4U;
    } else if (kind == RM_K_VAR) {
        width = 3U;
    }
    return width;
}

/* Allocate a zeroed result slice; MATLAB frees it when the call ends. */
static double *rm_valloc(rm_vout *slot, rm_kind kind, size_t len)
{
    slot->kind = kind;
    slot->len = len;
    slot->data = (len == 0U) ? NULL : (double *)mxCalloc(len * rm_width(kind), sizeof(double));
    return slot->data;
}

/* Allocate zeroed scratch of len complex items (four doubles each). */
static double *rm_valloc_scratch(size_t len)
{
    return (len == 0U) ? NULL : (double *)mxCalloc(len * 4U, sizeof(double));
}

/* The length of a full convolution: zero when an input is empty. */
static size_t rm_conv_len(size_t a_len, size_t b_len)
{
    return (a_len == 0U || b_len == 0U) ? 0U : a_len + b_len - 1U;
}

typedef struct {
    const char *name;
    size_t n_args;
    size_t n_in;
    size_t n_out;
    const rm_leaf_in *in;
    const rm_leaf_out *out;
    rm_call_fn call;
} rm_entry;

#include "ricemath_xprecfft_mex_table.h"

static const char *const rm_status_ids[] = {
    "ricemath:xprecfft:invalid_input", "ricemath:xprecfft:length",
    "ricemath:xprecfft:overflow",      "ricemath:xprecfft:null_pointer",
    "ricemath:xprecfft:internal",
};

static const rm_entry *rm_find(const char *name)
{
    for (size_t i = 0; i < RM_TABLE_LEN; i++) {
        if (strcmp(rm_table[i].name, name) == 0) {
            return &rm_table[i];
        }
    }
    return NULL;
}

/* Return the real double array of one input leaf; an error ends the call. */
static const mxArray *rm_leaf_array(const mxArray *arg, const rm_leaf_in *leaf, const char *name)
{
    const mxArray *node = arg;
    if (leaf->group != NULL) {
        node = mxIsStruct(node) ? mxGetField(node, 0, leaf->group) : NULL;
    }
    if (leaf->field != NULL) {
        node = (node != NULL && mxIsStruct(node)) ? mxGetField(node, 0, leaf->field) : NULL;
    }
    if (node == NULL || !mxIsDouble(node) || mxIsComplex(node) || mxIsSparse(node)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: an argument is not a real double array or lacks a field",
                          name);
    }
    return node;
}

static int rm_same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize ndim = mxGetNumberOfDimensions(a);
    if (ndim != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    const mwSize *dims_a = mxGetDimensions(a);
    const mwSize *dims_b = mxGetDimensions(b);
    for (mwSize k = 0; k < ndim; k++) {
        if (dims_a[k] != dims_b[k]) {
            return 0;
        }
    }
    return 1;
}

static void rm_set_result(mxArray *result, const char *group, const char *field, mxArray *value)
{
    mxArray *holder = result;
    if (group != NULL) {
        holder = mxGetField(result, 0, group);
        if (holder == NULL) {
            holder = mxCreateStructMatrix(1, 1, 0, NULL);
            (void)mxAddField(result, group);
            mxSetField(result, 0, group, holder);
        }
    }
    if (mxGetFieldNumber(holder, field) < 0) {
        (void)mxAddField(holder, field);
    }
    mxSetField(holder, 0, field, value);
}

static void rm_check_uint(double value, const char *name)
{
    if (!(value >= 0.0 && value <= RM_MAX_EXACT_INTEGER) || value != floor(value)) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: an integer argument is not an integer from 0 to 2^53",
                          name);
    }
}

static void rm_raise(int32_t status, const char *name, const rm_xprecfft_detail *detail)
{
    const size_t slot = (status >= 1 && status <= 5) ? (size_t)(status - 1) : 4U;
    mexErrMsgIdAndTxt(rm_status_ids[slot], "%s: argument %s: %s", name, (const char *)detail->name,
                      (const char *)detail->reason);
}

typedef struct {
    const double *data[RM_MAX_LEAVES];
    size_t numel[RM_MAX_LEAVES];
    const mxArray *shape;
    size_t count;
} rm_inputs;

typedef struct {
    double *data[RM_MAX_LEAVES];
    mxArray *array[RM_MAX_LEAVES];
} rm_outputs;

/* Read every input leaf; scalars broadcast, arrays must have one size. */
static void rm_read_inputs(const rm_entry *entry, const mxArray *prhs[], rm_inputs *inputs)
{
    inputs->shape = NULL;
    inputs->count = 1;
    for (size_t i = 0; i < entry->n_in; i++) {
        const mxArray *node = rm_leaf_array(prhs[entry->in[i].arg + 1U], &entry->in[i], entry->name);
        inputs->data[i] = mxGetPr(node);
        inputs->numel[i] = mxGetNumberOfElements(node);
        if (inputs->numel[i] == 1) {
            continue;
        }
        if (inputs->shape != NULL
            && (inputs->numel[i] != inputs->count || !rm_same_dims(inputs->shape, node))) {
            mexErrMsgIdAndTxt(RM_ID_LENGTH, "%s: the arrays have different sizes", entry->name);
        }
        inputs->shape = node;
        inputs->count = inputs->numel[i];
    }
}

static void rm_make_outputs(const rm_entry *entry, const rm_inputs *inputs, rm_outputs *outputs)
{
    const mwSize unit_dims[2] = { 1, 1 };
    const mwSize ndim = (inputs->shape != NULL) ? mxGetNumberOfDimensions(inputs->shape) : 2;
    const mwSize *dims = (inputs->shape != NULL) ? mxGetDimensions(inputs->shape) : unit_dims;
    for (size_t i = 0; i < entry->n_out; i++) {
        outputs->array[i] = mxCreateNumericArray(ndim, dims, mxDOUBLE_CLASS, mxREAL);
        outputs->data[i] = mxGetPr(outputs->array[i]);
    }
}

/* The element loop: gather the leaves of one element, call C, store the result leaves. */
static void rm_compute(const rm_entry *entry, const rm_inputs *inputs, const rm_outputs *outputs)
{
    for (size_t e = 0; e < inputs->count; e++) {
        double in[RM_MAX_LEAVES] = { 0 };
        double out[RM_MAX_LEAVES] = { 0 };
        rm_xprecfft_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        for (size_t i = 0; i < entry->n_in; i++) {
            in[i] = inputs->data[i][(inputs->numel[i] == 1) ? 0U : e];
            if (entry->in[i].is_uint != 0) {
                rm_check_uint(in[i], entry->name);
            }
        }
        const int32_t status = entry->call(in, out, &detail);
        if (status != 0) {
            detail.name[sizeof detail.name - 1U] = 0;
            detail.reason[sizeof detail.reason - 1U] = 0;
            rm_raise(status, entry->name, &detail);
        }
        for (size_t i = 0; i < entry->n_out; i++) {
            outputs->data[i][e] = out[i];
        }
    }
}

static void rm_run(const rm_entry *entry, int nlhs, mxArray *plhs[], const mxArray *prhs[])
{
    rm_inputs inputs = { { NULL }, { 0 }, NULL, 1 };
    rm_outputs outputs = { { NULL }, { NULL } };

    if (nlhs > 1 || entry->n_in > RM_MAX_LEAVES || entry->n_out > RM_MAX_LEAVES) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: one output at most", entry->name);
    }
    rm_read_inputs(entry, prhs, &inputs);
    rm_make_outputs(entry, &inputs, &outputs);
    rm_compute(entry, &inputs, &outputs);

    if (entry->n_out == 1 && entry->out[0].field == NULL) {
        plhs[0] = outputs.array[0];
        return;
    }
    mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t i = 0; i < entry->n_out; i++) {
        rm_set_result(result, entry->out[i].group, entry->out[i].field, outputs.array[i]);
    }
    plhs[0] = result;
}

/* ---- functions with slice arguments ---- */

static const mxArray *rm_vfield(const mxArray *node, const char *field, const char *name)
{
    const mxArray *sub = (mxGetNumberOfElements(node) == 1U) ? mxGetField(node, 0, field) : NULL;
    if (sub == NULL) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: a struct argument lacks the field %s", name, field);
    }
    return sub;
}

/* Check a vector of real doubles (empty allowed); a complex one only when allowed. */
static const mxArray *rm_vector(const mxArray *node, int allow_complex, const char *name)
{
    const size_t rows = mxGetM(node);
    const size_t cols = mxGetN(node);
    const int shape_ok = mxGetNumberOfDimensions(node) == 2 && (rows <= 1U || cols <= 1U);
    if (!mxIsDouble(node) || mxIsSparse(node) || (mxIsComplex(node) && allow_complex == 0)
        || !shape_ok) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: a slice argument is not a real vector", name);
    }
    return node;
}

/* The item count of a part: a real vector, or with has_lo a struct whose field hi is one. */
static size_t rm_part_len(const mxArray *part, int has_lo, const char *name)
{
    const mxArray *node = (has_lo != 0 && mxIsStruct(part)) ? rm_vfield(part, "hi", name) : part;
    return mxGetNumberOfElements(rm_vector(node, 0, name));
}

static void rm_put(double *dst, size_t width, const double *src, size_t n)
{
    if (src != NULL) {
        for (size_t i = 0; i < n; i++) {
            dst[i * width] = src[i];
        }
    }
}

static const double *rm_checked(const mxArray *node, size_t n, const char *name)
{
    if (mxGetNumberOfElements(rm_vector(node, 0, name)) != n) {
        mexErrMsgIdAndTxt(RM_ID_LENGTH, "%s: the parts of a slice argument differ in length", name);
    }
    return mxGetPr(node);
}

/* Copy a real part (a vector, or with has_lo a struct hi, lo) to dst[0], dst[1]. */
static void rm_put_part(double *dst, size_t width, const mxArray *part, size_t n, int has_lo,
                        const char *name)
{
    if (has_lo != 0 && mxIsStruct(part)) {
        rm_put(dst, width, rm_checked(rm_vfield(part, "hi", name), n, name), n);
        rm_put(dst + 1, width, rm_checked(rm_vfield(part, "lo", name), n, name), n);
    } else {
        rm_put(dst, width, rm_checked(part, n, name), n);
    }
}

/* Fill a packed buffer from a plain complex array or from its parts. */
static void rm_fill(double *data, const mxArray *arg, const mxArray *first, const mxArray *second,
                    rm_kind kind, const char *name, size_t n)
{
    const size_t width = rm_width(kind);
    const int two_parts = (kind == RM_K_CPLX || kind == RM_K_SD) ? 1 : 0;
    const int has_lo = (kind == RM_K_DD || kind == RM_K_CPLX) ? 1 : 0;
    const size_t second_at = (kind == RM_K_CPLX) ? 2U : 1U;
    if (!mxIsStruct(arg) && two_parts != 0) {
        rm_put(data, width, mxGetPr(arg), n);
        rm_put(data + second_at, width, mxGetPi(arg), n);
        return;
    }
    rm_put_part(data, width, first, n, has_lo, name);
    if (second != NULL) {
        rm_put_part(data + second_at, width, second, n, has_lo, name);
    }
}

static void rm_pack(const mxArray *arg, rm_kind kind, const char *name, rm_vin *slot)
{
    const size_t width = rm_width(kind);
    const int two_parts = (kind == RM_K_CPLX || kind == RM_K_SD) ? 1 : 0;
    const int has_lo = (kind == RM_K_DD || kind == RM_K_CPLX) ? 1 : 0;
    const int by_struct = mxIsStruct(arg) ? 1 : 0;
    const mxArray *first = arg;
    const mxArray *second = NULL;
    if (by_struct != 0 && two_parts != 0) {
        first = rm_vfield(arg, "re", name);
        second = rm_vfield(arg, "im", name);
    } else if (by_struct != 0 && kind == RM_K_REAL) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: a slice argument is not a real vector", name);
    }
    const size_t n = (by_struct == 0 && two_parts != 0)
                         ? mxGetNumberOfElements(rm_vector(arg, 1, name))
                         : rm_part_len(first, has_lo, name);
    double *data = (n == 0U) ? NULL : (double *)mxCalloc(n * width, sizeof(double));
    if (data != NULL) {
        rm_fill(data, arg, first, second, kind, name, n);
    }
    slot->data = data;
    slot->len = n;
}

static void rm_pack_scalar(const mxArray *arg, rm_kind kind, const char *name, rm_vin *slot)
{
    if (!mxIsDouble(arg) || mxIsComplex(arg) || mxIsSparse(arg) || mxGetNumberOfElements(arg) != 1U) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: an argument is not a real scalar", name);
    }
    const double value = mxGetScalar(arg);
    if (kind == RM_K_COUNT) {
        rm_check_uint(value, name);
    } else if (!isfinite(value)
               || (kind == RM_K_I32
                   && !(value >= -2147483648.0 && value <= 2147483647.0 && value == floor(value)))) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: a scalar argument is not finite or not an integer",
                          name);
    }
    slot->num = value;
    slot->data = NULL;
    slot->len = 0U;
}

static mxArray *rm_column(const double *src, size_t len, size_t width, size_t offset)
{
    mxArray *column = mxCreateDoubleMatrix((mwSize)len, 1, mxREAL);
    double *dst = mxGetPr(column);
    for (size_t i = 0; i < len; i++) {
        dst[i] = src[i * width + offset];
    }
    return column;
}

static mxArray *rm_vresult(const rm_vout *slot)
{
    const size_t width = rm_width(slot->kind);
    const double *d = slot->data;
    const size_t n = slot->len;
    if (slot->kind == RM_K_REAL) {
        return rm_column(d, n, 1U, 0U);
    }
    mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
    if (slot->kind == RM_K_DD) {
        rm_set_result(result, NULL, "hi", rm_column(d, n, width, 0U));
        rm_set_result(result, NULL, "lo", rm_column(d, n, width, 1U));
    } else if (slot->kind == RM_K_CPLX) {
        rm_set_result(result, "re", "hi", rm_column(d, n, width, 0U));
        rm_set_result(result, "re", "lo", rm_column(d, n, width, 1U));
        rm_set_result(result, "im", "hi", rm_column(d, n, width, 2U));
        rm_set_result(result, "im", "lo", rm_column(d, n, width, 3U));
    } else {
        rm_set_result(result, NULL, "re", rm_column(d, n, width, 0U));
        rm_set_result(result, NULL, "im", rm_column(d, n, width, 1U));
        rm_set_result(result, NULL, "cov", rm_column(d, n, width, 2U));
    }
    return result;
}

static const rm_ventry *rm_vfind(const char *name)
{
    for (size_t i = 0; i < RM_VTABLE_LEN; i++) {
        if (strcmp(rm_vtable[i].name, name) == 0) {
            return &rm_vtable[i];
        }
    }
    return NULL;
}

static void rm_vrun(const rm_ventry *entry, int nlhs, mxArray *plhs[], const mxArray *prhs[])
{
    rm_vin in[RM_MAX_VARGS] = { { NULL, 0U, 0.0 } };
    rm_vout out[RM_MAX_VOUTS] = { { NULL, 0U, RM_K_REAL } };
    rm_xprecfft_detail detail;
    (void)memset(&detail, 0, sizeof detail);
    if (nlhs > (int)entry->n_out || entry->n_args > RM_MAX_VARGS || entry->n_out > RM_MAX_VOUTS) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: too many outputs", entry->name);
    }
    for (size_t i = 0; i < entry->n_args; i++) {
        if (entry->kinds[i] == RM_K_I32 || entry->kinds[i] == RM_K_DOUBLE
            || entry->kinds[i] == RM_K_COUNT) {
            rm_pack_scalar(prhs[i + 1U], entry->kinds[i], entry->name, &in[i]);
        } else {
            rm_pack(prhs[i + 1U], entry->kinds[i], entry->name, &in[i]);
        }
    }
    const int32_t status = entry->call(in, out, &detail);
    if (status != 0) {
        detail.name[sizeof detail.name - 1U] = 0;
        detail.reason[sizeof detail.reason - 1U] = 0;
        rm_raise(status, entry->name, &detail);
    }
    const size_t wanted = (nlhs > 1) ? (size_t)nlhs : 1U;
    for (size_t i = 0; i < wanted && i < entry->n_out; i++) {
        plhs[i] = rm_vresult(&out[i]);
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[RM_NAME_LEN] = { 0 };
    if (nrhs < 1 || !mxIsChar(prhs[0]) || mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "usage: ricemath_xprecfft_mex(name, arguments...)");
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(RM_MEX_VERSION);
        return;
    }
    if (strcmp(name, "functions") == 0) {
        mxArray *list = mxCreateCellMatrix((mwSize)(RM_TABLE_LEN + RM_VTABLE_LEN), 1);
        for (size_t i = 0; i < RM_TABLE_LEN; i++) {
            mxSetCell(list, (mwIndex)i, mxCreateString(rm_table[i].name));
        }
        for (size_t i = 0; i < RM_VTABLE_LEN; i++) {
            mxSetCell(list, (mwIndex)(RM_TABLE_LEN + i), mxCreateString(rm_vtable[i].name));
        }
        plhs[0] = list;
        return;
    }
    const rm_entry *entry = rm_find(name);
    const rm_ventry *ventry = rm_vfind(name);
    if (ventry != NULL) {
        if ((size_t)(nrhs - 1) != ventry->n_args) {
            mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: wrong number of arguments", name);
        }
        rm_vrun(ventry, nlhs, plhs, prhs);
    } else if (entry == NULL) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "unknown function %s", name);
    } else if ((size_t)(nrhs - 1) != entry->n_args) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: wrong number of arguments", name);
    } else {
        rm_run(entry, nlhs, plhs, prhs);
    }
}
