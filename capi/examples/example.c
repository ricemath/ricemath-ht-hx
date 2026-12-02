#include "ricemath_hx.h"
#include <inttypes.h>
#include <stdio.h>

int main(void)
{
    double value = 0.0;
    double effectiveness = 0.0;
    float single = 0.0f;
    rm_hx_rating rating = {0.0, 0.0, 0.0};
    rm_hx_error_detail detail;
    int32_t code = 0;
    if (rm_hx_counterflow_effectiveness(2.0, 0.5, &effectiveness, NULL) != 0) { return 1; }
    (void)printf("counterflow effectiveness: %.15g\n", effectiveness);
    if (rm_hx_counterflow_ntu(effectiveness, 0.5, &value, NULL) != 0) { return 1; }
    (void)printf("counterflow NTU: %.15g\n", value);
    if (rm_hx_shell_tube_effectiveness(2.0, 0.5, 2, &value, NULL) != 0) { return 1; }
    (void)printf("shell tube effectiveness: %.15g\n", value);
    if (rm_hx_crossflow_unmixed_effectiveness(2.0, 0.5, &value, NULL) != 0) { return 1; }
    (void)printf("crossflow unmixed effectiveness: %.15g\n", value);
    if (rm_hx_counterflow_lmtd(100.0, 80.0, 20.0, 40.0, &value, NULL) != 0) { return 1; }
    (void)printf("counterflow LMTD: %.15g\n", value);
    if (rm_hx_shell_tube_correction_factor(0.3, 1.5, 1, &value, NULL) != 0) { return 1; }
    (void)printf("shell tube correction factor: %.15g\n", value);
    if (rm_hx_rate(RM_HX_ARRANGEMENT_CROSSFLOW_UNMIXED, 0, 100.0, 20.0,
                   2.0, 3.0, 4.0, &rating, NULL) != 0) { return 1; }
    (void)printf("rating: %.15g %.15g %.15g\n", rating.duty, rating.t_hot_out, rating.t_cold_out);
    if (rm_hx_counterflow_effectiveness_f32(2.0f, 0.5f, &single, NULL) != 0) { return 1; }
    (void)printf("counterflow effectiveness f32: %.6g\n", (double)single);
    code = rm_hx_counterflow_effectiveness(-1.0, 0.5, &value, &detail);
    (void)printf("error: code=%" PRId32 " kind=%" PRId32 " name=%s position=%" PRId32
                 " field=%s reason=%s\n", code, rm_hx_error_kind(code),
                 rm_hx_error_kind_name(code), code / 256 - 1, detail.field, detail.reason);
    return 0;
}
