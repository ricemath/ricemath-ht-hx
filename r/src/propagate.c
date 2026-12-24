/* Propagation entry of the R package. It calls the _propagate functions of the C library.
 * The list of calls is K(number, name, class): N has no exact input, A has arrangement and
 * shell passes first, T has one exact count after the real inputs. */
#include <R.h>
#include <Rinternals.h>
#include <math.h>
#include <stdint.h>
#include <string.h>

#include "ricemath_hx.h"
#include "ricemath_ht_hx_uncertain.h"

#define NFN 37
#define MAXN 8
static const int NARGS[] = {2, 2, 2, 2, 2, 1, 2, 2, 2, 2, 2, 2, 1, 3, 2, 4, 2, 4, 4, 4, 6, 7, 3, 3, 3, 3, 3, 3, 2, 2, 1, 6, 6, 4, 7, 4, 7};
static const int NOUT[] = {1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 2, 2, 1, 3, 1, 1};
/* number of exact integer inputs: 2 for class A, 1 for class T, 0 for class N */
static const int NINT[] = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 2, 0, 0, 0, 0, 2, 2, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 2, 2, 2, 2};

#define PCASES(K) \
  K(0, crossflow_cmax_mixed_effectiveness, N) K(1, crossflow_cmin_mixed_effectiveness, N) \
  K(2, crossflow_both_mixed_effectiveness, N) K(3, crossflow_cmax_mixed_ntu, N) \
  K(4, crossflow_cmin_mixed_ntu, N) K(5, crossflow_both_mixed_peak, N) \
  K(6, crossflow_both_mixed_ntu, N) K(7, crossflow_unmixed_effectiveness, N) \
  K(8, crossflow_unmixed_effectiveness_approx, N) K(9, crossflow_unmixed_ntu, N) \
  K(10, counterflow_ntu, N) K(11, parallel_flow_ntu, N) K(12, phase_change_ntu, N) \
  K(13, shell_tube_correction_factor, T) K(14, shell_tube_max_p, T) \
  K(15, correction_factor, A) K(16, log_mean_temperature_difference, N) \
  K(17, counterflow_lmtd, N) K(18, parallel_flow_lmtd, N) K(19, p_and_r, N) \
  K(20, mean_temperature_difference, A) K(21, ua_from_temperatures, A) \
  K(22, shell_tube_effectiveness, T) K(23, shell_tube_ntu, T) \
  K(24, series_counterflow_effectiveness, T) K(25, series_counterflow_unit_effectiveness, T) \
  K(26, series_parallel_effectiveness, T) K(27, series_parallel_unit_effectiveness, T) \
  K(28, counterflow_effectiveness, N) K(29, parallel_flow_effectiveness, N) \
  K(30, phase_change_effectiveness, N) K(31, counterflow_temperatures_at, N) \
  K(32, parallel_flow_temperatures_at, N) K(33, effectiveness, A) K(34, rate, A) \
  K(35, ntu, A) K(36, size_ua, A)

#define PC_N(f) f(v, s, c, ov, os, on, og, d)
#define PC_A(f) f((int32_t)ia[0], (uint32_t)ia[1], v, s, c, ov, os, on, og, d)
#define PC_T(f) f(v, s, c, (uint32_t)ia[0], ov, os, on, og, d)
#define PK64(i, name, cls) case i: return PC_##cls(rm_hx_##name##_propagate);
#define PK32(i, name, cls) case i: return PC_##cls(rm_hx_##name##_propagate_f32);

static int32_t prop64(int fn, const double *ia, const double *v, const double *s, const double *c,
                      double *ov, double *os, int32_t *on, double *og, rm_hx_error_detail *d) {
  switch (fn) {
    PCASES(PK64)
    default:
      return RM_HX_UNKNOWN_ERROR;
  }
}

static int32_t prop32(int fn, const double *ia, const float *v, const float *s, const float *c,
                      float *ov, float *os, int32_t *on, float *og, rm_hx_error_detail *d) {
  switch (fn) {
    PCASES(PK32)
    default:
      return RM_HX_UNKNOWN_ERROR;
  }
}

static int bad_int(double v, int is_signed) {
  if (!isfinite(v) || v != floor(v)) return 1;
  if (is_signed) return v < -2147483648.0 || v > 2147483647.0;
  return v < 0.0 || v > 4294967295.0;
}

static SEXP real_vec(const double *p, const float *q, int n) {
  SEXP r = PROTECT(Rf_allocVector(REALSXP, n));
  for (int i = 0; i < n; i++) REAL(r)[i] = p ? p[i] : (double)q[i];
  UNPROTECT(1);
  return r;
}

/* Returns list(status, field, reason, value, std_dev, note, gradient). The gradient is
 * row-major, outputs by inputs. corr_ is NULL or an n*n row-major matrix. */
SEXP rm_r_propagate(SEXP fn_, SEXP f32_, SEXP ints_, SEXP vals_, SEXP stds_, SEXP corr_) {
  if (TYPEOF(fn_) != INTSXP || LENGTH(fn_) != 1 || TYPEOF(f32_) != LGLSXP || LENGTH(f32_) != 1 ||
      TYPEOF(ints_) != REALSXP || TYPEOF(vals_) != REALSXP || TYPEOF(stds_) != REALSXP ||
      LENGTH(vals_) != LENGTH(stds_))
    Rf_error("invalid call of the native entry point");
  int fn = INTEGER(fn_)[0];
  int single = LOGICAL(f32_)[0];
  int n = LENGTH(vals_);
  if (fn < 0 || fn >= NFN) Rf_error("invalid function number");
  if (LENGTH(ints_) != NINT[fn] || n + NINT[fn] != NARGS[fn] || n > MAXN)
    Rf_error("invalid argument count");
  int has_corr = corr_ != R_NilValue;
  if (has_corr && (TYPEOF(corr_) != REALSXP || LENGTH(corr_) != n * n))
    Rf_error("invalid correlation matrix");
  const double *ia = REAL(ints_);
  rm_hx_error_detail d;
  memset(&d, 0, sizeof d);
  int32_t status = 0;
  int m = NOUT[fn];
  double ov[3] = {0}, os[3] = {0}, og[3 * MAXN] = {0};
  float fov[3] = {0}, fos[3] = {0}, fog[3 * MAXN] = {0};
  int32_t on[3] = {0, 0, 0};
  if (NINT[fn] == 2 && bad_int(ia[0], 1))
    status = RM_HX_INVALID_INPUT + 256;
  else if (NINT[fn] == 2 && bad_int(ia[1], 0))
    status = RM_HX_INVALID_INPUT + 512;
  else if (NINT[fn] == 1 && bad_int(ia[0], 0))
    status = RM_HX_INVALID_INPUT + 256 * (NARGS[fn]);
  else if (single) {
    float v[MAXN], s[MAXN], c[MAXN * MAXN];
    for (int i = 0; i < n; i++) {
      v[i] = (float)REAL(vals_)[i];
      s[i] = (float)REAL(stds_)[i];
    }
    if (has_corr)
      for (int i = 0; i < n * n; i++) c[i] = (float)REAL(corr_)[i];
    status = prop32(fn, ia, v, s, has_corr ? c : NULL, fov, fos, on, fog, &d);
  } else {
    status = prop64(fn, ia, REAL(vals_), REAL(stds_), has_corr ? REAL(corr_) : NULL, ov, os, on,
                    og, &d);
  }
  int ok = status == 0;
  SEXP res = PROTECT(Rf_allocVector(VECSXP, 7));
  char field[33], reason[129];
  memcpy(field, d.field, 32);
  field[32] = '\0';
  memcpy(reason, d.reason, 128);
  reason[128] = '\0';
  SET_VECTOR_ELT(res, 0, Rf_ScalarInteger((int)status));
  SET_VECTOR_ELT(res, 1, Rf_mkString(field));
  SET_VECTOR_ELT(res, 2, Rf_mkString(reason));
  SET_VECTOR_ELT(res, 3, real_vec(single ? NULL : ov, fov, ok ? m : 0));
  SET_VECTOR_ELT(res, 4, real_vec(single ? NULL : os, fos, ok ? m : 0));
  SEXP note = PROTECT(Rf_allocVector(INTSXP, ok ? m : 0));
  for (int i = 0; i < (ok ? m : 0); i++) INTEGER(note)[i] = (int)on[i];
  SET_VECTOR_ELT(res, 5, note);
  SET_VECTOR_ELT(res, 6, real_vec(single ? NULL : og, fog, ok ? m * n : 0));
  UNPROTECT(2);
  return res;
}

SEXP rm_r_note_text(SEXP note_) { return Rf_mkString(rm_ht_hx_note_text(Rf_asInteger(note_))); }
