/* C ABI checks for indexed number forms and their failure protocol. */
#include "ricemath_hx.h"
#include <assert.h>
#include <float.h>
#include <math.h>
#include <stddef.h>
#include <string.h>

static void examples(void) {
    double out = -7.0;
    float single = -7.0f;
    rm_ratio exact = {0, 1};
    const rm_ratio three = {3, 1};
    const rm_ratio one = {1, 1};
    const rm_ratio half = {1, 2};
    rm_hx_error_detail detail;
    memset(&detail, 0x7f, sizeof detail);
    assert(rm_hx_counterflow_effectiveness_ratio(three, one, &out, &detail) == 0);
    assert(out == 0.75 && detail.code == 0 && detail.set == 0);
    assert(rm_hx_counterflow_effectiveness_i64(3, 1, &out, NULL) == 0);
    assert(out == 0.75);
    assert(rm_hx_counterflow_effectiveness_f32(3.0f, 1.0f, &single, NULL) == 0);
    assert(single == 0.75f);
    assert(rm_hx_shell_f_correction_factor_ratio(half, one, &exact, NULL) == 0);
    assert(exact.num == 1 && exact.den == 1);
}

static void failure_protocol(void) {
    double out = 0.75;
    const rm_ratio one = {1, 1};
    const rm_ratio zero_den = {1, 0};
    const rm_ratio big = {INT64_C(9007199254740993), 1};
    const rm_ratio reduced_big = {INT64_MIN + 1, -1};
    rm_hx_error_detail detail;
    assert(rm_hx_counterflow_effectiveness_ratio(big, one, &out, &detail) == 257);
    assert(out == 0.75 && detail.code == 257 && detail.set == 0);
    assert(strcmp(detail.field, "ntu") == 0);
    assert(rm_hx_counterflow_effectiveness_ratio(reduced_big, one, &out, NULL) != 0);
    assert(rm_hx_counterflow_effectiveness_i64(INT64_C(9007199254740993), 1, &out, NULL) == 257);
    assert(rm_hx_counterflow_effectiveness_ratio(one, zero_den, &out, &detail) == 513);
    assert(out == 0.75 && strcmp(detail.field, "cr") == 0);
    assert(rm_hx_counterflow_effectiveness_ratio(zero_den, one, NULL, &detail) == 772);
    assert(detail.code == 772 && strcmp(detail.field, "out") == 0);
}

static void single_range(void) {
    volatile double above = (double)FLT_MAX * 2.0;
    const float narrowed = (float)above;
    float single = 0.75f;
    assert(isinf(narrowed));
    assert(rm_hx_phase_change_ntu_f32(narrowed, &single, NULL) != 0);
    assert(single == 0.75f);
}

int main(void) {
    examples();
    failure_protocol();
    single_range();
    return 0;
}
