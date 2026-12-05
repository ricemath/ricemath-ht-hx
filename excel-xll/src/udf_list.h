/* XLL_UDF(c_function, excel_id, shape, summary, arg, arg_help, arg2, arg2_help).
 * Help texts match excel/src/functions.ts, including units. */
#ifndef XLL_UDF
#error "define XLL_UDF before including udf_list.h"
#endif
XLL_UDF(crossflow_cmax_mixed_effectiveness, CROSSFLOW_CMAX_MIXED_EFFECTIVENESS, BB, \
    "Effectiveness of crossflow with only the larger-capacity stream mixed.", "ntu", \
    "Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.", "cr", \
    "Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].")
XLL_UDF(crossflow_cmin_mixed_effectiveness, CROSSFLOW_CMIN_MIXED_EFFECTIVENESS, BB, \
    "Effectiveness of crossflow with only the smaller-capacity stream mixed.", "ntu", \
    "Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.", "cr", \
    "Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].")
XLL_UDF(crossflow_both_mixed_effectiveness, CROSSFLOW_BOTH_MIXED_EFFECTIVENESS, BB, \
    "Effectiveness of crossflow with both streams mixed; it can fall after its maximum.", "ntu", \
    "Number of transfer units UA/Cmin, dimensionless, finite and nonnegative.", "cr", \
    "Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].")
XLL_UDF(crossflow_cmax_mixed_ntu, CROSSFLOW_CMAX_MIXED_NTU, BB, \
    "NTU of crossflow with only the larger-capacity stream mixed, from effectiveness.", \
    "effectiveness", "Dimensionless, finite in [0, 1], below (1-exp(-cr))/cr, or 1 at cr=0.", \
    "cr", "Capacity rate ratio Cmin/Cmax, dimensionless, finite in [0, 1].")
