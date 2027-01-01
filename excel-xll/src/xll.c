/* Excel XLL over the ricemath hx static library. Copyright (c) 2026 Kevin J. Rice */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <math.h>
#include <string.h>
#include "ricemath_hx.h"
#include "ricemath_ht_hx_uncertain.h"
#include "xll_abi.h"
typedef int(__stdcall *xll_md_fn)(int, int, XLOPER12 **, XLOPER12 *);
typedef struct xll_row {
    const char *proc;
    const char *type_text;
    const char *xl_name;
    const char *args;
    const char *summary;
    const char *help[12];
} xll_row;
enum { xll_slots = 20, xll_chars = 192, xll_reg_max = 128 };
static xll_md_fn g_md;
static double g_ids[xll_reg_max];
static int g_id_count;
static _Thread_local XLOPER12 g_result;
static _Thread_local XLOPER12 g_info;
static _Thread_local XCHAR g_version_text[xll_chars];
static _Thread_local XCHAR g_info_text[32];
#define TEXT_BB "QBB$"
#define TEXT_B_peak "QB$"
#define TEXT_B "QB$"
#define TEXT_BBU "QBBB$"
#define TEXT_BU "QBB$"
#define TEXT_IUBB "QBBBB$"
#define TEXT_BBBB "QBBBB$"
#define TEXT_BBBB_pair "QBBBB$"
#define TEXT_IUBBBB "QBBBBBB$"
#define TEXT_IUBBBBB "QBBBBBBB$"
#define TEXT_BBBBBB_pair "QBBBBBB$"
#define TEXT_IUBBBBB_rating "QBBBBBBB$"
static const xll_row g_rows[] = {
    {"xll_version", "Q$", "HX.VERSION", "", "Version of the linked C library.", {NULL}},
#define XLL_UDF(name, id, shape, summary, args, ...) \
    {"xll_" #name, TEXT_##shape, "HX." #id, args, summary, {__VA_ARGS__}},
#include "udf_list.h"
#undef XLL_UDF
#define XLL_UDFU(name, id, kind, nreal, nout, type_text, params, argv, summary, args, ...) \
    {"xll_" #name "_u", type_text, "HX." #id "_U", args, summary, {__VA_ARGS__}},
#include "udf_u_list.h"
#undef XLL_UDFU
};
__declspec(dllexport) XLOPER12 *__stdcall xll_version(void);
__declspec(dllexport) int __stdcall xlAutoOpen(void);
__declspec(dllexport) int __stdcall xlAutoClose(void);
__declspec(dllexport) XLOPER12 *__stdcall xlAddInManagerInfo12(XLOPER12 *action);
static int bind_md(void) {
    HMODULE module = GetModuleHandleW(NULL);
    FARPROC proc;
    if (module == NULL) {
        return 0;
    }
    proc = GetProcAddress(module, "MdCallBack12");
    if (proc == NULL) {
        return 0;
    }
    memcpy((void *)&g_md, (const void *)&proc, sizeof g_md);
    return 1;
}
static int excel12v(int xlfn, XLOPER12 *result, int count, XLOPER12 **opers) {
    if (g_md == NULL) {
        return xlretFailed;
    }
    return g_md(xlfn, count, opers, result);
}
/* Bounded copy: msvcrt under wine has no strnlen. */
static int set_text(XLOPER12 *op, XCHAR *buf, size_t cap, const char *text) {
    size_t n = 0;
    size_t i;
    if (op == NULL || buf == NULL || text == NULL || cap < 2) {
        return 0;
    }
    while (text[n] != '\0') {
        n++;
        if (n >= cap) {
            return 0;
        }
    }
    if (n > 32767) {
        return 0;
    }
    buf[0] = (XCHAR)n;
    for (i = 0; i < n; i++) {
        if (i + 1 >= cap) {
            return 0;
        }
        buf[i + 1] = (XCHAR)(unsigned char)text[i];
    }
    memset(op, 0, sizeof *op);
    op->xltype = xltypeStr;
    op->val.str = buf;
    return 1;
}
__declspec(dllexport) XLOPER12 *__stdcall xll_version(void) {
    if (set_text(&g_result, g_version_text,
                 sizeof g_version_text / sizeof g_version_text[0], rm_hx_version()) == 0) {
        g_result.xltype = xltypeErr;
        g_result.val.err = xlerrValue;
    }
    return &g_result;
}
static int register_row(XLOPER12 *module, const xll_row *row, double *id_out) {
    XCHAR bufs[xll_slots][xll_chars];
    XLOPER12 ops[xll_slots];
    XLOPER12 macro_type;
    XLOPER12 result;
    XLOPER12 *list[22];
    const char *texts[xll_slots];
    size_t slot;
    int rc;
    memset(&macro_type, 0, sizeof macro_type);
    memset(&result, 0, sizeof result);
    macro_type.xltype = xltypeNum;
    macro_type.val.num = 1.0;
    texts[0] = row->proc;
    texts[1] = row->type_text;
    texts[2] = row->xl_name;
    texts[3] = row->args;
    texts[4] = "ricemath hx";
    texts[5] = "";
    texts[6] = "";
    texts[7] = row->summary;
    for (slot = 0; slot < 12; ++slot) { texts[8 + slot] = row->help[slot] != NULL ? row->help[slot] : ""; }
    for (slot = 0; slot < xll_slots; slot++) {
        if (set_text(&ops[slot], bufs[slot], xll_chars, texts[slot]) == 0) {
            return 0;
        }
    }
    list[0] = module;
    list[1] = &ops[0];
    list[2] = &ops[1];
    list[3] = &ops[2];
    list[4] = &ops[3];
    list[5] = &macro_type;
    list[6] = &ops[4];
    list[7] = &ops[5];
    list[8] = &ops[6];
    list[9] = &ops[7];
    for (slot = 8; slot < xll_slots; ++slot) { list[slot + 2] = &ops[slot]; }
    rc = excel12v(xlfRegister, &result, (int)strlen(row->type_text) + 8, list);
    if (rc != xlretSuccess || (result.xltype & xltypeMask) != xltypeNum) {
        return 0;
    }
    *id_out = result.val.num;
    return 1;
}
static void free_oper(XLOPER12 *op) {
    XLOPER12 result;
    XLOPER12 *arg = op;
    memset(&result, 0, sizeof result);
    (void)excel12v(xlFree, &result, 1, &arg);
}
__declspec(dllexport) int __stdcall xlAutoOpen(void) {
    XLOPER12 name;
    size_t row;
    size_t count = sizeof g_rows / sizeof g_rows[0];
    memset(&name, 0, sizeof name);
    g_id_count = 0;
    if (bind_md() == 0) {
        return 0;
    }
    if (excel12v(xlGetName, &name, 0, NULL) != xlretSuccess) {
        return 0;
    }
    if ((name.xltype & xltypeMask) != xltypeStr || name.val.str == NULL) {
        return 0;
    }
    for (row = 0; row < count; row++) {
        double id = 0.0;
        if (register_row(&name, &g_rows[row], &id) == 0) {
            free_oper(&name);
            return 0;
        }
        if (g_id_count >= 0 && g_id_count < xll_reg_max) {
            g_ids[g_id_count] = id;
            g_id_count++;
        }
    }
    free_oper(&name);
    return 1;
}
__declspec(dllexport) int __stdcall xlAutoClose(void) {
    int i;
    for (i = 0; i < g_id_count && i < xll_reg_max; i++) {
        XLOPER12 id;
        XLOPER12 result;
        XLOPER12 *arg;
        memset(&id, 0, sizeof id);
        memset(&result, 0, sizeof result);
        id.xltype = xltypeNum;
        id.val.num = g_ids[i];
        arg = &id;
        (void)excel12v(xlfUnregister, &result, 1, &arg);
    }
    g_id_count = 0;
    return 1;
}
__declspec(dllexport) XLOPER12 *__stdcall xlAddInManagerInfo12(XLOPER12 *action) {
    XLOPER12 wanted;
    XLOPER12 coerced;
    XLOPER12 *opers[2];
    memset(&g_info, 0, sizeof g_info);
    memset(&wanted, 0, sizeof wanted);
    memset(&coerced, 0, sizeof coerced);
    wanted.xltype = xltypeInt;
    wanted.val.w = (int32_t)xltypeInt;
    opers[0] = action;
    opers[1] = &wanted;
    if (action != NULL && excel12v(xlCoerce, &coerced, 2, opers) == xlretSuccess &&
        (coerced.xltype & xltypeMask) == xltypeInt && coerced.val.w == 1 &&
        set_text(&g_info, g_info_text, sizeof g_info_text / sizeof g_info_text[0], "ricemath hx") != 0) {
        return &g_info;
    }
    g_info.xltype = xltypeErr;
    g_info.val.err = xlerrValue;
    return &g_info;
}
/* Integer checks precede every conversion, including NaN and infinity. */
static int checked_uint(double value) {
    return value >= 0.0 && value <= 4294967295.0 && (double)(uint32_t)value == value;
}
static XLOPER12 *finish(int32_t status, const double *values, size_t count) {
    static _Thread_local XLOPER12 cells[3];
    int32_t kind = rm_hx_error_kind(status);
    memset(&g_result, 0, sizeof g_result);
    if (status != RM_HX_OK) {
        g_result.xltype = xltypeErr;
        g_result.val.err = (kind == RM_HX_INVALID_INPUT || kind == RM_HX_NO_VALUE) ? xlerrNum : xlerrValue;
    } else if (count == 1) {
        g_result.xltype = xltypeNum; g_result.val.num = values[0];
    } else {
        for (size_t i = 0; i < count; ++i) { memset(&cells[i], 0, sizeof cells[i]); cells[i].xltype = xltypeNum; cells[i].val.num = values[i]; }
        g_result.xltype = xltypeMulti; g_result.val.array.lparray = cells;
        g_result.val.array.rows = 1; g_result.val.array.columns = (int32_t)count;
    }
    return &g_result;
}
#define EXPAND(...) __VA_ARGS__
#define SCALAR(shape, signature, arguments, valid) \
    typedef int32_t (*fn_##shape)(EXPAND signature, double *, rm_hx_error_detail *); \
    static XLOPER12 *call_##shape(fn_##shape fn, PARAMS_##shape) { \
        double out = 0; int32_t status; \
        if (!(valid)) { return finish(RM_HX_INVALID_INPUT, NULL, 0); } \
        status = fn(EXPAND arguments, &out, NULL); return finish(status, &out, 1); \
    }
#define PARAMS_BB double a0, double a1
#define ARGS_BB a0, a1
SCALAR(BB, (double, double), (a0, a1), 1)
#define PARAMS_B_peak double a0
#define ARGS_B_peak a0
typedef int32_t (*fn_B_peak)(double, rm_hx_peak *, rm_hx_error_detail *);
static XLOPER12 *call_B_peak(fn_B_peak fn, PARAMS_B_peak) {
    rm_hx_peak out = {0}; int32_t status;
    status = fn(a0, &out, NULL);
    { const double values[] = {out.ntu, out.effectiveness}; return finish(status, values, 2); }
}
#define PARAMS_B double a0
#define ARGS_B a0
SCALAR(B, (double), (a0), 1)
#define PARAMS_BBU double a0, double a1, double a2
#define ARGS_BBU a0, a1, a2
SCALAR(BBU, (double, double, uint32_t), (a0, a1, (uint32_t)a2), checked_uint(a2))
#define PARAMS_BU double a0, double a1
#define ARGS_BU a0, a1
SCALAR(BU, (double, uint32_t), (a0, (uint32_t)a1), checked_uint(a1))
#define PARAMS_IUBB double a0, double a1, double a2, double a3
#define ARGS_IUBB a0, a1, a2, a3
SCALAR(IUBB, (int32_t, uint32_t, double, double), ((int32_t)a0, (uint32_t)a1, a2, a3), (checked_uint(a0) && a0 <= 6.0) && checked_uint(a1))
#define PARAMS_BBBB double a0, double a1, double a2, double a3
#define ARGS_BBBB a0, a1, a2, a3
SCALAR(BBBB, (double, double, double, double), (a0, a1, a2, a3), 1)
#define PARAMS_BBBB_pair double a0, double a1, double a2, double a3
#define ARGS_BBBB_pair a0, a1, a2, a3
typedef int32_t (*fn_BBBB_pair)(double, double, double, double, double *, rm_hx_error_detail *);
static XLOPER12 *call_BBBB_pair(fn_BBBB_pair fn, PARAMS_BBBB_pair) {
    double out[2] = {0}; int32_t status;
    status = fn(a0, a1, a2, a3, out, NULL);
    return finish(status, out, 2);
}
#define PARAMS_IUBBBB double a0, double a1, double a2, double a3, double a4, double a5
#define ARGS_IUBBBB a0, a1, a2, a3, a4, a5
SCALAR(IUBBBB, (int32_t, uint32_t, double, double, double, double), ((int32_t)a0, (uint32_t)a1, a2, a3, a4, a5), (checked_uint(a0) && a0 <= 6.0) && checked_uint(a1))
#define PARAMS_IUBBBBB double a0, double a1, double a2, double a3, double a4, double a5, double a6
#define ARGS_IUBBBBB a0, a1, a2, a3, a4, a5, a6
SCALAR(IUBBBBB, (int32_t, uint32_t, double, double, double, double, double), ((int32_t)a0, (uint32_t)a1, a2, a3, a4, a5, a6), (checked_uint(a0) && a0 <= 6.0) && checked_uint(a1))
#define PARAMS_BBBBBB_pair double a0, double a1, double a2, double a3, double a4, double a5
#define ARGS_BBBBBB_pair a0, a1, a2, a3, a4, a5
typedef int32_t (*fn_BBBBBB_pair)(double, double, double, double, double, double, double *, rm_hx_error_detail *);
static XLOPER12 *call_BBBBBB_pair(fn_BBBBBB_pair fn, PARAMS_BBBBBB_pair) {
    double out[2] = {0}; int32_t status;
    status = fn(a0, a1, a2, a3, a4, a5, out, NULL);
    return finish(status, out, 2);
}
#define PARAMS_IUBBBBB_rating double a0, double a1, double a2, double a3, double a4, double a5, double a6
#define ARGS_IUBBBBB_rating a0, a1, a2, a3, a4, a5, a6
typedef int32_t (*fn_IUBBBBB_rating)(int32_t, uint32_t, double, double, double, double, double, rm_hx_rating *, rm_hx_error_detail *);
static XLOPER12 *call_IUBBBBB_rating(fn_IUBBBBB_rating fn, PARAMS_IUBBBBB_rating) {
    rm_hx_rating out = {0}; int32_t status;
    if (!((checked_uint(a0) && a0 <= 6.0) && checked_uint(a1))) { return finish(RM_HX_INVALID_INPUT, NULL, 0); }
    status = fn((int32_t)a0, (uint32_t)a1, a2, a3, a4, a5, a6, &out, NULL);
    { const double values[] = {out.duty, out.t_hot_out, out.t_cold_out}; return finish(status, values, 3); }
}
#define XLL_UDF(name, id, shape, summary, args, ...) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(PARAMS_##shape); \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(PARAMS_##shape) { return call_##shape(rm_hx_##name, ARGS_##shape); }
#include "udf_list.h"
#undef XLL_UDF
/* Uncertain forms: every real input is followed by its standard deviation; the result has one row
 * for each output with the value, the standard deviation and the note code of the C library. */
enum { u_max_in = 6, u_max_out = 3 };
typedef int32_t (*fn_u_P)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_hx_error_detail *);
typedef int32_t (*fn_u_A)(int32_t, uint32_t, const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_hx_error_detail *);
typedef int32_t (*fn_u_T)(const double *, const double *, const double *, uint32_t, double *, double *, int32_t *, double *, rm_hx_error_detail *);
static XLOPER12 *finish_u(int32_t status, const double *value, const double *std_dev, const int32_t *note, size_t count) {
    static _Thread_local XLOPER12 cells[3 * u_max_out];
    if (status != RM_HX_OK) { return finish(status, NULL, 0); }
    memset(&g_result, 0, sizeof g_result);
    for (size_t i = 0; i < count; ++i) {
        const double row[3] = {value[i], std_dev[i], (double)note[i]};
        for (size_t j = 0; j < 3; ++j) {
            XLOPER12 *cell = &cells[3 * i + j];
            memset(cell, 0, sizeof *cell);
            if (isnan(row[j])) { cell->xltype = xltypeErr; cell->val.err = xlerrNum; }
            else { cell->xltype = xltypeNum; cell->val.num = row[j]; }
        }
    }
    g_result.xltype = xltypeMulti; g_result.val.array.lparray = cells;
    g_result.val.array.rows = (int32_t)count; g_result.val.array.columns = 3;
    return &g_result;
}
static void split_pairs(const double *a, size_t count, double *value, double *std_dev) {
    for (size_t i = 0; i < count; ++i) { value[i] = a[2 * i]; std_dev[i] = a[2 * i + 1]; }
}
static XLOPER12 *call_u_P(fn_u_P fn, size_t nin, size_t nout, const double *a) {
    double v[u_max_in]; double s[u_max_in]; double ov[u_max_out] = {0}; double os[u_max_out] = {0}; int32_t on[u_max_out] = {0};
    int32_t status;
    split_pairs(a, nin, v, s);
    status = fn(v, s, NULL, ov, os, on, NULL, NULL);
    return finish_u(status, ov, os, on, nout);
}
static XLOPER12 *call_u_A(fn_u_A fn, size_t nin, size_t nout, const double *a) {
    double v[u_max_in]; double s[u_max_in]; double ov[u_max_out] = {0}; double os[u_max_out] = {0}; int32_t on[u_max_out] = {0};
    int32_t status;
    if (!((checked_uint(a[0]) && a[0] <= 6.0) && checked_uint(a[1]))) { return finish(RM_HX_INVALID_INPUT, NULL, 0); }
    split_pairs(a + 2, nin, v, s);
    status = fn((int32_t)a[0], (uint32_t)a[1], v, s, NULL, ov, os, on, NULL, NULL);
    return finish_u(status, ov, os, on, nout);
}
static XLOPER12 *call_u_T(fn_u_T fn, size_t nin, size_t nout, const double *a) {
    double v[u_max_in]; double s[u_max_in]; double ov[u_max_out] = {0}; double os[u_max_out] = {0}; int32_t on[u_max_out] = {0};
    int32_t status;
    if (!checked_uint(a[2 * nin])) { return finish(RM_HX_INVALID_INPUT, NULL, 0); }
    split_pairs(a, nin, v, s);
    status = fn(v, s, NULL, (uint32_t)a[2 * nin], ov, os, on, NULL, NULL);
    return finish_u(status, ov, os, on, nout);
}
#define XLL_UDFU(name, id, kind, nreal, nout, type_text, params, argv, ...) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name##_u(EXPAND params); \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name##_u(EXPAND params) { \
        const double a[] = {EXPAND argv}; \
        return call_u_##kind(rm_hx_##name##_propagate, nreal, nout, a); \
    }
#include "udf_u_list.h"
#undef XLL_UDFU
