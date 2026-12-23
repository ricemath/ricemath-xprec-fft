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
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), ndim * sizeof(mwSize)) == 0;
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

static void rm_run(const rm_entry *entry, int nlhs, mxArray *plhs[], const mxArray *prhs[])
{
    const double *data[RM_MAX_LEAVES] = { NULL };
    size_t numel[RM_MAX_LEAVES] = { 0 };
    double *out_data[RM_MAX_LEAVES] = { NULL };
    mxArray *out_array[RM_MAX_LEAVES] = { NULL };
    const mxArray *shape = NULL;
    size_t count = 1;

    if (nlhs > 1 || entry->n_in > RM_MAX_LEAVES || entry->n_out > RM_MAX_LEAVES) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: one output at most", entry->name);
    }
    for (size_t i = 0; i < entry->n_in; i++) {
        const mxArray *node = rm_leaf_array(prhs[entry->in[i].arg + 1U], &entry->in[i], entry->name);
        data[i] = mxGetPr(node);
        numel[i] = mxGetNumberOfElements(node);
        if (numel[i] == 1) {
            continue;
        }
        if (shape != NULL && (numel[i] != count || !rm_same_dims(shape, node))) {
            mexErrMsgIdAndTxt(RM_ID_LENGTH, "%s: the arrays have different sizes", entry->name);
        }
        shape = node;
        count = numel[i];
    }

    const mwSize unit_dims[2] = { 1, 1 };
    const mwSize ndim = (shape != NULL) ? mxGetNumberOfDimensions(shape) : 2;
    const mwSize *dims = (shape != NULL) ? mxGetDimensions(shape) : unit_dims;
    for (size_t i = 0; i < entry->n_out; i++) {
        out_array[i] = mxCreateNumericArray(ndim, dims, mxDOUBLE_CLASS, mxREAL);
        out_data[i] = mxGetPr(out_array[i]);
    }

    for (size_t e = 0; e < count; e++) {
        double in[RM_MAX_LEAVES] = { 0 };
        double out[RM_MAX_LEAVES] = { 0 };
        rm_xprecfft_detail detail;
        (void)memset(&detail, 0, sizeof detail);
        for (size_t i = 0; i < entry->n_in; i++) {
            in[i] = data[i][(numel[i] == 1) ? 0U : e];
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
            out_data[i][e] = out[i];
        }
    }

    if (entry->n_out == 1 && entry->out[0].field == NULL) {
        plhs[0] = out_array[0];
        return;
    }
    mxArray *result = mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t i = 0; i < entry->n_out; i++) {
        rm_set_result(result, entry->out[i].group, entry->out[i].field, out_array[i]);
    }
    plhs[0] = result;
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]);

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
        mxArray *list = mxCreateCellMatrix((mwSize)RM_TABLE_LEN, 1);
        for (size_t i = 0; i < RM_TABLE_LEN; i++) {
            mxSetCell(list, (mwIndex)i, mxCreateString(rm_table[i].name));
        }
        plhs[0] = list;
        return;
    }
    const rm_entry *entry = rm_find(name);
    if (entry == NULL) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "unknown function %s", name);
    }
    if ((size_t)(nrhs - 1) != entry->n_args) {
        mexErrMsgIdAndTxt(RM_ID_INVALID, "%s: wrong number of arguments", name);
    }
    rm_run(entry, nlhs, plhs, prhs);
}
