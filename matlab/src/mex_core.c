/* MATLAB/Octave gateway. Copyright (c) 2026 Kevin J. Rice */
#include <mex.h>
#include <stdbool.h>
#include <stdint.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "ricemath_hx.h"
typedef struct {
    const char *name;
    const char *kinds;
    size_t outputs;
    const char *fields[3];
    int32_t (*call)(const double *, bool, double *, rm_hx_error_detail *);
} Binding;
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
void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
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
