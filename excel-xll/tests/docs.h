/* Shared interface for the XLL harness documentation check. */
#ifndef XLL_TEST_DOCS_H
#define XLL_TEST_DOCS_H
#include <windows.h>
#include "xll_abi.h"
int docs_check(HMODULE module, int registered, const char registered_names[][128]);
XLOPER12 *invoke(FARPROC proc, size_t count, const double *a);
#endif
