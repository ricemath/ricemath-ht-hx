/* Checked documentation examples use the exported XLL functions. */
#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <string.h>
#include "docs.h"
typedef struct docs_lines { char value[4][256]; } docs_lines;
static int docs_line(FILE *file, char *line, size_t capacity) {
    size_t length;
    line[0] = '\0';
    if (feof(file) || ferror(file)) { return 0; }
    if (fgets(line, (int)capacity, file) == NULL) { return 0; }
    length = strcspn(line, "\r\n");
    if (length >= capacity) { return 0; }
    line[length] = '\0';
    return 1;
}
static int docs_example(HMODULE module, docs_lines *lines) {
    static const struct {
        const char *symbol;
        const char *formula;
        size_t count;
        double args[3];
    } examples[] = {
        {"xll_counterflow_effectiveness", "=HX.COUNTERFLOW_EFFECTIVENESS(2,0.5)", 2, {2, 0.5, 0}},
        {"xll_shell_tube_effectiveness", "=HX.SHELL_TUBE_EFFECTIVENESS(2,0.5,2)", 3, {2, 0.5, 2}},
        {"xll_crossflow_unmixed_effectiveness", "=HX.CROSSFLOW_UNMIXED_EFFECTIVENESS(2,0.5)", 2, {2, 0.5, 0}},
        {"xll_counterflow_effectiveness", "=HX.COUNTERFLOW_EFFECTIVENESS(-1,0.5)", 2, {-1, 0.5, 0}}
    };
    for (size_t i = 0; i < sizeof examples / sizeof examples[0]; ++i) {
        FARPROC proc = GetProcAddress(module, examples[i].symbol);
        const XLOPER12 *result;
        if (proc == NULL) { return 1; }
        result = invoke(proc, examples[i].count, examples[i].args);
        if (result == NULL) { return 1; }
        if (i == 3) {
            if (result->xltype != xltypeErr || result->val.err != xlerrNum) { return 1; }
            (void)snprintf(lines->value[i], 256, "%s | #NUM!", examples[i].formula);
        } else {
            if (result->xltype != xltypeNum) { return 1; }
            (void)snprintf(lines->value[i], 256, "%s | %.12g", examples[i].formula, result->val.num);
        }
        puts(lines->value[i]);
    }
    return 0;
}
static int docs_output(FILE *file, const docs_lines *expected) {
    char line[2048];
    if (!docs_line(file, line, sizeof line) || strcmp(line, "```text") != 0) {
        fprintf(stderr, "XLL docs: expected text fence after example marker\n"); return 1;
    }
    for (size_t i = 0; i < 4; ++i) {
        if (!docs_line(file, line, sizeof line)) { line[0] = '\0'; }
        if (strcmp(line, expected->value[i]) != 0) {
            fprintf(stderr, "XLL docs example line %u differs:\n  document: %s\n  harness:  %s\n", (unsigned int)i + 1, line, expected->value[i]);
            return 1;
        }
    }
    if (!docs_line(file, line, sizeof line) || strcmp(line, "```") != 0) {
        fprintf(stderr, "XLL docs example line 5 differs: %s (expected closing fence)\n", line); return 1;
    }
    return 0;
}
static void docs_names(const char *line, int registered,
                       const char registered_names[][128], unsigned char *seen) {
    for (int i = 0; i < registered; ++i) {
        char id[128]; size_t j;
        (void)snprintf(id, sizeof id, "| `HX.%s` |", registered_names[i] + 4);
        for (j = 6; id[j] != '\0'; ++j) {
            if (id[j] >= 'a' && id[j] <= 'z') { id[j] = (char)(id[j] - 'a' + 'A'); }
        }
        if (strncmp(line, id, strlen(id)) == 0) { seen[i] = 1; }
    }
}
int docs_check(HMODULE module, int registered, const char registered_names[][128]) {
    FILE *file = fopen("docs/excel-xll.md", "r");
    docs_lines expected;
    char line[2048];
    unsigned char seen[128] = {0};
    int markers = 0; int errors = 0;
    if (file == NULL) { fprintf(stderr, "XLL docs: missing docs/excel-xll.md\n"); return 1; }
    if (registered < 0 || registered > 128) { (void)fclose(file); return 1; }
    if (docs_example(module, &expected) != 0) { (void)fclose(file); return 1; }
    while (docs_line(file, line, sizeof line)) {
        docs_names(line, registered, registered_names, seen);
        if (strcmp(line, "<!-- expected output of the XLL harness example -->") == 0) {
            ++markers;
            errors += docs_output(file, &expected);
        }
    }
    if (ferror(file)) { ++errors; }
    if (fclose(file) != 0) { ++errors; }
    if (markers != 1) { fprintf(stderr, "XLL docs: expected one example marker, found %d\n", markers); ++errors; }
    for (int i = 0; i < registered; ++i) {
        if (!seen[i]) { fprintf(stderr, "XLL docs: missing registered function %s\n", registered_names[i]); ++errors; }
    }
    return errors;
}
