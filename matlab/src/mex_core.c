/* MATLAB/Octave gateway. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <stdbool.h>
#include <stdint.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_hx.h"
#include "ricemath_ht_hx_uncertain.h"
typedef struct {
    const char *name;
    const char *kinds;
    size_t outputs;
    const char *fields[3];
    int32_t (*call)(const double *, bool, double *, rm_hx_error_detail *);
} Binding;
typedef struct {
    const char *name;
    const char *kinds;
    size_t reals;
    size_t outputs;
    int32_t (*call)(const double *, const double *, const double *, const double *, double *,
                    double *, int32_t *, double *, rm_hx_error_detail *);
} UncertainBinding;
#include "ricemath_hthx_mex_table.h"
static double element(const mxArray *array, size_t index) {
    if (mxIsSingle(array)) { return (double)((const float *)mxGetData(array))[index]; }
    return ((const double *)mxGetData(array))[index];
}
static void store(const mxArray *array, size_t index, double value) {
    if (mxIsSingle(array)) { ((float *)mxGetData(array))[index] = (float)value; }
    else { ((double *)mxGetData(array))[index] = value; }
}
static bool inputs(const Binding *binding, int count, const mxArray *args[]) {
    if ((size_t)count != strlen(binding->kinds)) {
        mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Wrong argument count");
    }
    bool single = false;
    for (int i = 0; i < count; ++i) {
        if ((!mxIsSingle(args[i]) && !mxIsDouble(args[i])) ||
            mxIsComplex(args[i]) || mxIsSparse(args[i])) {
            mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Expected full real float arrays");
        }
        if (mxGetNumberOfDimensions(args[i]) != mxGetNumberOfDimensions(args[0]) ||
            memcmp(mxGetDimensions(args[i]), mxGetDimensions(args[0]),
                   (size_t)mxGetNumberOfDimensions(args[0]) * sizeof(mwSize)) != 0) {
            mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Use wrappers to broadcast inputs");
        }
        single = single || mxIsSingle(args[i]);
    }
    return single;
}
static mxArray *output(const Binding *binding, const mxArray *input, bool single) {
    const mwSize rank = mxGetNumberOfDimensions(input);
    const mxClassID kind = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    if (binding->fields[0] != NULL) {
        const char *fields[3] = {binding->fields[0], binding->fields[1], binding->fields[2]};
        mxArray *result = mxCreateStructMatrix(1, 1, (int)binding->outputs, fields);
        for (size_t i = 0; i < binding->outputs; ++i) {
            mxSetFieldByNumber(result, 0, (int)i,
                              mxCreateNumericArray(rank, mxGetDimensions(input), kind, mxREAL));
        }
        return result;
    }
    mwSize *dims = mxCalloc((size_t)rank + 1, sizeof(mwSize));
    memcpy(dims, mxGetDimensions(input), (size_t)rank * sizeof(mwSize));
    dims[rank] = (mwSize)binding->outputs;
    mxArray *result = mxCreateNumericArray(rank + (binding->outputs > 1 ? 1 : 0),
                                         dims, kind, mxREAL);
    mxFree(dims);
    return result;
}
static void check_integer(char kind, double value) {
            const double low = kind == 'I' ? (double)INT32_MIN : 0.0;
            const double high = kind == 'I' ? (double)INT32_MAX : (double)UINT32_MAX;
            if (kind != 'D' && (!isfinite(value) || value < low ||
                               value > high || trunc(value) != value)) {
                mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Integer argument out of range");
            }
}
static void evaluate(const Binding *binding, int count, const mxArray *args[], mxArray *result,
                     bool single) {
    const size_t length = mxGetNumberOfElements(args[0]);
    for (size_t index = 0; index < length; ++index) {
        double values[7] = {0};
        for (int i = 0; i < count; ++i) {
            values[i] = element(args[i], index);
            check_integer(binding->kinds[i], values[i]);
        }
        double values_out[3] = {0};
        rm_hx_error_detail detail = {0};
        const int32_t status = binding->call(values, single, values_out, &detail);
        if (status != 0) {
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:hthx:%s",
                           rm_hx_error_kind_name(status));
            mexErrMsgIdAndTxt(identifier, "%s: %s", detail.field, detail.reason);
        }
        for (size_t i = 0; i < binding->outputs; ++i) {
            const mxArray *array = binding->fields[0] != NULL ?
                             mxGetFieldByNumber(result, 0, (int)i) : result;
            store(array, binding->fields[0] != NULL ? index : index + i * length, values_out[i]);
        }
    }
}
static void fail(int32_t status, const rm_hx_error_detail *detail) {
    char identifier[96];
    (void)snprintf(identifier, sizeof(identifier), "ricemath:hthx:%s",
                   rm_hx_error_kind_name(status));
    mexErrMsgIdAndTxt(identifier, "%s: %s", detail->field, detail->reason);
}
static const double *real_vector(const mxArray *array, size_t count, const char *what) {
    if (!mxIsDouble(array) || mxIsComplex(array) || mxIsSparse(array) ||
        mxGetNumberOfElements(array) != count) {
        mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Bad %s argument", what);
    }
    return (const double *)mxGetData(array);
}
/* Arguments: name, plain non-real values, value, std_dev, correlation (empty for none).
   Outputs: value, std_dev, gradient (outputs by inputs), note. */
static void propagate(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char command[96];
    (void)mxGetString(prhs[1], command, sizeof(command));
    const size_t count = sizeof(uncertain_bindings) / sizeof(uncertain_bindings[0]);
    for (size_t i = 0; i < count; ++i) {
        const UncertainBinding *binding = &uncertain_bindings[i];
        if (strcmp(command, binding->name) != 0) { continue; }
        const size_t pre = strlen(binding->kinds);
        if (nrhs != 6 || nlhs > 4) {
            mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Wrong argument count");
        }
        const double *plain = real_vector(prhs[2], pre, "non-real");
        for (size_t k = 0; k < pre; ++k) { check_integer(binding->kinds[k], plain[k]); }
        const double *values = real_vector(prhs[3], binding->reals, "value");
        const double *spreads = real_vector(prhs[4], binding->reals, "std_dev");
        const double *corr = NULL;
        if (mxGetNumberOfElements(prhs[5]) != 0) {
            corr = real_vector(prhs[5], binding->reals * binding->reals, "correlation");
        }
        mxArray *ov = mxCreateDoubleMatrix(1, (mwSize)binding->outputs, mxREAL);
        mxArray *os = mxCreateDoubleMatrix(1, (mwSize)binding->outputs, mxREAL);
        mxArray *og = mxCreateDoubleMatrix((mwSize)binding->outputs, (mwSize)binding->reals, mxREAL);
        mxArray *on = mxCreateDoubleMatrix(1, (mwSize)binding->outputs, mxREAL);
        int32_t notes[4] = {0};
        double grad[4 * 6] = {0};
        rm_hx_error_detail detail = {0};
        const int32_t status = binding->call(plain, values, spreads, corr, mxGetPr(ov),
                                             mxGetPr(os), notes, grad, &detail);
        if (status != 0) { fail(status, &detail); }
        for (size_t o = 0; o < binding->outputs; ++o) {
            mxGetPr(on)[o] = (double)notes[o];
            for (size_t r = 0; r < binding->reals; ++r) {
                mxGetPr(og)[r * binding->outputs + o] = grad[o * binding->reals + r];
            }
        }
        plhs[0] = ov;
        plhs[1] = os;
        plhs[2] = og;
        plhs[3] = on;
        return;
    }
    mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Unknown function: %s", command);
}
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    if (nrhs >= 2 && mxIsChar(prhs[0]) && mxIsChar(prhs[1])) {
        char kind[16];
        (void)mxGetString(prhs[0], kind, sizeof(kind));
        if (strcmp(kind, "propagate") == 0) { propagate(nlhs, plhs, nrhs, prhs); return; }
    }
    if (nrhs == 2 && mxIsChar(prhs[0]) && mxIsDouble(prhs[1]) && nlhs <= 1) {
        char kind[16];
        (void)mxGetString(prhs[0], kind, sizeof(kind));
        if (strcmp(kind, "note_text") == 0) {
            plhs[0] = mxCreateString(rm_ht_hx_note_text((int32_t)mxGetScalar(prhs[1])));
            return;
        }
    }
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) || mxGetNumberOfElements(prhs[0]) > 95) {
        mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Expected command and at most one output");
    }
    char command[96];
    (void)mxGetString(prhs[0], command, sizeof(command));
    if (nrhs == 1 && strcmp(command, "version") == 0) {
        plhs[0] = mxCreateString(rm_hx_version());
        return;
    }
    const size_t count = sizeof(bindings) / sizeof(bindings[0]);
    if (nrhs == 1 && strcmp(command, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix((mwSize)count, 1);
        for (size_t i = 0; i < count; ++i) { mxSetCell(plhs[0], (mwIndex)i, mxCreateString(bindings[i].name)); }
        return;
    }
    for (size_t i = 0; i < count; ++i) {
        if (strcmp(command, bindings[i].name) == 0) {
            const bool single = inputs(&bindings[i], nrhs - 1, prhs + 1);
            plhs[0] = output(&bindings[i], prhs[1], single);
            evaluate(&bindings[i], nrhs - 1, prhs + 1, plhs[0], single);
            return;
        }
    }
    mexErrMsgIdAndTxt("ricemath:hthx:invalid_input", "Unknown function: %s", command);
}
