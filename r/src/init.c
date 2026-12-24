/* Register the .Call entry points of the package. */
#include <R.h>
#include <Rinternals.h>
#include <R_ext/Rdynload.h>

SEXP rm_r_call(SEXP fn, SEXP f32, SEXP args);
SEXP rm_r_version(void);
SEXP rm_r_propagate(SEXP fn, SEXP f32, SEXP ints, SEXP vals, SEXP stds, SEXP corr);
SEXP rm_r_note_text(SEXP note);

static const R_CallMethodDef call_methods[] = {
    {"rm_r_call", (DL_FUNC)&rm_r_call, 3},
    {"rm_r_version", (DL_FUNC)&rm_r_version, 0},
    {"rm_r_propagate", (DL_FUNC)&rm_r_propagate, 6},
    {"rm_r_note_text", (DL_FUNC)&rm_r_note_text, 1},
    {NULL, NULL, 0}};

void R_init_ricemathhthx(DllInfo *dll) {
  R_registerRoutines(dll, NULL, call_methods, NULL, NULL);
  R_useDynamicSymbols(dll, FALSE);
}
