/* Excel XLL over the ricemath hx static library. Copyright (c) 2026 Kevin J. Rice */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <string.h>
#include "ricemath_hx.h"
#include "xll_abi.h"
typedef int32_t (*xll_bb_fn)(double, double, double *, rm_hx_error_detail *);
typedef int(__stdcall *xll_md_fn)(int, int, XLOPER12 **, XLOPER12 *);
typedef struct xll_row {
    const char *proc;
    const char *type_text;
    const char *xl_name;
    const char *args;
    const char *summary;
    const char *help1;
    const char *help2;
} xll_row;
enum { xll_slots = 10, xll_chars = 192, xll_reg_max = 8 };
static xll_md_fn g_md;
static double g_ids[xll_reg_max];
static int g_id_count;
static _Thread_local XLOPER12 g_result;
static _Thread_local XLOPER12 g_info;
static _Thread_local XCHAR g_info_text[32];
static const xll_row g_rows[] = {
#define XLL_UDF(name, id, shape, summary, a1, a1h, a2, a2h) \
    {"xll_" #name, "Q" #shape "$", "HX." #id, a1 "," a2, summary, a1h, a2h},
#include "udf_list.h"
#undef XLL_UDF
};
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
    g_md = (xll_md_fn)proc;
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
static int register_row(XLOPER12 *module, const xll_row *row, double *id_out) {
    XCHAR bufs[xll_slots][xll_chars];
    XLOPER12 ops[xll_slots];
    XLOPER12 macro_type;
    XLOPER12 result;
    XLOPER12 *list[12];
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
    texts[8] = row->help1;
    texts[9] = row->help2;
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
    list[10] = &ops[8];
    list[11] = &ops[9];
    rc = excel12v(xlfRegister, &result, 12, list);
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
    if (bind_md() == 0 || count > xll_reg_max) {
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
static XLOPER12 *call_BB(xll_bb_fn fn, double a, double b) {
    rm_hx_error_detail detail;
    double out = 0.0;
    int32_t status;
    int32_t kind;
    memset(&detail, 0, sizeof detail);
    memset(&g_result, 0, sizeof g_result);
    status = fn(a, b, &out, &detail);
    if (status == RM_HX_OK) {
        g_result.xltype = xltypeNum;
        g_result.val.num = out;
        return &g_result;
    }
    kind = rm_hx_error_kind(status);
    g_result.xltype = xltypeErr;
    g_result.val.err = (kind == RM_HX_INVALID_INPUT || kind == RM_HX_NO_VALUE) ? xlerrNum : xlerrValue;
    return &g_result;
}
#define XLL_UDF(name, id, shape, summary, a1, a1h, a2, a2h) \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a, double b); \
    __declspec(dllexport) XLOPER12 *__stdcall xll_##name(double a, double b) { return call_##shape(rm_hx_##name, a, b); }
#include "udf_list.h"
#undef XLL_UDF
