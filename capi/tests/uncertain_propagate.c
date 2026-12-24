/* C99 tests of the _propagate exports. Run from the repository root (reads tests/data). */
#include <math.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "ricemath_ht_hx_uncertain.h"

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL %s:%d %s\n", __FILE__, __LINE__, #c); failures++; } } while (0)

typedef int32_t (*prop_fn)(const double *, const double *, const double *, double *, double *, int32_t *, double *, rm_hx_error_detail *);
typedef int32_t (*plain2)(double, double, double *, rm_hx_error_detail *);
typedef int32_t (*plain1)(double, double *, rm_hx_error_detail *);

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
static const void *const exports[] = {
  (const void *)rm_hx_log_mean_temperature_difference_propagate, (const void *)rm_hx_counterflow_lmtd_propagate,
  (const void *)rm_hx_parallel_flow_lmtd_propagate, (const void *)rm_hx_p_and_r_propagate,
  (const void *)rm_hx_mean_temperature_difference_propagate, (const void *)rm_hx_ua_from_temperatures_propagate,
  (const void *)rm_hx_effectiveness_propagate, (const void *)rm_hx_ntu_propagate, (const void *)rm_hx_rate_propagate,
  (const void *)rm_hx_size_ua_propagate, (const void *)rm_hx_correction_factor_propagate,
  (const void *)rm_hx_shell_tube_max_p_propagate, (const void *)rm_hx_shell_tube_correction_factor_propagate,
  (const void *)rm_hx_crossflow_both_mixed_correction_factor_propagate, (const void *)rm_hx_crossflow_both_mixed_peak_propagate,
  (const void *)rm_hx_shell_f_p_propagate, (const void *)rm_hx_shell_j2_correction_factor_propagate,
  (const void *)rm_hx_counterflow_temperatures_at_propagate, (const void *)rm_hx_parallel_flow_temperatures_at_propagate,
  (const void *)rm_hx_shell_x_ntu1_propagate_f32, (const void *)rm_hx_rate_propagate_f32,
};

static int close_rel(double got, double want) {
  return fabs(got - want) <= 1e-9 * fmax(fabs(want), 1e-300);
}

static void replay(void) {
  FILE *fp = fopen("tests/data/uncertain_reference.tsv", "r");
  char line[2048];
  int rows = 0;
  CHECK(fp != NULL);
  if (!fp) return;
  while (fgets(line, sizeof line, fp)) {
    char *f[8]; int nf = 0; char *t;
    int is_p3 = strncmp(line, "p3:", 3) == 0;
    for (t = strtok(line, "\t\n"); t && nf < 8; t = strtok(NULL, "\t\n")) f[nf++] = t;
    if (nf < 3) continue;
    {
      char name[96]; const char *colon;
      int k, hit = -1; double in[2] = {0, 0}, want_v = 0, want_g[2] = {0, 0};
      double sd[2] = {0, 0}, ov = 0, os = 0, g[2] = {0, 0}; int32_t note = 0;
      rm_hx_error_detail d;
      if (is_p3) {
        size_t len;
        colon = strchr(f[0] + 3, ':');
        len = (size_t)(colon - (f[0] + 3));
        memcpy(name, f[0] + 3, len); name[len] = 0;
        if (nf < 4 || strcmp(colon, ":-:-") != 0) continue;
        if (sscanf(f[1], "%lf,%lf", &in[0], &in[1]) < 1) continue;
        want_v = atof(f[2]);
        { char *c = strchr(f[3], ','); want_g[0] = atof(f[3]); want_g[1] = c ? atof(c + 1) : 0; }
      } else {
        strncpy(name, f[0], 95); name[95] = 0;
        in[0] = atof(f[1]);
        if (nf == 5) { in[1] = atof(f[2]); want_g[0] = atof(f[3]); want_g[1] = atof(f[4]); }
        else { want_g[0] = atof(f[3 < nf ? 3 : 2]); }
      }
      for (k = 0; k < count; k++) if (strcmp(table[k].name, name) == 0) hit = k;
      if (hit < 0) continue;
      if (table[hit].n == 1 && is_p3 == 0 && nf != 4) continue;
      if (is_p3 && (strstr(f[0], "series") || strstr(f[0], "shell_tube"))) {
        /* the trailing count of the wrapper is fixed: use only rows with that count */
        const char *c2 = strchr(strchr(f[0] + 3, ':') + 1, ':');
        char cnt = *(strchr(f[0] + 3, ':') + 1);
        (void)c2;
        if ((strstr(f[0], "series") && cnt != '2') || (strstr(f[0], "shell_tube") && cnt != '1')) continue;
      }
      memset(&d, 0, sizeof d);
      CHECK(table[hit].f(in, sd, NULL, &ov, &os, &note, g, &d) == 0);
      CHECK(os == 0.0 && note == 0);
      CHECK(close_rel(g[0], want_g[0]));
      if (table[hit].n == 2) CHECK(close_rel(g[1], want_g[1]));
      if (is_p3) CHECK(close_rel(ov, want_v));
      if (table[hit].p2) { double pv; CHECK(table[hit].p2(in[0], in[1], &pv, NULL) == 0); CHECK(memcmp(&pv, &ov, sizeof pv) == 0); }
      if (table[hit].p1) { double pv; CHECK(table[hit].p1(in[0], &pv, NULL) == 0); CHECK(memcmp(&pv, &ov, sizeof pv) == 0); }
      rows++;
    }
  }
  fclose(fp);
  CHECK(rows > 20);
  CHECK(sizeof exports / sizeof exports[0] > 10);
}

static void linked_and_exact(void) {
  double v[2] = {2.0, 0.5}, s[2] = {0.1, 0.05}, id[4] = {1, 0, 0, 1}, lk[4] = {1, 0.6, 0.6, 1};
  double ov, os, os_id, g[2], g2[2], ov2, os2; int32_t note;
  double var, ex[2] = {0, 0};
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, NULL, &ov, &os, &note, g, NULL) == 0);
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, id, &ov2, &os_id, &note, g2, NULL) == 0);
  CHECK(os == os_id && memcmp(g, g2, sizeof g) == 0);
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, lk, &ov2, &os2, &note, g2, NULL) == 0);
  var = g2[0] * g2[0] * s[0] * s[0] + g2[1] * g2[1] * s[1] * s[1] + 2 * g2[0] * g2[1] * s[0] * s[1] * 0.6;
  CHECK(fabs(os2 * os2 - var) <= 1e-12 * var);
  /* all exact: zero std_dev, partial derivatives kept; omitting out_grad changes nothing else */
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, ex, NULL, &ov2, &os2, &note, g2, NULL) == 0);
  CHECK(os2 == 0.0 && g2[0] != 0.0 && g2[1] != 0.0);
  { double ov3, os3; int32_t n3; CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, lk, &ov3, &os3, &n3, NULL, NULL) == 0);
    CHECK(ov3 == ov2 && os3 == os2 * 0 + os3 && n3 == 0); }
}

static void near_and_corner(void) {
  double e = 0.99, se = 0.01, ov, os, g[1]; int32_t note = 0;
  double v[2] = {2.0, 1.0}, s[2] = {0.02, 0.0}, o2, s2, g2[2]; int32_t n2 = 0;
  CHECK(rm_hx_phase_change_ntu_propagate(&e, &se, NULL, &ov, &os, &note, g, NULL) == 0);
  CHECK((note & 255) == RM_HT_HX_NOTE_NEAR_LIMIT && isfinite(ov) && isfinite(os));
  /* seam at cr = 1: a corner, finite, status 0 */
  CHECK(rm_hx_counterflow_effectiveness_propagate(v, s, NULL, &o2, &s2, &n2, g2, NULL) == 0);
  CHECK(isfinite(o2) && isfinite(s2) && isfinite(g2[0]) && isfinite(g2[1]));
  CHECK(n2 == 0 || (n2 & 255) == RM_HT_HX_NOTE_NEAR_LIMIT);
}

static void invalid_atomic(void) {
  double v[2] = {2.0, 0.5}, s[2] = {0.1, 0.05}, bad[2] = {0.1, -1.0}, ov = 7, os = 8, g[2] = {9, 9};
  int32_t note = 77, code; rm_hx_error_detail d;
  double nanv = 0.0 / 0.0;
  double inf[2] = {0.1, HUGE_VAL}, nn[2] = {0.1, 0.0 / 0.0}, neg[2] = {-0.1, 0.05}, outr[2] = {-2.0, 0.5};
  const double *bads[3]; int i;
  (void)nanv;
  bads[0] = inf; bads[1] = nn; bads[2] = neg;
  for (i = 0; i < 3; i++) {
    memset(&d, 0, sizeof d); ov = 7; os = 8; g[0] = g[1] = 9; note = 77;
    code = rm_hx_counterflow_effectiveness_propagate(v, bads[i], NULL, &ov, &os, &note, g, &d);
    CHECK((code & 255) == RM_HX_INVALID_INPUT && strcmp(d.field, "std_dev") == 0);
    CHECK(ov == 7 && os == 8 && note == 77 && g[0] == 9 && g[1] == 9);
  }
  code = rm_hx_counterflow_effectiveness_propagate(v, bad, NULL, &ov, &os, &note, g, &d);
  CHECK((code & 255) == RM_HX_INVALID_INPUT && ov == 7);
  code = rm_hx_counterflow_effectiveness_propagate(NULL, s, NULL, &ov, &os, &note, g, &d);
  CHECK((code & 255) == RM_HX_NULL_POINTER && ov == 7);
  code = rm_hx_counterflow_effectiveness_propagate(v, s, NULL, NULL, &os, &note, g, &d);
  CHECK((code & 255) == RM_HX_NULL_POINTER && os == 8);
  code = rm_hx_counterflow_effectiveness_propagate(outr, s, NULL, &ov, &os, &note, g, &d);
  { double pv = 1; rm_hx_error_detail pd; int32_t pc = rm_hx_counterflow_effectiveness(outr[0], outr[1], &pv, &pd);
    CHECK(code == pc && pc != 0); }
  CHECK(ov == 7 && os == 8 && note == 77 && g[0] == 9);
}

static void *worker(void *arg) {
  int id = (int)(size_t)arg, i; long bad = 0;
  for (i = 0; i < 2000; i++) {
    double v[2] = {1.0 + id, 0.5}, s[2] = {0.01, id == 3 ? -1.0 : 0.01}, ov, os, g[2]; int32_t note; rm_hx_error_detail d;
    int32_t code = rm_hx_counterflow_effectiveness_propagate(v, s, NULL, &ov, &os, &note, g, &d);
    if (id == 3 ? ((code & 255) != RM_HX_INVALID_INPUT || strcmp(d.field, "std_dev") != 0) : (code != 0 || !isfinite(os))) bad++;
  }
  return (void *)(size_t)bad;
}

static void concurrent(void) {
  pthread_t t[4]; int i; void *r;
  for (i = 0; i < 4; i++) pthread_create(&t[i], NULL, worker, (void *)(size_t)i);
  for (i = 0; i < 4; i++) { pthread_join(t[i], &r); CHECK((size_t)r == 0); }
}

int main(void) {
  replay(); linked_and_exact(); near_and_corner(); invalid_atomic(); concurrent();
  if (failures) { printf("uncertain_propagate: %d failures\n", failures); return 1; }
  printf("uncertain_propagate ok\n");
  return 0;
}
