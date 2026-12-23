/* .Call wrapper of the R package. It calls the C library declared in ricemath_hx.h.
 * One entry point serves every function: the function number picks the call. */
#include <R.h>
#include <Rinternals.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_hx.h"

static const int NARGS[] = {2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 3, 2, 4, 2, 4, 4, 4, 6, 7, 3, 3, 3, 3, 3, 3, 2, 2, 1, 6, 6, 4, 7, 4, 7, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2, 2};
static const int NOUT[] = {1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 3, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1};
static const int ARR_AT[] = {-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, -1, -1, -1, -1, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 0, 0, 0, 0, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1};
static const int UINT_AT[] = {-1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, 2, 1, 1, -1, -1, -1, -1, 1, 1, 2, 2, 2, 2, 2, 2, -1, -1, -1, -1, -1, 1, 1, 1, 1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1, -1};

#define NFN 50

/* The list of calls. K(number, name, arguments..., out) */
#define CASES(K) \
  K(0, crossflow_cmax_mixed_effectiveness, X(0), X(1), o) \
  K(1, crossflow_cmin_mixed_effectiveness, X(0), X(1), o) \
  K(2, crossflow_both_mixed_effectiveness, X(0), X(1), o) \
  K(3, crossflow_cmax_mixed_ntu, X(0), X(1), o) \
  K(4, crossflow_cmin_mixed_ntu, X(0), X(1), o) \
  K(5, crossflow_both_mixed_peak, X(0), OP) \
  K(6, crossflow_both_mixed_ntu, X(0), X(1), o) \
  K(7, crossflow_unmixed_effectiveness, X(0), X(1), o) \
  K(8, crossflow_unmixed_effectiveness_approx, X(0), X(1), o) \
  K(9, crossflow_unmixed_ntu, X(0), X(1), o) \
  K(10, counterflow_ntu, X(0), X(1), o) \
  K(11, parallel_flow_ntu, X(0), X(1), o) \
  K(12, phase_change_ntu, X(0), o) \
  K(13, shell_tube_correction_factor, X(0), X(1), (uint32_t)a[2], o) \
  K(14, shell_tube_max_p, X(0), (uint32_t)a[1], o) \
  K(15, correction_factor, (int32_t)a[0], (uint32_t)a[1], X(2), X(3), o) \
  K(16, log_mean_temperature_difference, X(0), X(1), o) \
  K(17, counterflow_lmtd, X(0), X(1), X(2), X(3), o) \
  K(18, parallel_flow_lmtd, X(0), X(1), X(2), X(3), o) \
  K(19, p_and_r, X(0), X(1), X(2), X(3), o) \
  K(20, mean_temperature_difference, (int32_t)a[0], (uint32_t)a[1], X(2), X(3), X(4), X(5), o) \
  K(21, ua_from_temperatures, (int32_t)a[0], (uint32_t)a[1], X(2), X(3), X(4), X(5), X(6), o) \
  K(22, shell_tube_effectiveness, X(0), X(1), (uint32_t)a[2], o) \
  K(23, shell_tube_ntu, X(0), X(1), (uint32_t)a[2], o) \
  K(24, series_counterflow_effectiveness, X(0), X(1), (uint32_t)a[2], o) \
  K(25, series_counterflow_unit_effectiveness, X(0), X(1), (uint32_t)a[2], o) \
  K(26, series_parallel_effectiveness, X(0), X(1), (uint32_t)a[2], o) \
  K(27, series_parallel_unit_effectiveness, X(0), X(1), (uint32_t)a[2], o) \
  K(28, counterflow_effectiveness, X(0), X(1), o) \
  K(29, parallel_flow_effectiveness, X(0), X(1), o) \
  K(30, phase_change_effectiveness, X(0), o) \
  K(31, counterflow_temperatures_at, X(0), X(1), X(2), X(3), X(4), X(5), o) \
  K(32, parallel_flow_temperatures_at, X(0), X(1), X(2), X(3), X(4), X(5), o) \
  K(33, effectiveness, (int32_t)a[0], (uint32_t)a[1], X(2), X(3), o) \
  K(34, rate, (int32_t)a[0], (uint32_t)a[1], X(2), X(3), X(4), X(5), X(6), OR) \
  K(35, ntu, (int32_t)a[0], (uint32_t)a[1], X(2), X(3), o) \
  K(36, size_ua, (int32_t)a[0], (uint32_t)a[1], X(2), X(3), X(4), X(5), X(6), o) \
  K(37, crossflow_both_mixed_correction_factor, X(0), X(1), o) \
  K(38, shell_f_p, X(0), X(1), o) \
  K(39, shell_f_ntu1, X(0), X(1), o) \
  K(40, shell_f_correction_factor, X(0), X(1), o) \
  K(41, shell_j_p, X(0), X(1), o) \
  K(42, shell_j_ntu1, X(0), X(1), o) \
  K(43, shell_j_correction_factor, X(0), X(1), o) \
  K(44, shell_x_p, X(0), X(1), o) \
  K(45, shell_x_ntu1, X(0), X(1), o) \
  K(46, shell_x_correction_factor, X(0), X(1), o) \
  K(47, shell_j2_p, X(0), X(1), o) \
  K(48, shell_j2_ntu1, X(0), X(1), o) \
  K(49, shell_j2_correction_factor, X(0), X(1), o)

#define K64(i, name, ...) \
  case i: \
    return rm_hx_##name(__VA_ARGS__, d);
#define K32(i, name, ...) \
  case i: \
    return rm_hx_##name##_f32(__VA_ARGS__, d);

static int32_t call64(int fn, const double *a, double *o, rm_hx_error_detail *d) {
#define X(j) (a[j])
#define OP ((rm_hx_peak *)o)
#define OR ((rm_hx_rating *)o)
  switch (fn) {
    CASES(K64)
    default:
      return RM_HX_UNKNOWN_ERROR;
  }
#undef X
#undef OP
#undef OR
}

static int32_t call32(int fn, const double *a, float *o, rm_hx_error_detail *d) {
#define X(j) ((float)a[j])
#define OP ((rm_hx_peak_f32 *)o)
#define OR ((rm_hx_rating_f32 *)o)
  switch (fn) {
    CASES(K32)
    default:
      return RM_HX_UNKNOWN_ERROR;
  }
#undef X
#undef OP
#undef OR
}

/* An integer argument must be a whole number in range; otherwise the call is not made. */
static int bad_integer(double v, int is_signed) {
  if (!isfinite(v) || v != floor(v)) return 1;
  if (is_signed) return v < -2147483648.0 || v > 2147483647.0;
  return v < 0.0 || v > 4294967295.0;
}

/* Returns list(status, field, reason, values). A bad call is a status, never a stop. */
SEXP rm_r_call(SEXP fn_, SEXP f32_, SEXP args_) {
  if (TYPEOF(fn_) != INTSXP || LENGTH(fn_) != 1 || TYPEOF(f32_) != LGLSXP || LENGTH(f32_) != 1 ||
      TYPEOF(args_) != REALSXP)
    Rf_error("invalid call of the native entry point");
  int fn = INTEGER(fn_)[0];
  int single = LOGICAL(f32_)[0];
  if (fn < 0 || fn >= NFN || LENGTH(args_) != NARGS[fn]) Rf_error("invalid function number or argument count");
  const double *a = REAL(args_);
  rm_hx_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t status = 0;
  double out64[3] = {0.0, 0.0, 0.0};
  float out32[3] = {0.0f, 0.0f, 0.0f};
  if (ARR_AT[fn] >= 0 && bad_integer(a[ARR_AT[fn]], 1))
    status = RM_HX_INVALID_INPUT + 256 * (ARR_AT[fn] + 1);
  else if (UINT_AT[fn] >= 0 && bad_integer(a[UINT_AT[fn]], 0))
    status = RM_HX_INVALID_INPUT + 256 * (UINT_AT[fn] + 1);
  else
    status = single ? call32(fn, a, out32, &d) : call64(fn, a, out64, &d);
  int n = status == 0 ? NOUT[fn] : 0;
  SEXP values = PROTECT(Rf_allocVector(REALSXP, n));
  for (int i = 0; i < n; i++) REAL(values)[i] = single ? (double)out32[i] : out64[i];
  char field[33];
  memcpy(field, d.field, 32);
  field[32] = '\0';
  char reason[129];
  memcpy(reason, d.reason, 128);
  reason[128] = '\0';
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 4));
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger((int)status));
  SET_VECTOR_ELT(res, 1, Rf_mkString(field));
  SET_VECTOR_ELT(res, 2, Rf_mkString(reason));
  SET_VECTOR_ELT(res, 3, values);
  UNPROTECT(2);
  return res;
}

SEXP rm_r_version(void) { return Rf_mkString(rm_hx_version()); }
