/* Fixture results are native-call bits, not hand-entered reference values. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <inttypes.h>
#include "xll_abi.h"
#include "ricemath_hx.h"
#include "ricemath_ht_hx_uncertain.h"
int replay(HMODULE module, const char *path);
int equal_result(const XLOPER12 *got, const double *want, size_t count, int status);
XLOPER12 *invoke(FARPROC proc, size_t count, const double *a);
static const unsigned char arities[] = {2,2,2,2,2,1,2,2,2,2,2,2,1,3,2,4,2,4,4,4,6,7,3,3,3,3,3,3,2,2,1,6,6,4,7,4,7};
static const char *const names[] = {
"crossflow_cmax_mixed_effectiveness", "crossflow_cmin_mixed_effectiveness", "crossflow_both_mixed_effectiveness", "crossflow_cmax_mixed_ntu", 
"crossflow_cmin_mixed_ntu", "crossflow_both_mixed_peak", "crossflow_both_mixed_ntu", "crossflow_unmixed_effectiveness", 
"crossflow_unmixed_effectiveness_approx", "crossflow_unmixed_ntu", "counterflow_ntu", "parallel_flow_ntu", 
"phase_change_ntu", "shell_tube_correction_factor", "shell_tube_max_p", "correction_factor", 
"log_mean_temperature_difference", "counterflow_lmtd", "parallel_flow_lmtd", "p_and_r", 
"mean_temperature_difference", "ua_from_temperatures", "shell_tube_effectiveness", "shell_tube_ntu", 
"series_counterflow_effectiveness", "series_counterflow_unit_effectiveness", "series_parallel_effectiveness", "series_parallel_unit_effectiveness", 
"counterflow_effectiveness", "parallel_flow_effectiveness", "phase_change_effectiveness", "counterflow_temperatures_at", 
"parallel_flow_temperatures_at", "effectiveness", "rate", "ntu", 
"size_ua", };
XLOPER12 *invoke(FARPROC proc, size_t count, const double *a) {
    switch (count) {
    case 1: { XLOPER12 *(__stdcall *fn)(double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0]); }
    case 2: { XLOPER12 *(__stdcall *fn)(double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1]); }
    case 3: { XLOPER12 *(__stdcall *fn)(double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2]); }
    case 4: { XLOPER12 *(__stdcall *fn)(double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3]); }
    case 5: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4]); }
    case 6: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5]); }
    case 7: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5],a[6]); }
    case 8: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7]); }
    case 9: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7],a[8]); }
    case 10: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7],a[8],a[9]); }
    case 11: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7],a[8],a[9],a[10]); }
    case 12: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double,double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5],a[6],a[7],a[8],a[9],a[10],a[11]); }
    default: return NULL;
    }
}
static int decode(char *text, double *values, size_t *count) {
    const char *part = NULL;
    *count = 0;
    if (strcmp(text, "-") == 0) { return 1; }
    for (part = strtok(text, ","); part != NULL; part = strtok(NULL, ",")) {
        char *end = NULL;
        uint64_t bits;
        if (*count == 8 || strlen(part) != 16 || strspn(part, "0123456789abcdef") != 16) { return 0; }
        bits = strtoull(part, &end, 16);
        if (*end != '\0') { return 0; }
        memcpy(&values[(*count)++], &bits, sizeof bits);
    }
    return *count != 0;
}
static int same_bits(double a, double b) {
    uint64_t x; uint64_t y;
    memcpy(&x, &a, sizeof x); memcpy(&y, &b, sizeof y);
    return x == y;
}
int equal_result(const XLOPER12 *got, const double *want, size_t count, int status) {
    size_t i;
    if (got == NULL) { return 0; }
    if (status != 0) {
        int kind = status % 256;
        return got->xltype == xltypeErr && got->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue);
    }
    if (count == 1) { return got->xltype == xltypeNum && same_bits(got->val.num, want[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)count || got->val.array.lparray == NULL) { return 0; }
    for (i = 0; i < count; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || !same_bits(cell->val.num, want[i])) { return 0; }
    }
    return count != 0;
}
static int decimal(const char *text, unsigned long *value) {
    char *end = NULL;
    if (*text == '\0' || strspn(text, "0123456789") != strlen(text) || strlen(text) > 10) { return 0; }
    *value = strtoul(text, &end, 10);
    return *end == '\0';
}
static int native_equal(unsigned long function, const double *a, const double *want, size_t count) {
    double values[3] = {0}; int32_t status;
    if (count == 0 || count > 3) { return 0; }
    switch (function) {
    case 0: { status = rm_hx_crossflow_cmax_mixed_effectiveness(a[0], a[1], values, NULL); break; }
    case 1: { status = rm_hx_crossflow_cmin_mixed_effectiveness(a[0], a[1], values, NULL); break; }
    case 2: { status = rm_hx_crossflow_both_mixed_effectiveness(a[0], a[1], values, NULL); break; }
    case 3: { status = rm_hx_crossflow_cmax_mixed_ntu(a[0], a[1], values, NULL); break; }
    case 4: { status = rm_hx_crossflow_cmin_mixed_ntu(a[0], a[1], values, NULL); break; }
    case 5: { rm_hx_peak value = {0}; status = rm_hx_crossflow_both_mixed_peak(a[0], &value, NULL); values[0] = value.ntu; values[1] = value.effectiveness;  break; }
    case 6: { status = rm_hx_crossflow_both_mixed_ntu(a[0], a[1], values, NULL); break; }
    case 7: { status = rm_hx_crossflow_unmixed_effectiveness(a[0], a[1], values, NULL); break; }
    case 8: { status = rm_hx_crossflow_unmixed_effectiveness_approx(a[0], a[1], values, NULL); break; }
    case 9: { status = rm_hx_crossflow_unmixed_ntu(a[0], a[1], values, NULL); break; }
    case 10: { status = rm_hx_counterflow_ntu(a[0], a[1], values, NULL); break; }
    case 11: { status = rm_hx_parallel_flow_ntu(a[0], a[1], values, NULL); break; }
    case 12: { status = rm_hx_phase_change_ntu(a[0], values, NULL); break; }
    case 13: { status = rm_hx_shell_tube_correction_factor(a[0], a[1], (uint32_t)a[2], values, NULL); break; }
    case 14: { status = rm_hx_shell_tube_max_p(a[0], (uint32_t)a[1], values, NULL); break; }
    case 15: { status = rm_hx_correction_factor((int32_t)a[0], (uint32_t)a[1], a[2], a[3], values, NULL); break; }
    case 16: { status = rm_hx_log_mean_temperature_difference(a[0], a[1], values, NULL); break; }
    case 17: { status = rm_hx_counterflow_lmtd(a[0], a[1], a[2], a[3], values, NULL); break; }
    case 18: { status = rm_hx_parallel_flow_lmtd(a[0], a[1], a[2], a[3], values, NULL); break; }
    case 19: { status = rm_hx_p_and_r(a[0], a[1], a[2], a[3], values, NULL); break; }
    case 20: { status = rm_hx_mean_temperature_difference((int32_t)a[0], (uint32_t)a[1], a[2], a[3], a[4], a[5], values, NULL); break; }
    case 21: { status = rm_hx_ua_from_temperatures((int32_t)a[0], (uint32_t)a[1], a[2], a[3], a[4], a[5], a[6], values, NULL); break; }
    case 22: { status = rm_hx_shell_tube_effectiveness(a[0], a[1], (uint32_t)a[2], values, NULL); break; }
    case 23: { status = rm_hx_shell_tube_ntu(a[0], a[1], (uint32_t)a[2], values, NULL); break; }
    case 24: { status = rm_hx_series_counterflow_effectiveness(a[0], a[1], (uint32_t)a[2], values, NULL); break; }
    case 25: { status = rm_hx_series_counterflow_unit_effectiveness(a[0], a[1], (uint32_t)a[2], values, NULL); break; }
    case 26: { status = rm_hx_series_parallel_effectiveness(a[0], a[1], (uint32_t)a[2], values, NULL); break; }
    case 27: { status = rm_hx_series_parallel_unit_effectiveness(a[0], a[1], (uint32_t)a[2], values, NULL); break; }
    case 28: { status = rm_hx_counterflow_effectiveness(a[0], a[1], values, NULL); break; }
    case 29: { status = rm_hx_parallel_flow_effectiveness(a[0], a[1], values, NULL); break; }
    case 30: { status = rm_hx_phase_change_effectiveness(a[0], values, NULL); break; }
    case 31: { status = rm_hx_counterflow_temperatures_at(a[0], a[1], a[2], a[3], a[4], a[5], values, NULL); break; }
    case 32: { status = rm_hx_parallel_flow_temperatures_at(a[0], a[1], a[2], a[3], a[4], a[5], values, NULL); break; }
    case 33: { status = rm_hx_effectiveness((int32_t)a[0], (uint32_t)a[1], a[2], a[3], values, NULL); break; }
    case 34: { rm_hx_rating value = {0}; status = rm_hx_rate((int32_t)a[0], (uint32_t)a[1], a[2], a[3], a[4], a[5], a[6], &value, NULL); values[0] = value.duty; values[1] = value.t_hot_out; values[2] = value.t_cold_out;  break; }
    case 35: { status = rm_hx_ntu((int32_t)a[0], (uint32_t)a[1], a[2], a[3], values, NULL); break; }
    case 36: { status = rm_hx_size_ua((int32_t)a[0], (uint32_t)a[1], a[2], a[3], a[4], a[5], a[6], values, NULL); break; }
    default: return 0;
    }
    if (status != RM_HX_OK) { return 0; }
    for (size_t i = 0; i < count; ++i) { if (!same_bits(values[i], want[i])) { return 0; } }
    return 1;
}
/* Kind of each function in `names`: P reals only, A arrangement first, T count last. */
static const char u_kinds[] = "PPPPPPPPPPPPPTTAPPPPAATTTTTTPPPPPAAAA";
static int u_equal_result(const XLOPER12 *got, const double *want, size_t count) {
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != (int32_t)count || got->val.array.columns != 3 || got->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *value = &got->val.array.lparray[3 * i];
        const XLOPER12 *spread = &value[1];
        if (value->xltype != xltypeNum || !same_bits(value->val.num, want[i]) || spread->xltype != xltypeNum || spread->val.num != 0.0) { return 0; }
    }
    return count != 0;
}
typedef int32_t (*native_P)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_hx_error_detail *);
typedef int32_t (*native_A)(int32_t, uint32_t, const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_hx_error_detail *);
typedef int32_t (*native_T)(const double *, const double *, const double *, uint32_t, double *, double *, int32_t *, double *, rm_hx_error_detail *);
typedef void (*any_fn)(void);
static const struct { const char *name; char kind; size_t nin; size_t nout; any_fn fn; } u_natives[] = {
#define XLL_UDFU(name, id, kind, nreal, nout, type_text, params, argv, ...) {#name, #kind[0], nreal, nout, (any_fn)rm_hx_##name##_propagate},
#include "udf_u_list.h"
#undef XLL_UDFU
};
/* The native uncertain call with the same inputs: status, then value, std_dev and note of each output. */
static int32_t native_u(size_t row, const double *u, double *value, double *spread, int32_t *note) {
    double v[6]; double s[6]; const size_t nin = u_natives[row].nin; const double *p = u;
    if (u_natives[row].kind == 'A') { p = u + 2; }
    for (size_t i = 0; i < nin; ++i) { v[i] = p[2 * i]; s[i] = p[2 * i + 1]; }
    if (u_natives[row].kind == 'A') { native_A fn; memcpy((void *)&fn, (const void *)&u_natives[row].fn, sizeof fn); return fn((int32_t)u[0], (uint32_t)u[1], v, s, NULL, value, spread, note, NULL, NULL); }
    if (u_natives[row].kind == 'T') { native_T fn; memcpy((void *)&fn, (const void *)&u_natives[row].fn, sizeof fn); return fn(v, s, NULL, (uint32_t)u[2 * nin], value, spread, note, NULL, NULL); }
    { native_P fn; memcpy((void *)&fn, (const void *)&u_natives[row].fn, sizeof fn); return fn(v, s, NULL, value, spread, note, NULL, NULL); }
}
static int u_equal_native(const XLOPER12 *got, const double *value, const double *spread, const int32_t *note, size_t count) {
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != (int32_t)count || got->val.array.columns != 3 || got->val.array.lparray == NULL) { return 0; }
    for (size_t i = 0; i < count; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[3 * i];
        if (cell[0].xltype != xltypeNum || !same_bits(cell[0].val.num, value[i]) || cell[1].xltype != xltypeNum || !same_bits(cell[1].val.num, spread[i]) || cell[2].xltype != xltypeNum || cell[2].val.num != (double)note[i]) { return 0; }
    }
    return count != 0;
}
/* With a zero standard deviation the uncertain form gives the plain value and a zero spread. It equals the
 * native uncertain call, and an error of the native call is an error cell. */
static int u_replay(HMODULE module, unsigned long function, const double *a, size_t argc, const double *want, size_t count, int status) {
    double u[12] = {0}; size_t n = 0; size_t i; size_t row = 0; char symbol[140]; FARPROC proc; const char kind = u_kinds[function];
    double value[3] = {0}; double spread[3] = {0}; int32_t note[3] = {0}; int32_t native;
    (void)snprintf(symbol, sizeof symbol, "xll_%s_u", names[function]);
    proc = GetProcAddress(module, symbol);
    while (row < sizeof u_natives / sizeof u_natives[0] && strcmp(u_natives[row].name, names[function]) != 0) { ++row; }
    if (proc == NULL || row == sizeof u_natives / sizeof u_natives[0] || u_natives[row].kind != kind) { return 0; }
    for (i = 0; i < argc; ++i) {
        const int is_int = (kind == 'A' && i < 2) || (kind == 'T' && i + 1 == argc);
        u[n++] = a[i];
        if (!is_int) { u[n++] = 0.0; }
    }
    if (status != 0) { return equal_result(invoke(proc, n, u), NULL, 0, status); }
    native = native_u(row, u, value, spread, note);
    if (native != RM_HX_OK) { return equal_result(invoke(proc, n, u), NULL, 0, native); }
    for (i = 0; i < count; ++i) { if (!same_bits(value[i], want[i]) || spread[i] != 0.0) { return 0; } }
    return u_equal_native(invoke(proc, n, u), value, spread, note, count);
}
static void replay_row(HMODULE module, const char *line, unsigned long *total, unsigned long *replayed, unsigned long *skipped, unsigned long *differences, unsigned long *end, int *ended, unsigned char *seen) {
        char precision[8]; char at[256]; char inputs[512]; char outputs[256]; char field[64]; char extra;
        char fn_text[16]; char status_text[16];
        unsigned long function; unsigned long status;
        double a[12] = {0}; double want[8] = {0};
        size_t argc = 0; size_t count = 0;
        FARPROC proc;
        char symbol[128];
        if (sscanf(line, "END %15s %c", fn_text, &extra) == 1 && !*ended) { *ended = decimal(fn_text, end); return; }
        if (*ended || sscanf(line, "R\t%7s\t%15s\t%255s\t%511s\t%255s\t%15s\t%63s %c", precision, fn_text, at, inputs, outputs, status_text, field, &extra) != 7 || !decimal(fn_text, &function) || !decimal(status_text, &status) || status > 2147483647 || function >= 50) { ++*differences; return; }
        ++*total;
        /* Numbers 37 and above are the functions of the F factor row; the XLL has its own replay of them. */
        if (function >= 37) { return; }
        if (strcmp(precision, "f32") == 0) { return; }
        if (strcmp(precision, "f64") != 0 || !decode(inputs, a, &argc) || !decode(outputs, want, &count) || argc != arities[function]) { ++*differences; return; }
        (void)snprintf(symbol, sizeof symbol, "xll_%s", names[function]);
        proc = GetProcAddress(module, symbol);
        if (proc == NULL) { ++*skipped; return; }
        ++*replayed;
        if (!equal_result(invoke(proc, argc, a), want, count, (int)status) || (status == 0 && !native_equal(function, a, want, count))) {
            if (*differences < 10) { fprintf(stderr, "%s: %s differs\n", at, symbol); }
            ++*differences;
        } else if (status == 0) { seen[function] |= 1; }
        if (!u_replay(module, function, a, argc, want, count, (int)status)) {
            if (*differences < 10) { fprintf(stderr, "%s: %s_u differs\n", at, symbol); }
            ++*differences;
        } else if (status == 0) { seen[function] |= 2; }
}
/* Functions of the F factor row have no rows in the results file: the uncertain form with a zero
 * standard deviation must give the native plain value, a zero spread and no note. */
typedef int32_t (*plain_two)(double, double, double *, rm_hx_error_detail *);
static int u_extra_replay(HMODULE module) {
    static const struct { const char *name; plain_two fn; double a0; double a1; } rows[] = {
#define EXTRA(n, x, y) {#n, rm_hx_##n, x, y},
        EXTRA(crossflow_both_mixed_correction_factor, 0.4, 0.5)
        EXTRA(shell_f_p, 1.0, 0.5) EXTRA(shell_f_ntu1, 0.4, 0.5) EXTRA(shell_f_correction_factor, 0.4, 0.5)
        EXTRA(shell_j_p, 1.0, 0.5) EXTRA(shell_j_ntu1, 0.4, 0.5) EXTRA(shell_j_correction_factor, 0.4, 0.5)
        EXTRA(shell_x_p, 1.0, 0.5) EXTRA(shell_x_ntu1, 0.4, 0.5) EXTRA(shell_x_correction_factor, 0.4, 0.5)
        EXTRA(shell_j2_p, 1.0, 0.5) EXTRA(shell_j2_ntu1, 0.4, 0.5) EXTRA(shell_j2_correction_factor, 0.4, 0.5)
#undef EXTRA
    };
    int failures = 0;
    for (size_t i = 0; i < sizeof rows / sizeof rows[0]; ++i) {
        char symbol[140]; double want = 0; FARPROC proc; const double u[4] = {rows[i].a0, 0.0, rows[i].a1, 0.0};
        (void)snprintf(symbol, sizeof symbol, "xll_%s_u", rows[i].name);
        proc = GetProcAddress(module, symbol);
        if (proc == NULL || rows[i].fn(rows[i].a0, rows[i].a1, &want, NULL) != RM_HX_OK || !u_equal_result(invoke(proc, 4, u), &want, 1)) {
            fprintf(stderr, "no valid replay: %s\n", symbol); ++failures;
        }
    }
    return failures;
}
int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    char line[2048];
    unsigned long total = 0; unsigned long replayed = 0; unsigned long skipped = 0; unsigned long differences = 0; unsigned long end = 0;
    unsigned char seen[37] = {0};
    int ended = 0;
    size_t i;
    if (file == NULL) { fprintf(stderr, "missing results: %s\n", path); return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        replay_row(module, line, &total, &replayed, &skipped, &differences, &end, &ended, seen);
    }
    if (ferror(file)) { ++differences; }
    if (fclose(file) != 0 || !ended || end != total) { ++differences; }
    for (i = 0; i < 37; ++i) {
        char symbol[128];
        (void)snprintf(symbol, sizeof symbol, "xll_%s", names[i]);
        if (GetProcAddress(module, symbol) != NULL && !(seen[i] & 1)) { fprintf(stderr, "no valid replay: %s\n", symbol); ++differences; }
        (void)snprintf(symbol, sizeof symbol, "xll_%s_u", names[i]);
        if (GetProcAddress(module, symbol) == NULL || !(seen[i] & 2)) { fprintf(stderr, "no valid replay: %s\n", symbol); ++differences; }
    }
    differences += (unsigned long)u_extra_replay(module);
    printf("XLL replay: %lu rows, %lu unregistered, %lu differences (%lu total)\n", replayed, skipped, differences, total);
    return differences != 0;
}
