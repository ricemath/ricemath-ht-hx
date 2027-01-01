#define WIN32_LEAN_AND_MEAN
#include <windows.h>
#include <stdio.h>
#include <math.h>
#include <string.h>
#include "ricemath_hx.h"
#include "xll_abi.h"
#include "docs.h"
int replay(HMODULE module, const char *path);
int equal_result(const XLOPER12 *got, const double *want, size_t count, int status);
__declspec(dllexport) int __stdcall MdCallBack12(int fn, int count, XLOPER12 **args, XLOPER12 *out);
static int registered, unregistered, failures;
static HMODULE library;
static char registered_names[128][128];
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
        if (n < 2 || type[0] != 'Q' || type[n - 1] != '$' || strspn(type + 1, "B") != n - 2 || GetProcAddress(library, proc) == NULL || strncmp(excel, "HX.", 3) != 0 || strncmp(proc, "xll_", 4) != 0) { ++failures; return xlretFailed; }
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
    if (fn == xlfRegister && count >= 10 && registered < 128) { return register_check(count, args, out); }
    return xlretFailed;
}
/* The forms of this language come with its own task. */
static int plain_export(const char *line, char *name) {
    return sscanf(line, "int32_t rm_hx_%127[a-z0-9_](", name) == 1 &&
        strstr(line, "_f32(") == NULL && strcmp(name, "error_kind") != 0 &&
        strstr(line, "_ratio(") == NULL && strstr(line, "_i64(") == NULL;
}
static int coverage(const char *path, const char *header_suffix, const char *symbol_suffix) {
    FILE *file = fopen(path, "r");
    char line[1024];
    int missing = 0;
    if (file == NULL) { return 1; }
    while (fgets(line, sizeof line, file) != NULL) {
        char name[128]; char symbol[128];
        int i; int found = 0;
        size_t length;
        if (!plain_export(line, name)) { continue; }
        length = strlen(name);
        if (header_suffix[0] != '\0') {
            const size_t suffix = strlen(header_suffix);
            if (length <= suffix || strcmp(name + length - suffix, header_suffix) != 0) { continue; }
            name[length - suffix] = '\0';
        }
        (void)snprintf(symbol, sizeof symbol, "xll_%.*s%s", 100, name, symbol_suffix);
        for (i = 0; i < registered; ++i) { if (strcmp(symbol, registered_names[i]) == 0) { found = 1; } }
        if (!found) { fprintf(stderr, "missing UDF: rm_hx_%s\n", name); ++missing; }
    }
    if (ferror(file)) { ++missing; }
    if (fclose(file) != 0) { ++missing; }
    return missing;
}
static int invalid_u_checks(void) {
    const double invalid[] = {-1, 0.5, 4294967296.0, INFINITY, NAN};
    FARPROC shell = GetProcAddress(library, "xll_shell_tube_effectiveness_u");
    FARPROC arrangement = GetProcAddress(library, "xll_effectiveness_u");
    FARPROC counter = GetProcAddress(library, "xll_counterflow_effectiveness_u");
    const double negative_sd[] = {1, -0.1, 0.5, 0}; const double nan_input[] = {NAN, 0, 0.5, 0}; const double nan_sd[] = {1, NAN, 0.5, 0};
    int errors = 0;
    errors += !equal_result(invoke(counter, 4, negative_sd), NULL, 0, 1);
    errors += !equal_result(invoke(counter, 4, nan_input), NULL, 0, 1);
    errors += !equal_result(invoke(counter, 4, nan_sd), NULL, 0, 1);
    for (size_t i = 0; i < sizeof invalid / sizeof invalid[0]; ++i) {
        const double a[] = {1, 0, 0.5, 0, invalid[i]}; double b[] = {invalid[i], 1, 1, 0, 0.5, 0};
        errors += !equal_result(invoke(shell, 5, a), NULL, 0, 1);
        errors += !equal_result(invoke(arrangement, 6, b), NULL, 0, 1);
        b[0] = 0; b[1] = invalid[i]; errors += !equal_result(invoke(arrangement, 6, b), NULL, 0, 1);
    }
    return errors;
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
/* Given the C version, when HX.VERSION is called repeatedly, then its counted
 * UTF-16 text equals the complete, nonempty C string on each call. */
static int version_check(void) {
    XLOPER12 *(__stdcall *version_fn)(void);
    FARPROC proc = GetProcAddress(library, "xll_version");
    const char *expected = rm_hx_version();
    const size_t length = strlen(expected);
    if (proc == NULL || length == 0) { return 1; }
    memcpy((void *)&version_fn, (const void *)&proc, sizeof version_fn);
    for (int call = 0; call < 2; ++call) {
        const XLOPER12 *result = version_fn();
        if (result == NULL || result->xltype != xltypeStr || result->val.str == NULL ||
            (size_t)result->val.str[0] != length) { return 1; }
        for (size_t i = 0; i < length; ++i) {
            if (result->val.str[i + 1] != (XCHAR)(unsigned char)expected[i]) { return 1; }
        }
    }
    return 0;
}
int main(int argc, char **argv) {
    int (__stdcall *open_fn)(void); int (__stdcall *close_fn)(void);
    if (argc != 6) { fprintf(stderr, "usage: harness xll results fixtures header uncertain_header\n"); return 1; }
    library = LoadLibraryA(argv[1]);
    if (library == NULL) { fprintf(stderr, "cannot load XLL: %lu\n", GetLastError()); return 1; }
    { FARPROC proc = GetProcAddress(library, "xlAutoOpen"); memcpy((void *)&open_fn, (const void *)&proc, sizeof open_fn); }
    { FARPROC proc = GetProcAddress(library, "xlAutoClose"); memcpy((void *)&close_fn, (const void *)&proc, sizeof close_fn); }
    if (open_fn == NULL || close_fn == NULL || !open_fn()) { return 1; }
    failures += coverage(argv[4], "", "");
    failures += coverage(argv[5], "_propagate", "_u");
    failures += registered != 101;
    failures += version_check();
    failures += docs_check(library, registered, (const char (*)[128])registered_names);
    failures += replay(library, argv[2]);
    if (registered == 101) { failures += invalid_integer_checks(); failures += invalid_u_checks(); }
    failures += !close_fn(); failures += unregistered != registered;
    if (!FreeLibrary(library)) { ++failures; }
    printf("XLL registration: %d rows; %d failures\n", registered, failures);
    return failures != 0;
}
