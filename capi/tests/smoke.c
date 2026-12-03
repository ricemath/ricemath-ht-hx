#include "ricemath_hx.h"
#include <math.h>
#include <stdio.h>
#include <string.h>
#include <stddef.h>
#include <stdint.h>
static int checks = 0;
static int failed = 0;
static void check(int condition, const char *name)
{
    ++checks;
    if (!condition) {
        (void)printf("FAILED: %s\n", name);
        failed = 1;
    }
}
#define CHECK(expr) check((expr), #expr)
#define CALL(name, ...) CHECK(rm_hx_##name(__VA_ARGS__, &out, NULL) == 0); CHECK(isfinite(out))
#define TEST(S, TYPE, RATING, ZERO, ONE, TWO, HALF, HUNDRED, TWENTY, FORTY, tolerance) \
static void test##S(void) \
{ \
    typedef TYPE scalar; \
    int32_t (*shell)(scalar, scalar, uint32_t, scalar *, rm_hx_error_detail *) = \
        rm_hx_shell_tube_effectiveness##S; \
    TYPE out = (ZERO); \
    rm_hx_peak##S peak; \
    rm_hx_pair##S pair; \
    RATING rating = {(ZERO), (ZERO), (ZERO)}; \
    CHECK(sizeof(RATING) == 3 * sizeof(TYPE)); \
    CHECK(offsetof(RATING, t_hot_out) == sizeof(TYPE)); \
    CHECK(offsetof(RATING, t_cold_out) == 2 * sizeof(TYPE)); \
    CALL(counterflow_effectiveness##S, (ONE), (ONE)); CHECK(out == (HALF)); \
    CALL(counterflow_lmtd##S, (HUNDRED), (HUNDRED) - (TWENTY), (TWENTY), (FORTY)); \
    CHECK(out == (HUNDRED) - (FORTY)); \
    CALL(log_mean_temperature_difference##S, (TWO) + (TWO) + (TWO) + (ONE), (TWO) + (TWO) + (TWO) + (ONE)); \
    CHECK(out == (TWO) + (TWO) + (TWO) + (ONE)); \
    CALL(phase_change_effectiveness##S, (ZERO)); CHECK(out == (ZERO)); \
    CHECK(rm_hx_rate##S(RM_HX_ARRANGEMENT_COUNTERFLOW, 0, (HUNDRED), (TWENTY), (TWO), (TWO), \
                      (TWO), &rating, NULL) == 0); \
    CHECK(rating.duty == (HUNDRED) - (TWENTY)); \
    CHECK(rating.t_hot_out == (HUNDRED) - (FORTY)); \
    CHECK(rating.t_cold_out == (HUNDRED) - (FORTY)); \
    CALL(counterflow_effectiveness##S, (TWO), (HALF)); \
    CALL(counterflow_ntu##S, out, (HALF)); CHECK(fabs((double)out - 2.0) <= (tolerance)); \
    CALL(parallel_flow_effectiveness##S, (TWO), (HALF)); \
    CALL(parallel_flow_ntu##S, out, (HALF)); CHECK(fabs((double)out - 2.0) <= (tolerance)); \
    CALL(phase_change_effectiveness##S, (TWO)); \
    CALL(phase_change_ntu##S, out); CHECK(fabs((double)out - 2.0) <= (tolerance)); \
    CALL(crossflow_unmixed_effectiveness##S, (TWO), (HALF)); \
    CALL(crossflow_unmixed_ntu##S, out, (HALF)); CHECK(fabs((double)out - 2.0) <= (tolerance)); \
    CALL(crossflow_cmax_mixed_effectiveness##S, (TWO), (HALF)); \
    CALL(crossflow_cmax_mixed_ntu##S, out, (HALF)); CHECK(fabs((double)out - 2.0) <= (tolerance)); \
    CALL(crossflow_cmin_mixed_effectiveness##S, (TWO), (HALF)); \
    CALL(crossflow_cmin_mixed_ntu##S, out, (HALF)); CHECK(fabs((double)out - 2.0) <= (tolerance)); \
    CALL(crossflow_both_mixed_effectiveness##S, (TWO), (HALF)); \
    CALL(crossflow_both_mixed_ntu##S, (HALF), (HALF)); \
    CALL(crossflow_unmixed_effectiveness_approx##S, (TWO), (HALF)); \
    CALL(correction_factor##S, RM_HX_ARRANGEMENT_PARALLEL_FLOW, 0, (HALF), (HALF)); \
    CHECK(rm_hx_crossflow_both_mixed_peak##S((HALF), &peak, NULL) == 0); \
    CHECK(peak.ntu > (ZERO)); CHECK(peak.effectiveness > (HALF)); \
    CHECK(shell((TWO), (HALF), 2, &out, NULL) == 0); CHECK(isfinite(out)); \
    CALL(shell_tube_ntu##S, out, (HALF), 2); CHECK(fabs((double)out - 2.0) <= (tolerance)); \
    CALL(shell_tube_correction_factor##S, (HALF), (HALF), 2); \
    CALL(shell_tube_max_p##S, (HALF), 2); \
    CALL(parallel_flow_lmtd##S, (HUNDRED), (HUNDRED) - (TWENTY), (TWENTY), (FORTY)); \
    CALL(effectiveness##S, RM_HX_ARRANGEMENT_COUNTERFLOW, 2, (TWO), (HALF)); \
    CHECK(rm_hx_p_and_r##S((TYPE)20.0, (TYPE)40.0, (TYPE)100.0, (TYPE)80.0, &pair, NULL) == 0); \
    CALL(mean_temperature_difference##S, 0, 0, (TYPE)100.0, (TYPE)80.0, (TYPE)20.0, (TYPE)40.0); \
    CALL(ua_from_temperatures##S, 0, 0, (TYPE)100.0, (TYPE)80.0, (TYPE)20.0, (TYPE)40.0, (TYPE)120.0); \
    CALL(series_counterflow_effectiveness##S, (TYPE)0.2, (TYPE)0.5, 2); \
    CALL(series_counterflow_unit_effectiveness##S, (TYPE)0.2, (TYPE)0.5, 2); \
    CALL(series_parallel_effectiveness##S, (TYPE)0.2, (TYPE)0.5, 2); \
    CALL(series_parallel_unit_effectiveness##S, (TYPE)0.2, (TYPE)0.5, 2); \
    CALL(counterflow_effectiveness##S, (TYPE)0.0, (TYPE)1.0); \
    CHECK(rm_hx_counterflow_temperatures_at##S((TYPE)100.0, (TYPE)20.0, (TYPE)2.0, (TYPE)4.0, (TYPE)3.0, (TYPE)0.0, &pair, NULL) == 0); \
    CHECK(rm_hx_parallel_flow_temperatures_at##S((TYPE)100.0, (TYPE)20.0, (TYPE)2.0, (TYPE)4.0, (TYPE)3.0, (TYPE)0.0, &pair, NULL) == 0); \
    CALL(effectiveness##S, 0, 0, (TYPE)1.0, (TYPE)0.5); \
    CALL(ntu##S, 0, 0, (TYPE)0.2, (TYPE)0.5); \
    CALL(size_ua##S, 0, 0, (TYPE)100.0, (TYPE)20.0, (TYPE)2.0, (TYPE)4.0, (TYPE)50.0); \
    out = -(ONE); \
    CHECK(rm_hx_counterflow_effectiveness##S(-(ONE), (HALF), &out, NULL) == 257); \
    CHECK(out == -(ONE)); \
    CHECK(rm_hx_shell_tube_effectiveness##S((ONE), (HALF), 0, &out, NULL) == 769); \
    CHECK(out == -(ONE)); \
    CHECK(rm_hx_effectiveness##S(9, 2, (TWO), (HALF), &out, NULL) == 257); \
    CHECK(out == -(ONE)); \
    CHECK(rm_hx_counterflow_effectiveness##S((ONE), (HALF), NULL, NULL) == 772); \
}
TEST(, double, rm_hx_rating, 0.0, 1.0, 2.0, 0.5, 100.0, 20.0, 40.0, 1e-9)
TEST(_f32, float, rm_hx_rating_f32, 0.0f, 1.0f, 2.0f, 0.5f, 100.0f, 20.0f, 40.0f, 1e-3)
static void test_detail(void)
{
    rm_hx_error_detail detail;
    double out = 0.0;
    CHECK(sizeof(rm_hx_error_detail) == 208);
    CHECK(offsetof(rm_hx_error_detail, code) == 0);
    CHECK(offsetof(rm_hx_error_detail, set) == 4);
    CHECK(offsetof(rm_hx_error_detail, expected) == 8);
    CHECK(offsetof(rm_hx_error_detail, found) == 16);
    CHECK(offsetof(rm_hx_error_detail, index) == 24);
    CHECK(offsetof(rm_hx_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_hx_error_detail, found_value) == 40);
    CHECK(offsetof(rm_hx_error_detail, field) == 48);
    CHECK(offsetof(rm_hx_error_detail, reason) == 80);
    CHECK(rm_hx_counterflow_effectiveness(-1.0, 0.5, &out, &detail) == 257);
    CHECK(detail.code == 257);
    CHECK(strcmp(detail.field, "ntu") == 0);
    CHECK(detail.reason[0] != '\0');
    CHECK(detail.set == 0);
    CHECK(rm_hx_counterflow_effectiveness(2.0, 0.5, NULL, &detail) == 772);
    CHECK(detail.code == 772);
    CHECK(strcmp(detail.field, "out") == 0);
    CHECK(rm_hx_counterflow_effectiveness(2.0, 0.5, &out, &detail) == 0);
    for (size_t i = 0; i < sizeof(detail); ++i) {
        CHECK(((const unsigned char *)&detail)[i] == 0);
    }
}
int main(void)
{
    static const char *const names[] = {"ok", "invalid_input", "no_value", "no_convergence",
                                       "null_pointer", "panic", "unknown_error"};
    CHECK(sizeof(rm_hx_rating) == 24);
    CHECK(sizeof(rm_hx_rating_f32) == 12);
    test();
    test_f32();
    test_detail();
    CHECK(rm_hx_error_kind(257) == 1);
    CHECK(strcmp(rm_hx_error_kind_name(257), "invalid_input") == 0);
    for (int32_t code = 0; code < 7; ++code) {
        CHECK(strcmp(rm_hx_error_kind_name(code), names[code]) == 0);
    }
    CHECK(strcmp(rm_hx_error_kind_name(99), "unknown") == 0);
    CHECK(rm_hx_version()[0] != '\0');
    (void)printf("%d checks\n", checks);
    return failed;
}
