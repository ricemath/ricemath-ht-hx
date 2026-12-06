#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <math.h>
#include <string.h>
#include "ricemath_hx.h"
#include "xll_abi.h"
int replay(HMODULE module, const char *path);
int equal_result(const XLOPER12 *got, const double *want, size_t count, int status);
XLOPER12 *invoke(FARPROC proc, size_t count, const double *a);
__declspec(dllexport) int __stdcall MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
static int registered, unregistered, failures;
static HMODULE library;
static char registered_names[64][128];
/* The gate compiles the document checks as part of this translation unit. */
#define XLL_DOC_CHECKS "docs.c"
#include XLL_DOC_CHECKS
#undef XLL_DOC_CHECKS
static int text(const XLOPER12 *op, char *dest, size_t cap) {
    size_t i; size_t n;
    if (op == NULL || op->xltype != xltypeStr || op->val.str == NULL) { return 0; }
    n = op->val.str[0];
    if (n >= cap) { return 0; }
    for (i = 0; i < n; ++i) { dest[i] = (char)op->val.str[i + 1]; }
    dest[n] = '\0'; return 1;
}
static int register_check(int count, XLOPER12 **args, XLOPER12 *out) {
        char proc[128] = {0}; char type[32] = {0}; char excel[128] = {0};
        size_t i; size_t n;
        if (!text(args[1], proc, sizeof proc) || !text(args[2], type, sizeof type) || !text(args[3], excel, sizeof excel)) { return xlretFailed; }
        n = strlen(type);
        if (n < 3 || type[0] != 'Q' || type[n - 1] != '$' || strspn(type + 1, "B") != n - 2 || GetProcAddress(library, proc) == NULL || strncmp(excel, "HX.", 3) != 0 || strncmp(proc, "xll_", 4) != 0) { ++failures; return xlretFailed; }
        if ((size_t)count != n + 8) { ++failures; }
        for (i = 3; excel[i] != '\0'; ++i) { if (excel[i] >= 'A' && excel[i] <= 'Z') { excel[i] = (char)(excel[i] + 'a' - 'A'); } }
        if (strcmp(proc + 4, excel + 3) != 0) { ++failures; }
        for (i = 0; i < (size_t)registered; ++i) { if (strcmp(registered_names[i], proc) == 0) { ++failures; } }
        (void)snprintf(registered_names[registered], sizeof registered_names[registered], "%s", proc);
        out->xltype = xltypeNum; out->val.num = (double)++registered; return xlretSuccess;
}
__declspec(dllexport) int __stdcall MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out) {
    static XCHAR name[] = {7, 't', 'e', 's', 't', '.', 'x', 'l'};
    memset(out, 0, sizeof *out);
    if (fn == xlGetName) { out->xltype = xltypeStr; out->val.str = name; return xlretSuccess; }
    if (fn == xlFree) { return xlretSuccess; }
    if (fn == xlfUnregister) { ++unregistered; return xlretSuccess; }
    if (fn == xlCoerce && count == 2) { *out = *args[0]; return xlretSuccess; }
    if (fn == xlfRegister && count >= 10 && registered < 64) { return register_check(count, args, out); }
    return xlretFailed;
}
static int coverage(const char *path) {
    FILE *file = fopen(path, "r");
    char line[1024];
    int missing = 0;
    if (file == NULL) { return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        char name[128]; char symbol[128];
        int i; int found = 0;
        if (sscanf(line, "int32_t rm_hx_%127[a-z_](", name) != 1 || strstr(line, "_f32(") != NULL || strcmp(name, "error_kind") == 0) { continue; }
        (void)snprintf(symbol, sizeof symbol, "xll_%.*s", 120, name);
        for (i = 0; i < registered; ++i) { if (strcmp(symbol, registered_names[i]) == 0) { found = 1; } }
        if (!found) { fprintf(stderr, "missing UDF: rm_hx_%s\n", name); ++missing; }
    }
    if (ferror(file)) { ++missing; }
    if (fclose(file) != 0) { ++missing; }
    return missing;
}
static int invalid_integer_checks(void) {
    const double invalid[] = {-1, 0.5, 4294967296.0, INFINITY, NAN};
    FARPROC shell = GetProcAddress(library, "xll_shell_tube_effectiveness");
    FARPROC arrangement = GetProcAddress(library, "xll_effectiveness");
    int errors = 0;
    for (size_t i = 0; i < sizeof invalid / sizeof invalid[0]; ++i) {
        const double a[] = {1, 0.5, invalid[i]}; double b[] = {invalid[i], 1, 1, 0.5};
        errors += !equal_result(invoke(shell, 3, a), NULL, 0, 1);
        errors += !equal_result(invoke(arrangement, 4, b), NULL, 0, 1);
        b[0] = 0; b[1] = invalid[i]; errors += !equal_result(invoke(arrangement, 4, b), NULL, 0, 1);
    }
    return errors;
}
int main(int argc, char **argv) {
    int (__stdcall *open_fn)(void); int (__stdcall *close_fn)(void);
    if (argc != 5) { fprintf(stderr, "usage: harness xll results fixtures header\n"); return 1; }
    library = LoadLibraryA(argv[1]);
    if (library == NULL) { fprintf(stderr, "cannot load XLL: %lu\n", GetLastError()); return 1; }
    { FARPROC proc = GetProcAddress(library, "xlAutoOpen"); memcpy((void *)&open_fn, (const void *)&proc, sizeof open_fn); }
    { FARPROC proc = GetProcAddress(library, "xlAutoClose"); memcpy((void *)&close_fn, (const void *)&proc, sizeof close_fn); }
    if (open_fn == NULL || close_fn == NULL || !open_fn()) { return 1; }
    failures += coverage(argv[4]);
    failures += registered != 37;
    failures += docs_check(library);
    failures += replay(library, argv[2]);
    if (registered == 37) { failures += invalid_integer_checks(); }
    failures += !close_fn(); failures += unregistered != registered;
    if (!FreeLibrary(library)) { ++failures; }
    printf("XLL registration: %d rows; %d failures\n", registered, failures);
    return failures != 0;
}
