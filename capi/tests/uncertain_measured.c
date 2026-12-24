/* C99 tests of the measured calls rm_ht_hx_<name>_u and _f32_u. Run from the repository root
 * (reads tests/data). Scenarios: cover every call, replay the reference, report warnings,
 * keep outputs on errors, run four threads, compare with the lower-level form. */
#include <math.h>
#include <stdint.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_ht_hx_uncertain.h"

static int failures;
static void check(int ok, int line, const char *text) {
  if (!ok) {
    printf("FAIL %s:%d %s\n", __FILE__, line, text);
    failures++;
  }
}
#define CHECK(c) check((c) != 0, __LINE__, #c)

typedef void (*fnp)(void);

static rm_measured M(double v, double s) {
  rm_measured m;
  m.value = v;
  m.std_dev = s;
  return m;
}
static rm_measured_f32 MF(float v, float s) {
  rm_measured_f32 m;
  m.value = v;
  m.std_dev = s;
  return m;
}
static uint64_t bits(double x) {
  uint64_t u = 0;
  memcpy(&u, &x, sizeof u);
  return u;
}
static uint32_t bitsf(float x) {
  uint32_t u = 0;
  memcpy(&u, &x, sizeof u);
  return u;
}

static int same(const rm_measured_out *a, const rm_measured_out *b) {
  return bits(a->value) == bits(b->value) && bits(a->std_dev) == bits(b->std_dev) && a->note == b->note;
}
static int same_f(const rm_measured_out_f32 *a, const rm_measured_out_f32 *b) {
  return bitsf(a->value) == bitsf(b->value) && bitsf(a->std_dev) == bitsf(b->std_dev) && a->note == b->note;
}

/* Scenario: Cover every measured C call. Taking the address links each export. */
static const fnp exports[] = {
  (fnp)rm_ht_hx_correction_factor_u, (fnp)rm_ht_hx_correction_factor_f32_u,
  (fnp)rm_ht_hx_counterflow_effectiveness_u, (fnp)rm_ht_hx_counterflow_effectiveness_f32_u,
  (fnp)rm_ht_hx_counterflow_lmtd_u, (fnp)rm_ht_hx_counterflow_lmtd_f32_u,
  (fnp)rm_ht_hx_counterflow_ntu_u, (fnp)rm_ht_hx_counterflow_ntu_f32_u,
  (fnp)rm_ht_hx_counterflow_temperatures_at_u, (fnp)rm_ht_hx_counterflow_temperatures_at_f32_u,
  (fnp)rm_ht_hx_crossflow_both_mixed_correction_factor_u, (fnp)rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u,
  (fnp)rm_ht_hx_crossflow_both_mixed_effectiveness_u, (fnp)rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u,
  (fnp)rm_ht_hx_crossflow_both_mixed_ntu_u, (fnp)rm_ht_hx_crossflow_both_mixed_ntu_f32_u,
  (fnp)rm_ht_hx_crossflow_both_mixed_peak_u, (fnp)rm_ht_hx_crossflow_both_mixed_peak_f32_u,
  (fnp)rm_ht_hx_crossflow_cmax_mixed_effectiveness_u, (fnp)rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u,
  (fnp)rm_ht_hx_crossflow_cmax_mixed_ntu_u, (fnp)rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u,
  (fnp)rm_ht_hx_crossflow_cmin_mixed_effectiveness_u, (fnp)rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u,
  (fnp)rm_ht_hx_crossflow_cmin_mixed_ntu_u, (fnp)rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u,
  (fnp)rm_ht_hx_crossflow_unmixed_effectiveness_u, (fnp)rm_ht_hx_crossflow_unmixed_effectiveness_f32_u,
  (fnp)rm_ht_hx_crossflow_unmixed_effectiveness_approx_u, (fnp)rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u,
  (fnp)rm_ht_hx_crossflow_unmixed_ntu_u, (fnp)rm_ht_hx_crossflow_unmixed_ntu_f32_u,
  (fnp)rm_ht_hx_effectiveness_u, (fnp)rm_ht_hx_effectiveness_f32_u,
  (fnp)rm_ht_hx_log_mean_temperature_difference_u, (fnp)rm_ht_hx_log_mean_temperature_difference_f32_u,
  (fnp)rm_ht_hx_mean_temperature_difference_u, (fnp)rm_ht_hx_mean_temperature_difference_f32_u,
  (fnp)rm_ht_hx_ntu_u, (fnp)rm_ht_hx_ntu_f32_u,
  (fnp)rm_ht_hx_p_and_r_u, (fnp)rm_ht_hx_p_and_r_f32_u,
  (fnp)rm_ht_hx_parallel_flow_effectiveness_u, (fnp)rm_ht_hx_parallel_flow_effectiveness_f32_u,
  (fnp)rm_ht_hx_parallel_flow_lmtd_u, (fnp)rm_ht_hx_parallel_flow_lmtd_f32_u,
  (fnp)rm_ht_hx_parallel_flow_ntu_u, (fnp)rm_ht_hx_parallel_flow_ntu_f32_u,
  (fnp)rm_ht_hx_parallel_flow_temperatures_at_u, (fnp)rm_ht_hx_parallel_flow_temperatures_at_f32_u,
  (fnp)rm_ht_hx_phase_change_effectiveness_u, (fnp)rm_ht_hx_phase_change_effectiveness_f32_u,
  (fnp)rm_ht_hx_phase_change_ntu_u, (fnp)rm_ht_hx_phase_change_ntu_f32_u,
  (fnp)rm_ht_hx_rate_u, (fnp)rm_ht_hx_rate_f32_u,
  (fnp)rm_ht_hx_series_counterflow_effectiveness_u, (fnp)rm_ht_hx_series_counterflow_effectiveness_f32_u,
  (fnp)rm_ht_hx_series_counterflow_unit_effectiveness_u, (fnp)rm_ht_hx_series_counterflow_unit_effectiveness_f32_u,
  (fnp)rm_ht_hx_series_parallel_effectiveness_u, (fnp)rm_ht_hx_series_parallel_effectiveness_f32_u,
  (fnp)rm_ht_hx_series_parallel_unit_effectiveness_u, (fnp)rm_ht_hx_series_parallel_unit_effectiveness_f32_u,
  (fnp)rm_ht_hx_shell_f_correction_factor_u, (fnp)rm_ht_hx_shell_f_correction_factor_f32_u,
  (fnp)rm_ht_hx_shell_f_ntu1_u, (fnp)rm_ht_hx_shell_f_ntu1_f32_u,
  (fnp)rm_ht_hx_shell_f_p_u, (fnp)rm_ht_hx_shell_f_p_f32_u,
  (fnp)rm_ht_hx_shell_j2_correction_factor_u, (fnp)rm_ht_hx_shell_j2_correction_factor_f32_u,
  (fnp)rm_ht_hx_shell_j2_ntu1_u, (fnp)rm_ht_hx_shell_j2_ntu1_f32_u,
  (fnp)rm_ht_hx_shell_j2_p_u, (fnp)rm_ht_hx_shell_j2_p_f32_u,
  (fnp)rm_ht_hx_shell_j_correction_factor_u, (fnp)rm_ht_hx_shell_j_correction_factor_f32_u,
  (fnp)rm_ht_hx_shell_j_ntu1_u, (fnp)rm_ht_hx_shell_j_ntu1_f32_u,
  (fnp)rm_ht_hx_shell_j_p_u, (fnp)rm_ht_hx_shell_j_p_f32_u,
  (fnp)rm_ht_hx_shell_tube_correction_factor_u, (fnp)rm_ht_hx_shell_tube_correction_factor_f32_u,
  (fnp)rm_ht_hx_shell_tube_effectiveness_u, (fnp)rm_ht_hx_shell_tube_effectiveness_f32_u,
  (fnp)rm_ht_hx_shell_tube_max_p_u, (fnp)rm_ht_hx_shell_tube_max_p_f32_u,
  (fnp)rm_ht_hx_shell_tube_ntu_u, (fnp)rm_ht_hx_shell_tube_ntu_f32_u,
  (fnp)rm_ht_hx_shell_x_correction_factor_u, (fnp)rm_ht_hx_shell_x_correction_factor_f32_u,
  (fnp)rm_ht_hx_shell_x_ntu1_u, (fnp)rm_ht_hx_shell_x_ntu1_f32_u,
  (fnp)rm_ht_hx_shell_x_p_u, (fnp)rm_ht_hx_shell_x_p_f32_u,
  (fnp)rm_ht_hx_size_ua_u, (fnp)rm_ht_hx_size_ua_f32_u,
  (fnp)rm_ht_hx_ua_from_temperatures_u, (fnp)rm_ht_hx_ua_from_temperatures_f32_u,
};

static void cover(void) {
  CHECK(sizeof exports / sizeof exports[0] == 100);
  CHECK(sizeof(rm_hx_rating_u) == 3 * sizeof(rm_measured_out));
  CHECK(sizeof(rm_hx_peak_u_f32) == 2 * sizeof(rm_measured_out_f32));
}

/* Scenario: Replay both uncertainty interfaces. */
typedef struct { const char *name; int n; fnp u, uf, p, pf; } entry;
#define E2(n) { #n, 2, (fnp)rm_ht_hx_##n##_u, (fnp)rm_ht_hx_##n##_f32_u, (fnp)rm_hx_##n, (fnp)rm_hx_##n##_f32 }
#define E1(n) { #n, 1, (fnp)rm_ht_hx_##n##_u, (fnp)rm_ht_hx_##n##_f32_u, (fnp)rm_hx_##n, (fnp)rm_hx_##n##_f32 }
static const entry table[] = {
  E2(crossflow_cmax_mixed_effectiveness), E2(crossflow_cmin_mixed_effectiveness),
  E2(crossflow_both_mixed_effectiveness), E2(crossflow_unmixed_effectiveness),
  E2(counterflow_ntu), E2(parallel_flow_ntu), E2(crossflow_cmax_mixed_ntu),
  E2(crossflow_cmin_mixed_ntu), E2(crossflow_both_mixed_ntu), E2(crossflow_unmixed_ntu),
  E2(counterflow_effectiveness), E2(parallel_flow_effectiveness),
  E1(phase_change_ntu), E1(phase_change_effectiveness),
};
static const int count = (int)(sizeof table / sizeof table[0]);

typedef int32_t (*u2)(rm_measured, rm_measured, rm_measured_out *, rm_hx_error_detail *);
typedef int32_t (*u2f)(rm_measured_f32, rm_measured_f32, rm_measured_out_f32 *, rm_hx_error_detail *);
typedef int32_t (*u1)(rm_measured, rm_measured_out *, rm_hx_error_detail *);
typedef int32_t (*u1f)(rm_measured_f32, rm_measured_out_f32 *, rm_hx_error_detail *);
typedef int32_t (*p2)(double, double, double *, rm_hx_error_detail *);
typedef int32_t (*p2f)(float, float, float *, rm_hx_error_detail *);
typedef int32_t (*p1)(double, double *, rm_hx_error_detail *);
typedef int32_t (*p1f)(float, float *, rm_hx_error_detail *);

static int close_rel(double got, double want, double tol) {
  return fabs(got - want) <= tol * fmax(fabs(want), 1e-300);
}

/* One row: name, inputs (one or two), then the gradient. Rows of other kinds are skipped. */
static int parse_row(char *line, char *name, double *in, double *g) {
  char *f[8];
  int nf = 0;
  char *t = strtok(line, "\t\n");
  while (t != NULL && nf < 8) {
    f[nf++] = t;
    t = strtok(NULL, "\t\n");
  }
  if (nf < 3) {
    return 0;
  }
  if (strncmp(f[0], "p3:", 3) == 0) {
    const char *colon = strstr(f[0], ":-:-");
    char *end = NULL;
    if (colon == NULL) {
      return 0;
    }
    strncpy(name, f[0] + 3, (size_t)(colon - (f[0] + 3)));
    in[0] = strtod(f[1], &end);
    in[1] = (*end == ',') ? strtod(end + 1, NULL) : 0.0;
    g[0] = strtod(f[2], &end);
    g[1] = (*end == ',') ? strtod(end + 1, NULL) : 0.0;
    return 1;
  }
  strncpy(name, f[0], 95);
  in[0] = strtod(f[1], NULL);
  if (nf == 5) {
    in[1] = strtod(f[2], NULL);
    g[0] = strtod(f[3], NULL);
    g[1] = strtod(f[4], NULL);
  } else {
    in[1] = 0.0;
    g[0] = strtod(f[2], NULL);
    g[1] = 0.0;
  }
  return 1;
}

static double sd_of(double x, double pct) {
  return x == 0.0 ? 0.01 : fabs(x) * pct;
}

static void replay_row(const entry *e, const double *in, const double *g) {
  double s0 = sd_of(in[0], 0.01);
  double s1 = sd_of(in[1], 0.01);
  double want = e->n == 2 ? sqrt(g[0] * g[0] * s0 * s0 + g[1] * g[1] * s1 * s1) : fabs(g[0]) * s0;
  rm_measured_out o;
  rm_measured_out_f32 of;
  double pv = 0.0;
  float pvf = 0.0f;
  int32_t pc;
  int32_t code;
  /* The lower-level form with independent inputs gives the same value and deviation. */
  rm_hx_error_detail d;
  memset(&d, 0, sizeof d);
  if (e->n == 2) {
    code = ((u2)e->u)(M(in[0], s0), M(in[1], s1), &o, &d);
    pc = ((p2)e->p)(in[0], in[1], &pv, NULL);
  } else {
    code = ((u1)e->u)(M(in[0], s0), &o, &d);
    pc = ((p1)e->p)(in[0], &pv, NULL);
  }
  CHECK(code == 0 && pc == 0);
  CHECK(bits(o.value) == bits(pv));
  CHECK(close_rel(o.std_dev, want, 1e-9));
  if (e->n == 2) {
    code = ((u2f)e->uf)(MF((float)in[0], (float)s0), MF((float)in[1], (float)s1), &of, NULL);
    pc = ((p2f)e->pf)((float)in[0], (float)in[1], &pvf, NULL);
  } else {
    code = ((u1f)e->uf)(MF((float)in[0], (float)s0), &of, NULL);
    pc = ((p1f)e->pf)((float)in[0], &pvf, NULL);
  }
  if (pc == 0 && code == 0) {
    CHECK(bitsf(of.value) == bitsf(pvf));
    CHECK(close_rel((double)of.std_dev, want, 5e-2) || of.note != 0);
  } else {
    CHECK(code == pc);
  }
}

static void replay(void) {
  FILE *fp = fopen("tests/data/uncertain_reference.tsv", "r");
  char line[2048];
  int rows = 0;
  CHECK(fp != NULL);
  if (fp == NULL) {
    return;
  }
  while (fgets(line, sizeof line, fp) != NULL) {
    char name[96];
    double in[2];
    double g[2];
    int k;
    memset(name, 0, sizeof name);
    if (!parse_row(line, name, in, g)) {
      continue;
    }
    for (k = 0; k < count; k++) {
      if (strcmp(table[k].name, name) == 0) {
        if (table[k].n == 1 && g[1] != 0.0) {
          break;
        }
        replay_row(&table[k], in, g);
        rows++;
        break;
      }
    }
  }
  (void)fclose(fp);
  CHECK(rows > 30);
}

/* Compare the shapes that need more than plain real inputs with the lower-level form. */
static void lower_level(void) {
  const double v[2] = {2.0, 0.5};
  const double s[2] = {0.1, 0.05};
  const float vf[2] = {2.0f, 0.5f};
  const float sf[2] = {0.1f, 0.05f};
  double ov[3];
  double os[3];
  double g[6];
  float ovf[3];
  float osf[3];
  float gf[6];
  int32_t on[3];
  rm_measured_out o1;
  rm_measured_out_f32 o1f;
  rm_hx_rating_u rt;
  rm_hx_rating_u_f32 rtf;
  rm_hx_peak_u pk;
  rm_hx_peak_u_f32 pkf;
  rm_measured_out two[2];
  rm_measured_out_f32 twof[2];
  /* arrangement first: effectiveness */
  CHECK(rm_ht_hx_effectiveness_u(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, M(v[0], s[0]), M(v[1], s[1]), &o1, NULL) == 0);
  CHECK(rm_hx_effectiveness_propagate(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, v, s, NULL, ov, os, on, g, NULL) == 0);
  CHECK(bits(o1.value) == bits(ov[0]) && bits(o1.std_dev) == bits(os[0]) && o1.note == on[0]);
  CHECK(rm_ht_hx_effectiveness_f32_u(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, MF(vf[0], sf[0]), MF(vf[1], sf[1]), &o1f, NULL) == 0);
  CHECK(rm_hx_effectiveness_propagate_f32(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, vf, sf, NULL, ovf, osf, on, gf, NULL) == 0);
  CHECK(bitsf(o1f.value) == bitsf(ovf[0]) && bitsf(o1f.std_dev) == bitsf(osf[0]));
  /* trailing non-real argument: shell tube */
  CHECK(rm_ht_hx_shell_tube_ntu_u(M(0.5, 0.01), M(0.5, 0.01), 2, &o1, NULL) == 0);
  {
    const double a[2] = {0.5, 0.5};
    const double b[2] = {0.01, 0.01};
    double pv = 0.0;
    CHECK(rm_hx_shell_tube_ntu_propagate(a, b, NULL, 2, ov, os, on, g, NULL) == 0);
    CHECK(rm_hx_shell_tube_ntu(0.5, 0.5, 2, &pv, NULL) == 0);
    CHECK(bits(o1.value) == bits(ov[0]) && bits(o1.value) == bits(pv) && bits(o1.std_dev) == bits(os[0]));
  }
  CHECK(rm_ht_hx_shell_tube_ntu_f32_u(MF(0.5f, 0.01f), MF(0.5f, 0.01f), 2, &o1f, NULL) == 0);
  /* result struct: rate, one measured output per field */
  {
    const double a[5] = {400, 300, 2.0, 3.0, 1.5};
    const double b[5] = {2, 2, 0.02, 0.03, 0.015};
    CHECK(rm_ht_hx_rate_u(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, M(a[0], b[0]), M(a[1], b[1]), M(a[2], b[2]),
                          M(a[3], b[3]), M(a[4], b[4]), &rt, NULL) == 0);
    CHECK(rm_hx_rate_propagate(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, a, b, NULL, ov, os, on, NULL, NULL) == 0);
    CHECK(bits(rt.duty.value) == bits(ov[0]) && bits(rt.t_hot_out.value) == bits(ov[1]) &&
          bits(rt.t_cold_out.std_dev) == bits(os[2]) && rt.duty.std_dev > 0.0);
  }
  {
    const float a[5] = {400, 300, 2.0f, 3.0f, 1.5f};
    const float b[5] = {2, 2, 0.02f, 0.03f, 0.015f};
    CHECK(rm_ht_hx_rate_f32_u(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, MF(a[0], b[0]), MF(a[1], b[1]), MF(a[2], b[2]),
                              MF(a[3], b[3]), MF(a[4], b[4]), &rtf, NULL) == 0);
    CHECK(rm_hx_rate_propagate_f32(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, a, b, NULL, ovf, osf, on, NULL, NULL) == 0);
    CHECK(bitsf(rtf.duty.value) == bitsf(ovf[0]) && bitsf(rtf.t_cold_out.std_dev) == bitsf(osf[2]));
  }
  /* peak and the two-output array */
  CHECK(rm_ht_hx_crossflow_both_mixed_peak_u(M(0.5, 0.01), &pk, NULL) == 0);
  CHECK(rm_ht_hx_crossflow_both_mixed_peak_f32_u(MF(0.5f, 0.01f), &pkf, NULL) == 0);
  {
    const double a[1] = {0.5};
    const double b[1] = {0.01};
    CHECK(rm_hx_crossflow_both_mixed_peak_propagate(a, b, NULL, ov, os, on, NULL, NULL) == 0);
    CHECK(bits(pk.ntu.value) == bits(ov[0]) && bits(pk.effectiveness.std_dev) == bits(os[1]));
  }
  {
    const double a[4] = {100, 60, 20, 50};
    const double b[4] = {1, 1, 1, 1};
    const float af[4] = {100, 60, 20, 50};
    const float bf[4] = {1, 1, 1, 1};
    CHECK(rm_ht_hx_p_and_r_u(M(a[0], b[0]), M(a[1], b[1]), M(a[2], b[2]), M(a[3], b[3]), two, NULL) == 0);
    CHECK(rm_hx_p_and_r_propagate(a, b, NULL, ov, os, on, NULL, NULL) == 0);
    CHECK(bits(two[0].value) == bits(ov[0]) && bits(two[1].value) == bits(ov[1]) && bits(two[1].std_dev) == bits(os[1]));
    CHECK(rm_ht_hx_p_and_r_f32_u(MF(af[0], bf[0]), MF(af[1], bf[1]), MF(af[2], bf[2]), MF(af[3], bf[3]), twof, NULL) == 0);
    CHECK(isfinite(twof[0].value) && isfinite(twof[1].std_dev));
  }
}

/* Scenario: Report measured warnings and partial jumps. */
static void warnings(void) {
  rm_measured_out o;
  rm_measured_out_f32 of;
  /* exact inputs give a zero deviation */
  CHECK(rm_ht_hx_counterflow_effectiveness_u(M(2.0, 0.0), M(0.5, 0.0), &o, NULL) == 0);
  CHECK(o.std_dev == 0.0 && o.note == 0);
  CHECK(rm_ht_hx_counterflow_effectiveness_f32_u(MF(2.0f, 0.0f), MF(0.5f, 0.0f), &of, NULL) == 0);
  CHECK(of.std_dev == 0.0f && of.note == 0);
  /* a limit within two standard deviations: status 0 and near_limit with the input position */
  CHECK(rm_ht_hx_phase_change_ntu_u(M(0.99, 0.01), &o, NULL) == 0);
  CHECK((o.note & 255) == RM_HT_HX_NOTE_NEAR_LIMIT && (o.note >> 8) == 1 && isfinite(o.value) && isfinite(o.std_dev));
  CHECK(rm_ht_hx_phase_change_ntu_f32_u(MF(0.99f, 0.01f), &of, NULL) == 0);
  CHECK((of.note & 255) == RM_HT_HX_NOTE_NEAR_LIMIT && isfinite(of.value));
  CHECK(strlen(rm_ht_hx_note_text(o.note)) > 0);
}

/* Scenario: Preserve measured outputs on errors. */
static void errors(void) {
  rm_measured_out o;
  rm_measured_out_f32 of;
  rm_hx_rating_u rt;
  rm_hx_error_detail d;
  rm_hx_error_detail pd;
  double pv = 1.0;
  const double bad[3] = {-0.1, HUGE_VAL, NAN};
  memset(&o, 0x5a, sizeof o);
  memset(&of, 0x5a, sizeof of);
  memset(&rt, 0x5a, sizeof rt);
  {
    rm_measured_out keep = o;
    rm_measured_out_f32 keepf = of;
    rm_hx_rating_u keepr = rt;
    int i;
    int32_t code;
    int32_t pc;
    for (i = 0; i < 3; i++) {
      memset(&d, 0, sizeof d);
      code = rm_ht_hx_counterflow_effectiveness_u(M(2.0, 0.1), M(0.5, bad[i]), &o, &d);
      CHECK((code & 255) == RM_HX_INVALID_INPUT && (code >> 8) == 2 && strcmp(d.field, "std_dev") == 0);
      CHECK(same(&o, &keep));
      code = rm_ht_hx_counterflow_effectiveness_f32_u(MF(2.0f, 0.1f), MF(0.5f, (float)bad[i]), &of, &d);
      CHECK((code & 255) == RM_HX_INVALID_INPUT && strcmp(d.field, "std_dev") == 0);
      CHECK(same_f(&of, &keepf));
      code = rm_ht_hx_rate_u(RM_HX_ARRANGEMENT_COUNTERFLOW, 1, M(400, bad[i]), M(300, 1), M(2, 0.1), M(3, 0.1),
                             M(1.5, 0.1), &rt, &d);
      CHECK((code & 255) == RM_HX_INVALID_INPUT && strcmp(d.field, "std_dev") == 0);
      CHECK(same(&rt.duty, &keepr.duty) && same(&rt.t_hot_out, &keepr.t_hot_out) && same(&rt.t_cold_out, &keepr.t_cold_out));
    }
    /* invalid nominal value: the status of the plain call */
    code = rm_ht_hx_counterflow_effectiveness_u(M(-2.0, 0.1), M(0.5, 0.05), &o, &d);
    pc = rm_hx_counterflow_effectiveness(-2.0, 0.5, &pv, &pd);
    CHECK(code == pc && pc != 0 && pv == 1.0);
    CHECK(same(&o, &keep));
    /* null out: the position of out in the plain call */
    code = rm_ht_hx_counterflow_effectiveness_u(M(2.0, 0.1), M(0.5, 0.05), NULL, &d);
    CHECK((code & 255) == RM_HX_NULL_POINTER && (code >> 8) == 3);
    code = rm_ht_hx_counterflow_effectiveness_f32_u(MF(2.0f, 0.1f), MF(0.5f, 0.05f), NULL, NULL);
    CHECK((code & 255) == RM_HX_NULL_POINTER);
  }
}

/* Scenario: Run both interfaces on four threads. */
typedef struct { int id; long bad; } job_t;

static void *worker(void *arg) {
  job_t *job = (job_t *)arg;
  const double nt = 1.0 + job->id;
  rm_measured_out want;
  rm_measured_out_f32 wantf;
  int i;
  CHECK(rm_ht_hx_counterflow_effectiveness_u(M(nt, 0.01), M(0.5, 0.01), &want, NULL) == 0);
  CHECK(rm_ht_hx_counterflow_effectiveness_f32_u(MF((float)nt, 0.01f), MF(0.5f, 0.01f), &wantf, NULL) == 0);
  for (i = 0; i < 2000; i++) {
    rm_measured_out o;
    rm_measured_out_f32 of;
    const double v[2] = {nt, 0.5};
    const double s[2] = {0.01, 0.01};
    double ov = 0.0;
    double os = 0.0;
    double g[2];
    int32_t note = 0;
    rm_hx_error_detail d;
    int32_t code = rm_ht_hx_counterflow_effectiveness_u(M(nt, 0.01), M(0.5, 0.01), &o, &d);
    int32_t codef = rm_ht_hx_counterflow_effectiveness_f32_u(MF((float)nt, 0.01f), MF(0.5f, 0.01f), &of, &d);
    int32_t lower = rm_hx_counterflow_effectiveness_propagate(v, s, NULL, &ov, &os, &note, g, &d);
    int32_t badc = rm_ht_hx_counterflow_effectiveness_u(M(nt, -1.0), M(0.5, 0.01), &o, &d);
    if (code != 0 || codef != 0 || lower != 0 || bits(o.value) != bits(want.value) ||
        bits(o.std_dev) != bits(want.std_dev) || bitsf(of.std_dev) != bitsf(wantf.std_dev) ||
        bits(ov) != bits(o.value) || bits(os) != bits(o.std_dev) || (badc & 255) != RM_HX_INVALID_INPUT ||
        strcmp(d.field, "std_dev") != 0) {
      job->bad++;
    }
  }
  return NULL;
}

static void threads(void) {
  pthread_t t[4];
  job_t jobs[4];
  int i;
  for (i = 0; i < 4; i++) {
    jobs[i].id = i;
    jobs[i].bad = 0;
    CHECK(pthread_create(&t[i], NULL, worker, &jobs[i]) == 0);
  }
  for (i = 0; i < 4; i++) {
    CHECK(pthread_join(t[i], NULL) == 0);
    CHECK(jobs[i].bad == 0);
  }
}

int main(void) {
  cover();
  replay();
  lower_level();
  warnings();
  errors();
  threads();
  if (failures != 0) {
    printf("uncertain_measured: %d failures\n", failures);
    return 1;
  }
  printf("uncertain_measured ok\n");
  return 0;
}
