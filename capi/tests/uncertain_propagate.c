/* C99 tests of the _propagate exports. Run from the repository root (reads tests/data). */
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

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_hx_error_detail *);
typedef int32_t (*plain2)(double, double, double *, rm_hx_error_detail *);
typedef int32_t (*plain1)(double, double *, rm_hx_error_detail *);
typedef struct { char name[96]; int p3; char cnt; double in[2]; double want_g[2]; } row_t;

#define TAIL(name, plain) \
  static int32_t name##_w(const double *v, const double *s, const double *c, double *ov, double *os, int32_t *on, double *g, rm_hx_error_detail *d) \
  { return rm_hx_##plain##_propagate(v, s, c, UNITS, ov, os, on, g, d); }
#define UNITS 2
TAIL(series_cf, series_counterflow_effectiveness)
TAIL(series_cfu, series_counterflow_unit_effectiveness)
TAIL(series_pf, series_parallel_effectiveness)
TAIL(series_pfu, series_parallel_unit_effectiveness)
#undef UNITS
#define UNITS 1
TAIL(st_eff, shell_tube_effectiveness)
TAIL(st_ntu, shell_tube_ntu)
#undef UNITS

typedef struct { const char *name; int n; prop_fn f; plain2 p2; plain1 p1; } entry;
#define E2(n) { #n, 2, rm_hx_##n##_propagate, rm_hx_##n, 0 }
static const entry table[] = {
  E2(crossflow_cmax_mixed_effectiveness), E2(crossflow_cmin_mixed_effectiveness),
  E2(crossflow_both_mixed_effectiveness), E2(crossflow_unmixed_effectiveness),
  E2(counterflow_ntu), E2(parallel_flow_ntu), E2(crossflow_cmax_mixed_ntu),
  E2(crossflow_cmin_mixed_ntu), E2(crossflow_both_mixed_ntu), E2(crossflow_unmixed_ntu),
  E2(counterflow_effectiveness), E2(parallel_flow_effectiveness),
  { "phase_change_ntu", 1, rm_hx_phase_change_ntu_propagate, 0, rm_hx_phase_change_ntu },
  { "phase_change_effectiveness", 1, rm_hx_phase_change_effectiveness_propagate, 0, rm_hx_phase_change_effectiveness },
  { "series_counterflow_effectiveness", 2, series_cf_w, 0, 0 },
  { "series_counterflow_unit_effectiveness", 2, series_cfu_w, 0, 0 },
  { "series_parallel_effectiveness", 2, series_pf_w, 0, 0 },
  { "series_parallel_unit_effectiveness", 2, series_pfu_w, 0, 0 },
  { "shell_tube_effectiveness", 2, st_eff_w, 0, 0 },
  { "shell_tube_ntu", 2, st_ntu_w, 0, 0 },
};
static const int count = (int)(sizeof table / sizeof table[0]);

/* Every in-scope function has an export: taking the address links it. */
typedef void (*fnp)(void);
static const fnp exports[] = {
  (fnp)rm_hx_log_mean_temperature_difference_propagate, (fnp)rm_hx_counterflow_lmtd_propagate,
  (fnp)rm_hx_parallel_flow_lmtd_propagate, (fnp)rm_hx_p_and_r_propagate,
  (fnp)rm_hx_mean_temperature_difference_propagate, (fnp)rm_hx_ua_from_temperatures_propagate,
  (fnp)rm_hx_effectiveness_propagate, (fnp)rm_hx_ntu_propagate, (fnp)rm_hx_rate_propagate,
  (fnp)rm_hx_size_ua_propagate, (fnp)rm_hx_correction_factor_propagate,
  (fnp)rm_hx_shell_tube_max_p_propagate, (fnp)rm_hx_shell_tube_correction_factor_propagate,
  (fnp)rm_hx_crossflow_both_mixed_correction_factor_propagate, (fnp)rm_hx_crossflow_both_mixed_peak_propagate,
  (fnp)rm_hx_shell_f_p_propagate, (fnp)rm_hx_shell_j2_correction_factor_propagate,
  (fnp)rm_hx_counterflow_temperatures_at_propagate, (fnp)rm_hx_parallel_flow_temperatures_at_propagate,
  (fnp)rm_hx_shell_x_ntu1_propagate_f32, (fnp)rm_hx_rate_propagate_f32,
};

static int close_rel(double got, double want) {
  return fabs(got - want) <= 1e-9 * fmax(fabs(want), 1e-300);
}

static uint64_t bits(double x) {
  uint64_t u = 0;
  memcpy(&u, &x, sizeof u);
  return u;
}

static double num(const char *text) {
  return strtod(text, NULL);
}

static void two_numbers(const char *text, double *out) {
  char *end = NULL;
  out[0] = strtod(text, &end);
  out[1] = (end != NULL && *end == ',') ? strtod(end + 1, NULL) : 0.0;
}

/* Reads one row of the reference table; returns 0 for a row that this test does not replay. */
static int parse_row(char *line, row_t *r) {
  char *f[8];
  int nf = 0;
  char *t = strtok(line, "\t\n");
  while (t != NULL && nf < 8) {
    f[nf] = t;
    nf++;
    t = strtok(NULL, "\t\n");
  }
  if (nf < 3) {
    return 0;
  }
  r->p3 = strncmp(f[0], "p3:", 3) == 0;
  if (r->p3) {
    const char *colon = strchr(f[0] + 3, ':');
    size_t len = (size_t)(colon - (f[0] + 3));
    if (strcmp(colon + 2, ":-") != 0) {
      return 0;
    }
    memcpy(r->name, f[0] + 3, len);
    r->name[len] = 0;
    r->cnt = colon[1];
    two_numbers(f[1], r->in);
    two_numbers(f[2], r->want_g);
    return 1;
  }
  strncpy(r->name, f[0], sizeof r->name - 1);
  r->name[sizeof r->name - 1] = 0;
  r->in[0] = num(f[1]);
  if (nf == 5) {
    r->in[1] = num(f[2]);
    r->want_g[0] = num(f[3]);
    r->want_g[1] = num(f[4]);
  } else {
    r->in[1] = 0.0;
    r->want_g[0] = num(f[2]);
    r->want_g[1] = 0.0;
  }
  return 1;
}

static int find(const char *name) {
  int k;
  for (k = 0; k < count; k++) {
    if (strcmp(table[k].name, name) == 0) {
      return k;
    }
  }
  return -1;
}

/* The wrappers fix count: series 2, shell_tube 1. */
static int count_ok(const row_t *r) {
  if (strstr(r->name, "series") != NULL) {
    return r->cnt == '2';
  }
  if (strstr(r->name, "shell_tube") != NULL) {
    return r->cnt == '1';
  }
  return 1;
}

static void replay_row(const row_t *r, const entry *e) {
  double sd[2] = {0.0, 0.0};
  double ov = 0.0;
  double os = 0.0;
  double g[2] = {0.0, 0.0};
  double pv = 0.0;
  int32_t note = 0;
  CHECK(e->f(r->in, sd, NULL, &ov, &os, &note, g, NULL) == 0);
  CHECK(os == 0.0 && note == 0);
  CHECK(close_rel(g[0], r->want_g[0]));
  if (e->n == 2) {
    CHECK(close_rel(g[1], r->want_g[1]));
  }
  if (e->p2 != NULL) {
    CHECK(e->p2(r->in[0], r->in[1], &pv, NULL) == 0);
    CHECK(bits(pv) == bits(ov));
  }
  if (e->p1 != NULL) {
    CHECK(e->p1(r->in[0], &pv, NULL) == 0);
    CHECK(bits(pv) == bits(ov));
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
    row_t r;
    int k;
    memset(&r, 0, sizeof r);
    if (!parse_row(line, &r)) {
      continue;
    }
    k = find(r.name);
    if (k < 0 || !count_ok(&r) || (table[k].n == 1 && !r.p3 && r.want_g[1] != 0.0)) {
      continue;
    }
    replay_row(&r, &table[k]);
    rows++;
  }
  (void)fclose(fp);
  CHECK(rows > 20);
  CHECK(sizeof exports / sizeof exports[0] > 10);
}

static void linked_and_exact(void) {
  const double v[2] = {2.0, 0.5};
  const double s[2] = {0.1, 0.05};
  const double id[4] = {1, 0, 0, 1};
  const double lk[4] = {1, 0.6, 0.6, 1};
  const double ex[2] = {0, 0};
  double ov = 0.0;
  double os = 0.0;
  double g[2] = {0, 0};
  double ov2 = 0.0;
  double os2 = 0.0;
  double g2[2] = {0, 0};
  double var;
  int32_t note = 0;
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, NULL, &ov, &os, &note, g, NULL) == 0);
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, id, &ov2, &os2, &note, g2, NULL) == 0);
  CHECK(bits(os) == bits(os2) && bits(g[0]) == bits(g2[0]) && bits(g[1]) == bits(g2[1]));
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, lk, &ov2, &os2, &note, g2, NULL) == 0);
  var = g2[0] * g2[0] * s[0] * s[0] + g2[1] * g2[1] * s[1] * s[1] + 2 * g2[0] * g2[1] * s[0] * s[1] * 0.6;
  CHECK(fabs(os2 * os2 - var) <= 1e-12 * var);
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, ex, NULL, &ov2, &os2, &note, g2, NULL) == 0);
  CHECK(os2 == 0.0 && g2[0] != 0.0 && g2[1] != 0.0);
  {
    double ov3 = 0.0;
    double os3 = 0.0;
    double os4 = 0.0;
    int32_t n3 = 5;
    CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, lk, &ov3, &os3, &n3, NULL, NULL) == 0);
    CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, lk, &ov3, &os4, &n3, g, NULL) == 0);
    CHECK(bits(os3) == bits(os4) && n3 == 0);
  }
}

static void near_and_corner(void) {
  double e = 0.99;
  double se = 0.01;
  double ov = 0.0;
  double os = 0.0;
  double g[1] = {0.0};
  const double v[2] = {2.0, 1.0};
  const double s[2] = {0.02, 0.0};
  double o2 = 0.0;
  double s2 = 0.0;
  double g2[2] = {0.0, 0.0};
  int32_t note = 0;
  int32_t n2 = 0;
  CHECK(rm_hx_phase_change_ntu_propagate(&e, &se, NULL, &ov, &os, &note, g, NULL) == 0);
  CHECK((note & 255) == RM_HT_HX_NOTE_NEAR_LIMIT && isfinite(ov) && isfinite(os));
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, NULL, &o2, &s2, &n2, g2, NULL) == 0);
  CHECK(isfinite(o2) && isfinite(s2) && isfinite(g2[0]) && isfinite(g2[1]));
  CHECK(n2 == 0 || (n2 & 255) == RM_HT_HX_NOTE_NEAR_LIMIT);
}

static void invalid_atomic(void) {
  const double v[2] = {2.0, 0.5};
  const double s[2] = {0.1, 0.05};
  const double inf[2] = {0.1, HUGE_VAL};
  const double nn[2] = {0.1, NAN};
  const double neg[2] = {-0.1, 0.05};
  const double outr[2] = {-2.0, 0.5};
  const double *bads[3];
  double ov = 7.0;
  double os = 8.0;
  double g[2] = {9.0, 9.0};
  double pv = 1.0;
  int32_t note = 77;
  int32_t code;
  int32_t pc;
  rm_hx_error_detail d;
  rm_hx_error_detail pd;
  int i;
  bads[0] = inf;
  bads[1] = nn;
  bads[2] = neg;
  for (i = 0; i < 3; i++) {
    memset(&d, 0, sizeof d);
    code = rm_hx_counterflow_effectiveness_propagate(v, bads[i], NULL, &ov, &os, &note, g, &d);
    CHECK((code & 255) == RM_HX_INVALID_INPUT && strcmp(d.field, "std_dev") == 0);
    CHECK(ov == 7.0 && os == 8.0 && note == 77 && g[0] == 9.0 && g[1] == 9.0);
  }
  code = rm_hx_counterflow_effectiveness_propagate(NULL, s, NULL, &ov, &os, &note, g, &d);
  CHECK((code & 255) == RM_HX_NULL_POINTER && ov == 7.0);
  code = rm_hx_counterflow_effectiveness_propagate(v, s, NULL, NULL, &os, &note, g, &d);
  CHECK((code & 255) == RM_HX_NULL_POINTER && os == 8.0);
  code = rm_hx_counterflow_effectiveness_propagate(outr, s, NULL, &ov, &os, &note, g, &d);
  pc = rm_hx_counterflow_effectiveness(outr[0], outr[1], &pv, &pd);
  CHECK(code == pc && pc != 0);
  CHECK(ov == 7.0 && os == 8.0 && note == 77 && g[0] == 9.0);
}

typedef struct { int id; long bad; } job_t;

static void *worker(void *arg) {
  job_t *job = (job_t *)arg;
  int i;
  for (i = 0; i < 2000; i++) {
    const double v[2] = {1.0 + job->id, 0.5};
    const double s[2] = {0.01, job->id == 3 ? -1.0 : 0.01};
    double ov = 0.0;
    double os = 0.0;
    double g[2] = {0.0, 0.0};
    int32_t note = 0;
    rm_hx_error_detail d;
    int32_t code = rm_hx_counterflow_effectiveness_propagate(v, s, NULL, &ov, &os, &note, g, &d);
    int ok = job->id == 3 ? ((code & 255) == RM_HX_INVALID_INPUT && strcmp(d.field, "std_dev") == 0)
                          : (code == 0 && isfinite(os));
    if (!ok) {
      job->bad++;
    }
  }
  return NULL;
}

static void concurrent(void) {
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
  replay();
  linked_and_exact();
  near_and_corner();
  invalid_atomic();
  concurrent();
  if (failures != 0) {
    printf("uncertain_propagate: %d failures\n", failures);
    return 1;
  }
  printf("uncertain_propagate ok\n");
  return 0;
}
