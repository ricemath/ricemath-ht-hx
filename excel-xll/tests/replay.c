/* Fixture results are native-call bits, not hand-entered reference values. */
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <inttypes.h>
#include "xll_abi.h"
int replay(HMODULE module, const char *path);
XLOPER12 *invoke(FARPROC proc, size_t count, const double *a);
static const char *const names[] = {
    "crossflow_cmax_mixed_effectiveness",
    "crossflow_cmin_mixed_effectiveness",
    "crossflow_both_mixed_effectiveness",
    "crossflow_cmax_mixed_ntu",
    "crossflow_cmin_mixed_ntu",
    "crossflow_both_mixed_peak",
    "crossflow_both_mixed_ntu",
    "crossflow_unmixed_effectiveness",
    "crossflow_unmixed_effectiveness_approx",
    "crossflow_unmixed_ntu",
    "counterflow_ntu",
    "parallel_flow_ntu",
    "phase_change_ntu",
    "shell_tube_correction_factor",
    "shell_tube_max_p",
    "correction_factor",
    "log_mean_temperature_difference",
    "counterflow_lmtd",
    "parallel_flow_lmtd",
    "p_and_r",
    "mean_temperature_difference",
    "ua_from_temperatures",
    "shell_tube_effectiveness",
    "shell_tube_ntu",
    "series_counterflow_effectiveness",
    "series_counterflow_unit_effectiveness",
    "series_parallel_effectiveness",
    "series_parallel_unit_effectiveness",
    "counterflow_effectiveness",
    "parallel_flow_effectiveness",
    "phase_change_effectiveness",
    "counterflow_temperatures_at",
    "parallel_flow_temperatures_at",
    "effectiveness",
    "rate",
    "ntu",
    "size_ua",
};
XLOPER12 *invoke(FARPROC proc, size_t count, const double *a) {
    switch (count) {
    case 1: { XLOPER12 *(__stdcall *fn)(double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0]); }
    case 2: { XLOPER12 *(__stdcall *fn)(double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1]); }
    case 3: { XLOPER12 *(__stdcall *fn)(double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2]); }
    case 4: { XLOPER12 *(__stdcall *fn)(double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3]); }
    case 6: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5]); }
    case 7: { XLOPER12 *(__stdcall *fn)(double,double,double,double,double,double,double); memcpy((void *)&fn, (const void *)&proc, sizeof fn); return fn(a[0],a[1],a[2],a[3],a[4],a[5],a[6]); }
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
static int equal_result(const XLOPER12 *got, const double *want, size_t count, int status) {
    size_t i;
    if (got == NULL) { return 0; }
    if (status != 0) {
        int kind = status % 256;
        return got->xltype == xltypeErr && got->val.err == ((kind == 1 || kind == 2) ? xlerrNum : xlerrValue);
    }
    if (count == 1) { return got->xltype == xltypeNum && memcmp(&got->val.num, want, sizeof(double)) == 0; }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)count || got->val.array.lparray == NULL) { return 0; }
    for (i = 0; i < count; ++i) {
        const XLOPER12 *cell = &got->val.array.lparray[i];
        if (cell->xltype != xltypeNum || memcmp(&cell->val.num, &want[i], sizeof(double)) != 0) { return 0; }
    }
    return count != 0;
}
int replay(HMODULE module, const char *path) {
    FILE *file = fopen(path, "r");
    char line[2048];
    unsigned long total = 0, replayed = 0, skipped = 0, differences = 0, end = 0;
    unsigned char seen[37] = {0};
    int ended = 0;
    size_t i;
    if (file == NULL) { fprintf(stderr, "missing results: %s\n", path); return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        char precision[8], at[256], inputs[512], outputs[256], field[64], extra;
        unsigned int function;
        int status;
        double a[8], want[8];
        size_t argc = 0, count = 0;
        FARPROC proc;
        char symbol[128];
        if (sscanf(line, "END %lu %c", &end, &extra) == 1 && !ended) { ended = 1; continue; }
        if (ended || sscanf(line, "R\t%7s\t%u\t%255s\t%511s\t%255s\t%d\t%63s %c", precision, &function, at, inputs, outputs, &status, field, &extra) != 7 || function >= 37) { ++differences; continue; }
        ++total;
        if (strcmp(precision, "f32") == 0) { continue; }
        if (strcmp(precision, "f64") != 0 || !decode(inputs, a, &argc) || !decode(outputs, want, &count)) { ++differences; continue; }
        (void)snprintf(symbol, sizeof symbol, "xll_%s", names[function]);
        proc = GetProcAddress(module, symbol);
        if (proc == NULL) { ++skipped; continue; }
        ++replayed;
        if (!equal_result(invoke(proc, argc, a), want, count, status)) {
            if (differences < 10) { fprintf(stderr, "%s: %s differs\n", at, symbol); }
            ++differences;
        } else if (status == 0) { seen[function] = 1; }
    }
    if (ferror(file)) { ++differences; }
    if (fclose(file) != 0 || !ended || end != total) { ++differences; }
    for (i = 0; i < 37; ++i) {
        char symbol[128];
        (void)snprintf(symbol, sizeof symbol, "xll_%s", names[i]);
        if (GetProcAddress(module, symbol) != NULL && !seen[i]) { fprintf(stderr, "no valid replay: %s\n", symbol); ++differences; }
    }
    printf("XLL replay: %lu rows, %lu unregistered, %lu differences (%lu total)\n", replayed, skipped, differences, total);
    return differences != 0;
}
