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
#define CALL2(name, ...) CHECK(rm_hx_##name(__VA_ARGS__, pair, NULL) == 0); CHECK(isfinite(pair[0]) && isfinite(pair[1]))
#define TEST(S,TYPE, RATING, ZERO, ONE, TWO, HALF, HUNDRED, TWENTY, FORTY, tolerance) \
static void test##S(void) \
{ \
    typedef TYPE scalar; \
    int32_t (*shell)(scalar, scalar, uint32_t, scalar *, rm_hx_error_detail *) = \
        rm_hx_shell_tube_effectiveness##S; \
    TYPE out = (ZERO); \
    TYPE pair[2] = {(ZERO), (ZERO)}; \
    rm_hx_peak##S peak; \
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
    CALL2(p_and_r##S, (TWENTY), (FORTY), (HUNDRED), (HUNDRED) - (FORTY)); \
    CALL(mean_temperature_difference##S, RM_HX_ARRANGEMENT_COUNTERFLOW, 0, (HUNDRED), (HUNDRED) - (FORTY), (TWENTY), (FORTY)); \
    CALL(ua_from_temperatures##S, RM_HX_ARRANGEMENT_COUNTERFLOW, 0, (HUNDRED), (HUNDRED) - (FORTY), (TWENTY), (FORTY), (FORTY)); \
    CALL(series_counterflow_effectiveness##S, (HALF), (HALF), 2); \
    CALL(series_counterflow_unit_effectiveness##S, (HALF), (HALF), 2); \
    CALL(series_parallel_effectiveness##S, (HALF), (HALF), 2); \
    CALL(series_parallel_unit_effectiveness##S, (HALF), (HALF), 2); \
    CALL2(counterflow_temperatures_at##S, (HUNDRED), (TWENTY), (TWO), (TWO) + (ONE), (TWO) + (TWO), (HALF)); \
    CALL2(parallel_flow_temperatures_at##S, (HUNDRED), (TWENTY), (TWO), (TWO) + (ONE), (TWO) + (TWO), (HALF)); \
    CALL(ntu##S, RM_HX_ARRANGEMENT_COUNTERFLOW, 0, (HALF), (HALF)); \
    CALL(size_ua##S, RM_HX_ARRANGEMENT_COUNTERFLOW, 0, (HUNDRED), (TWENTY), (TWO), (TWO) + (ONE), (FORTY)); \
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
/* D5.3: each arrangement code 0 to 6 gives the value of its Rust `Arrangement` variant, that is
 * the same bits as the function of that variant; code 7 is invalid input at field "arrangement". */
static void test_codes(void)
{
    static const double ntus[] = {0.25, 1.0, 3.0};
    rm_hx_error_detail detail;
    for (size_t i = 0; i < sizeof(ntus) / sizeof(ntus[0]); ++i) {
        double want[7] = {0};
        double ntu = ntus[i];
        CHECK(rm_hx_counterflow_effectiveness(ntu, 0.5, &want[RM_HX_ARRANGEMENT_COUNTERFLOW], NULL) == 0);
        CHECK(rm_hx_parallel_flow_effectiveness(ntu, 0.5, &want[RM_HX_ARRANGEMENT_PARALLEL_FLOW], NULL) == 0);
        CHECK(rm_hx_shell_tube_effectiveness(ntu, 0.5, 2, &want[RM_HX_ARRANGEMENT_SHELL_TUBE], NULL) == 0);
        CHECK(rm_hx_crossflow_unmixed_effectiveness(ntu, 0.5, &want[RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED], NULL) == 0);
        CHECK(rm_hx_crossflow_cmax_mixed_effectiveness(ntu, 0.5, &want[RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED], NULL) == 0);
        CHECK(rm_hx_crossflow_cmin_mixed_effectiveness(ntu, 0.5, &want[RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED], NULL) == 0);
        CHECK(rm_hx_crossflow_both_mixed_effectiveness(ntu, 0.5, &want[RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED], NULL) == 0);
        float want32[7] = {0};
        float n32 = (float)ntu;
        CHECK(rm_hx_counterflow_effectiveness_f32(n32, 0.5f, &want32[RM_HX_ARRANGEMENT_COUNTERFLOW], NULL) == 0);
        CHECK(rm_hx_parallel_flow_effectiveness_f32(n32, 0.5f, &want32[RM_HX_ARRANGEMENT_PARALLEL_FLOW], NULL) == 0);
        CHECK(rm_hx_shell_tube_effectiveness_f32(n32, 0.5f, 2, &want32[RM_HX_ARRANGEMENT_SHELL_TUBE], NULL) == 0);
        CHECK(rm_hx_crossflow_unmixed_effectiveness_f32(n32, 0.5f, &want32[RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED], NULL) == 0);
        CHECK(rm_hx_crossflow_cmax_mixed_effectiveness_f32(n32, 0.5f, &want32[RM_HX_ARRANGEMENT_CROSSFLOW_CMAX_MIXED], NULL) == 0);
        CHECK(rm_hx_crossflow_cmin_mixed_effectiveness_f32(n32, 0.5f, &want32[RM_HX_ARRANGEMENT_CROSSFLOW_CMIN_MIXED], NULL) == 0);
        CHECK(rm_hx_crossflow_both_mixed_effectiveness_f32(n32, 0.5f, &want32[RM_HX_ARRANGEMENT_CROSSFLOW_BOTH_MIXED], NULL) == 0);
        for (int32_t code = 0; code < 7; ++code) {
            double got = -1.0;
            float got32 = -1.0f;
            CHECK(rm_hx_effectiveness(code, 2, ntu, 0.5, &got, NULL) == 0);
            uint64_t got_bits = 0;
            uint64_t want_bits = 1;
            memcpy(&got_bits, &got, sizeof(got_bits));
            memcpy(&want_bits, &want[code], sizeof(want_bits));
            CHECK(got_bits == want_bits);
            CHECK(rm_hx_effectiveness_f32(code, 2, n32, 0.5f, &got32, NULL) == 0);
            uint32_t got32_bits = 0;
            uint32_t want32_bits = 1;
            memcpy(&got32_bits, &got32, sizeof(got32_bits));
            memcpy(&want32_bits, &want32[code], sizeof(want32_bits));
            CHECK(got32_bits == want32_bits);
        }
    }
    double unused = 0.0;
    CHECK(rm_hx_effectiveness(7, 2, 1.0, 0.5, &unused, &detail) == 257);
    CHECK(strcmp(detail.field, "arrangement") == 0);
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
    test_codes();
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
