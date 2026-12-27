// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources and the C headers.
// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx.kotlin

import com.ricemath.hthx.Hthx

/**
 * Heat exchanger calculations of the RiceMath C library, through the Java package.
 *
 * Each function has a `Double` form, a `Float` form and a `Measured` form (a number
 * with a standard deviation). A function throws [HtHxException] when the library
 * rejects an input.
 */
object Hx {
    /**
     * Returns the version text of the native library.
     *
     * C function: `rm_hx_version`.
     * @return the version, for example `0.1.1`
     */
    fun version(): String =
        Hthx.version()
    /**
     * Counterflow effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_counterflow_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowEffectiveness(ntu: Double, cr: Double): Double =
        Hthx.counterflowEffectiveness(ntu, cr)
    /**
     * Counterflow effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_counterflow_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowEffectiveness(ntu: Float, cr: Float): Float =
        Hthx.counterflowEffectiveness(ntu, cr)
    /**
     * Parallel-flow effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_parallel_flow_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowEffectiveness(ntu: Double, cr: Double): Double =
        Hthx.parallelFlowEffectiveness(ntu, cr)
    /**
     * Parallel-flow effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_parallel_flow_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowEffectiveness(ntu: Float, cr: Float): Float =
        Hthx.parallelFlowEffectiveness(ntu, cr)
    /**
     * Phase-change effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_phase_change_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun phaseChangeEffectiveness(ntu: Double): Double =
        Hthx.phaseChangeEffectiveness(ntu)
    /**
     * Phase-change effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_phase_change_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun phaseChangeEffectiveness(ntu: Float): Float =
        Hthx.phaseChangeEffectiveness(ntu)
    /**
     * Counterflow NTU (dimensionless) (double precision).
     *
     * C function: `rm_hx_counterflow_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowNtu(effectiveness: Double, cr: Double): Double =
        Hthx.counterflowNtu(effectiveness, cr)
    /**
     * Counterflow NTU (dimensionless) (single precision).
     *
     * C function: `rm_hx_counterflow_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowNtu(effectiveness: Float, cr: Float): Float =
        Hthx.counterflowNtu(effectiveness, cr)
    /**
     * Parallel-flow NTU (dimensionless) (double precision).
     *
     * C function: `rm_hx_parallel_flow_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowNtu(effectiveness: Double, cr: Double): Double =
        Hthx.parallelFlowNtu(effectiveness, cr)
    /**
     * Parallel-flow NTU (dimensionless) (single precision).
     *
     * C function: `rm_hx_parallel_flow_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowNtu(effectiveness: Float, cr: Float): Float =
        Hthx.parallelFlowNtu(effectiveness, cr)
    /**
     * Phase-change NTU (dimensionless) (double precision).
     *
     * C function: `rm_hx_phase_change_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun phaseChangeNtu(effectiveness: Double): Double =
        Hthx.phaseChangeNtu(effectiveness)
    /**
     * Phase-change NTU (dimensionless) (single precision).
     *
     * C function: `rm_hx_phase_change_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun phaseChangeNtu(effectiveness: Float): Float =
        Hthx.phaseChangeNtu(effectiveness)
    /**
     * Log mean temperature difference in the input temperature unit (double precision).
     *
     * C function: `rm_hx_log_mean_temperature_difference`.
     * @param dtA the input value; see the page of this function
     * @param dtB the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun logMeanTemperatureDifference(dtA: Double, dtB: Double): Double =
        Hthx.logMeanTemperatureDifference(dtA, dtB)
    /**
     * Log mean temperature difference in the input temperature unit (single precision).
     *
     * C function: `rm_hx_log_mean_temperature_difference_f32`.
     * @param dtA the input value; see the page of this function
     * @param dtB the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun logMeanTemperatureDifference(dtA: Float, dtB: Float): Float =
        Hthx.logMeanTemperatureDifference(dtA, dtB)
    /**
     * Counterflow LMTD in the input temperature unit (double precision).
     *
     * C function: `rm_hx_counterflow_lmtd`.
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowLmtd(tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double): Double =
        Hthx.counterflowLmtd(tHotIn, tHotOut, tColdIn, tColdOut)
    /**
     * Counterflow LMTD in the input temperature unit (single precision).
     *
     * C function: `rm_hx_counterflow_lmtd_f32`.
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowLmtd(tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float): Float =
        Hthx.counterflowLmtd(tHotIn, tHotOut, tColdIn, tColdOut)
    /**
     * Parallel-flow LMTD in the input temperature unit (double precision).
     *
     * C function: `rm_hx_parallel_flow_lmtd`.
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowLmtd(tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double): Double =
        Hthx.parallelFlowLmtd(tHotIn, tHotOut, tColdIn, tColdOut)
    /**
     * Parallel-flow LMTD in the input temperature unit (single precision).
     *
     * C function: `rm_hx_parallel_flow_lmtd_f32`.
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowLmtd(tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float): Float =
        Hthx.parallelFlowLmtd(tHotIn, tHotOut, tColdIn, tColdOut)
    /**
     * Crossflow unmixed effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_unmixed_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedEffectiveness(ntu: Double, cr: Double): Double =
        Hthx.crossflowUnmixedEffectiveness(ntu, cr)
    /**
     * Crossflow unmixed effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_unmixed_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedEffectiveness(ntu: Float, cr: Float): Float =
        Hthx.crossflowUnmixedEffectiveness(ntu, cr)
    /**
     * Crossflow cmax mixed effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_cmax_mixed_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCmaxMixedEffectiveness(ntu: Double, cr: Double): Double =
        Hthx.crossflowCmaxMixedEffectiveness(ntu, cr)
    /**
     * Crossflow cmax mixed effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_cmax_mixed_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCmaxMixedEffectiveness(ntu: Float, cr: Float): Float =
        Hthx.crossflowCmaxMixedEffectiveness(ntu, cr)
    /**
     * Crossflow cmin mixed effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_cmin_mixed_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCminMixedEffectiveness(ntu: Double, cr: Double): Double =
        Hthx.crossflowCminMixedEffectiveness(ntu, cr)
    /**
     * Crossflow cmin mixed effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_cmin_mixed_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCminMixedEffectiveness(ntu: Float, cr: Float): Float =
        Hthx.crossflowCminMixedEffectiveness(ntu, cr)
    /**
     * Crossflow both mixed effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedEffectiveness(ntu: Double, cr: Double): Double =
        Hthx.crossflowBothMixedEffectiveness(ntu, cr)
    /**
     * Crossflow both mixed effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedEffectiveness(ntu: Float, cr: Float): Float =
        Hthx.crossflowBothMixedEffectiveness(ntu, cr)
    /**
     * Crossflow cmax mixed ntu (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_cmax_mixed_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCmaxMixedNtu(effectiveness: Double, cr: Double): Double =
        Hthx.crossflowCmaxMixedNtu(effectiveness, cr)
    /**
     * Crossflow cmax mixed ntu (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_cmax_mixed_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCmaxMixedNtu(effectiveness: Float, cr: Float): Float =
        Hthx.crossflowCmaxMixedNtu(effectiveness, cr)
    /**
     * Crossflow cmin mixed ntu (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_cmin_mixed_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCminMixedNtu(effectiveness: Double, cr: Double): Double =
        Hthx.crossflowCminMixedNtu(effectiveness, cr)
    /**
     * Crossflow cmin mixed ntu (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_cmin_mixed_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCminMixedNtu(effectiveness: Float, cr: Float): Float =
        Hthx.crossflowCminMixedNtu(effectiveness, cr)
    /**
     * Crossflow unmixed ntu (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_unmixed_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedNtu(effectiveness: Double, cr: Double): Double =
        Hthx.crossflowUnmixedNtu(effectiveness, cr)
    /**
     * Crossflow unmixed ntu (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_unmixed_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedNtu(effectiveness: Float, cr: Float): Float =
        Hthx.crossflowUnmixedNtu(effectiveness, cr)
    /**
     * Shell tube effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_tube_effectiveness`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeEffectiveness(ntu: Double, cr: Double, shellPasses: Int = 1): Double =
        Hthx.shellTubeEffectiveness(ntu, cr, shellPasses)
    /**
     * Shell tube effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_tube_effectiveness_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeEffectiveness(ntu: Float, cr: Float, shellPasses: Int = 1): Float =
        Hthx.shellTubeEffectiveness(ntu, cr, shellPasses)
    /**
     * Shell tube ntu (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_tube_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeNtu(effectiveness: Double, cr: Double, shellPasses: Int = 1): Double =
        Hthx.shellTubeNtu(effectiveness, cr, shellPasses)
    /**
     * Shell tube ntu (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_tube_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeNtu(effectiveness: Float, cr: Float, shellPasses: Int = 1): Float =
        Hthx.shellTubeNtu(effectiveness, cr, shellPasses)
    /**
     * Shell tube correction factor (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_tube_correction_factor`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeCorrectionFactor(p: Double, r: Double, shellPasses: Int = 1): Double =
        Hthx.shellTubeCorrectionFactor(p, r, shellPasses)
    /**
     * Shell tube correction factor (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_tube_correction_factor_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeCorrectionFactor(p: Float, r: Float, shellPasses: Int = 1): Float =
        Hthx.shellTubeCorrectionFactor(p, r, shellPasses)
    /**
     * Shell tube max p (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_tube_max_p`.
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeMaxP(r: Double, shellPasses: Int = 1): Double =
        Hthx.shellTubeMaxP(r, shellPasses)
    /**
     * Shell tube max p (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_tube_max_p_f32`.
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeMaxP(r: Float, shellPasses: Int = 1): Float =
        Hthx.shellTubeMaxP(r, shellPasses)
    /**
     * Effectiveness by arrangement code (dimensionless) (double precision).
     *
     * C function: `rm_hx_effectiveness`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun effectiveness(arrangement: Arrangement, shellPasses: Int = 1, ntu: Double, cr: Double): Double =
        Hthx.effectiveness(arrangement, shellPasses, ntu, cr)
    /**
     * Duty in capacity-rate times temperature units; outlets in inlet temperature units (double precision).
     *
     * C function: `rm_hx_rate`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @return the result record
     * @throws HtHxException when the library rejects an input
     */
    fun rate(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, ua: Double): Rating =
        Hthx.rate(arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, ua).let { Rating(it.duty(), it.tHotOut(), it.tColdOut()) }
    /**
     * Effectiveness by arrangement code (dimensionless) (single precision).
     *
     * C function: `rm_hx_effectiveness_f32`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun effectiveness(arrangement: Arrangement, shellPasses: Int = 1, ntu: Float, cr: Float): Float =
        Hthx.effectiveness(arrangement, shellPasses, ntu, cr)
    /**
     * Duty in capacity-rate times temperature units; outlets in inlet temperature units (single precision).
     *
     * C function: `rm_hx_rate_f32`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @return the result record
     * @throws HtHxException when the library rejects an input
     */
    fun rate(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, ua: Float): RatingF32 =
        Hthx.rate(arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, ua).let { RatingF32(it.duty(), it.tHotOut(), it.tColdOut()) }
    /**
     * P and R of the temperatures; out holds two values, P then R (dimensionless) (double precision).
     *
     * C function: `rm_hx_p_and_r`.
     * @param tIn the input value; see the page of this function
     * @param tOut the input value; see the page of this function
     * @param tOtherIn the input value; see the page of this function
     * @param tOtherOut the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    fun pAndR(tIn: Double, tOut: Double, tOtherIn: Double, tOtherOut: Double): PAndR =
        Hthx.pAndR(tIn, tOut, tOtherIn, tOtherOut).let { PAndR(it[0], it[1]) }
    /**
     * P and R of the temperatures; out holds two values, P then R (dimensionless) (single precision).
     *
     * C function: `rm_hx_p_and_r_f32`.
     * @param tIn the input value; see the page of this function
     * @param tOut the input value; see the page of this function
     * @param tOtherIn the input value; see the page of this function
     * @param tOtherOut the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    fun pAndR(tIn: Float, tOut: Float, tOtherIn: Float, tOtherOut: Float): PAndRF32 =
        Hthx.pAndR(tIn, tOut, tOtherIn, tOtherOut).let { PAndRF32(it[0], it[1]) }
    /**
     * Mean temperature difference by arrangement code, in the input temperature unit (double precision).
     *
     * C function: `rm_hx_mean_temperature_difference`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun meanTemperatureDifference(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double): Double =
        Hthx.meanTemperatureDifference(arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut)
    /**
     * Mean temperature difference by arrangement code, in the input temperature unit (single precision).
     *
     * C function: `rm_hx_mean_temperature_difference_f32`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun meanTemperatureDifference(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float): Float =
        Hthx.meanTemperatureDifference(arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut)
    /**
     * UA from the four temperatures and the duty, by arrangement code (double precision).
     *
     * C function: `rm_hx_ua_from_temperatures`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @param duty the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun uaFromTemperatures(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double, duty: Double): Double =
        Hthx.uaFromTemperatures(arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty)
    /**
     * UA from the four temperatures and the duty, by arrangement code (single precision).
     *
     * C function: `rm_hx_ua_from_temperatures_f32`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @param duty the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun uaFromTemperatures(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float, duty: Float): Float =
        Hthx.uaFromTemperatures(arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty)
    /**
     * Effectiveness of counterflow units in series (dimensionless) (double precision).
     *
     * C function: `rm_hx_series_counterflow_effectiveness`.
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesCounterflowEffectiveness(unitEffectiveness: Double, cr: Double, units: Int): Double =
        Hthx.seriesCounterflowEffectiveness(unitEffectiveness, cr, units)
    /**
     * Effectiveness of counterflow units in series (dimensionless) (single precision).
     *
     * C function: `rm_hx_series_counterflow_effectiveness_f32`.
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesCounterflowEffectiveness(unitEffectiveness: Float, cr: Float, units: Int): Float =
        Hthx.seriesCounterflowEffectiveness(unitEffectiveness, cr, units)
    /**
     * Unit effectiveness of counterflow units in series (dimensionless) (double precision).
     *
     * C function: `rm_hx_series_counterflow_unit_effectiveness`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesCounterflowUnitEffectiveness(effectiveness: Double, cr: Double, units: Int): Double =
        Hthx.seriesCounterflowUnitEffectiveness(effectiveness, cr, units)
    /**
     * Unit effectiveness of counterflow units in series (dimensionless) (single precision).
     *
     * C function: `rm_hx_series_counterflow_unit_effectiveness_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesCounterflowUnitEffectiveness(effectiveness: Float, cr: Float, units: Int): Float =
        Hthx.seriesCounterflowUnitEffectiveness(effectiveness, cr, units)
    /**
     * Effectiveness of parallel-flow units in series (dimensionless) (double precision).
     *
     * C function: `rm_hx_series_parallel_effectiveness`.
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesParallelEffectiveness(unitEffectiveness: Double, cr: Double, units: Int): Double =
        Hthx.seriesParallelEffectiveness(unitEffectiveness, cr, units)
    /**
     * Effectiveness of parallel-flow units in series (dimensionless) (single precision).
     *
     * C function: `rm_hx_series_parallel_effectiveness_f32`.
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesParallelEffectiveness(unitEffectiveness: Float, cr: Float, units: Int): Float =
        Hthx.seriesParallelEffectiveness(unitEffectiveness, cr, units)
    /**
     * Unit effectiveness of parallel-flow units in series (dimensionless) (double precision).
     *
     * C function: `rm_hx_series_parallel_unit_effectiveness`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesParallelUnitEffectiveness(effectiveness: Double, cr: Double, units: Int): Double =
        Hthx.seriesParallelUnitEffectiveness(effectiveness, cr, units)
    /**
     * Unit effectiveness of parallel-flow units in series (dimensionless) (single precision).
     *
     * C function: `rm_hx_series_parallel_unit_effectiveness_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun seriesParallelUnitEffectiveness(effectiveness: Float, cr: Float, units: Int): Float =
        Hthx.seriesParallelUnitEffectiveness(effectiveness, cr, units)
    /**
     * Counterflow temperatures at position z; out holds two values, hot then cold (double precision).
     *
     * C function: `rm_hx_counterflow_temperatures_at`.
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowTemperaturesAt(tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, ua: Double, z: Double): Temperatures =
        Hthx.counterflowTemperaturesAt(tHotIn, tColdIn, cHot, cCold, ua, z).let { Temperatures(it[0], it[1]) }
    /**
     * Counterflow temperatures at position z; out holds two values, hot then cold (single precision).
     *
     * C function: `rm_hx_counterflow_temperatures_at_f32`.
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowTemperaturesAt(tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, ua: Float, z: Float): TemperaturesF32 =
        Hthx.counterflowTemperaturesAt(tHotIn, tColdIn, cHot, cCold, ua, z).let { TemperaturesF32(it[0], it[1]) }
    /**
     * Parallel-flow temperatures at position z; out holds two values, hot then cold (double precision).
     *
     * C function: `rm_hx_parallel_flow_temperatures_at`.
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowTemperaturesAt(tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, ua: Double, z: Double): Temperatures =
        Hthx.parallelFlowTemperaturesAt(tHotIn, tColdIn, cHot, cCold, ua, z).let { Temperatures(it[0], it[1]) }
    /**
     * Parallel-flow temperatures at position z; out holds two values, hot then cold (single precision).
     *
     * C function: `rm_hx_parallel_flow_temperatures_at_f32`.
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowTemperaturesAt(tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, ua: Float, z: Float): TemperaturesF32 =
        Hthx.parallelFlowTemperaturesAt(tHotIn, tColdIn, cHot, cCold, ua, z).let { TemperaturesF32(it[0], it[1]) }
    /**
     * NTU by arrangement code (dimensionless) (double precision).
     *
     * C function: `rm_hx_ntu`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun ntu(arrangement: Arrangement, shellPasses: Int = 1, effectiveness: Double, cr: Double): Double =
        Hthx.ntu(arrangement, shellPasses, effectiveness, cr)
    /**
     * NTU by arrangement code (dimensionless) (single precision).
     *
     * C function: `rm_hx_ntu_f32`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun ntu(arrangement: Arrangement, shellPasses: Int = 1, effectiveness: Float, cr: Float): Float =
        Hthx.ntu(arrangement, shellPasses, effectiveness, cr)
    /**
     * UA that gives the duty, by arrangement code, in capacity-rate units (double precision).
     *
     * C function: `rm_hx_size_ua`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param duty the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun sizeUa(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, duty: Double): Double =
        Hthx.sizeUa(arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, duty)
    /**
     * UA that gives the duty, by arrangement code, in capacity-rate units (single precision).
     *
     * C function: `rm_hx_size_ua_f32`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param duty the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun sizeUa(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, duty: Float): Float =
        Hthx.sizeUa(arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, duty)
    /**
     * Both-mixed peak NTU and effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_peak`.
     * @param cr the input value; see the page of this function
     * @return the result record
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedPeak(cr: Double): Peak =
        Hthx.crossflowBothMixedPeak(cr).let { Peak(it.ntu(), it.effectiveness()) }
    /**
     * Both-mixed peak NTU and effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_peak_f32`.
     * @param cr the input value; see the page of this function
     * @return the result record
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedPeak(cr: Float): PeakF32 =
        Hthx.crossflowBothMixedPeak(cr).let { PeakF32(it.ntu(), it.effectiveness()) }
    /**
     * Both-mixed rising-branch NTU (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_ntu`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedNtu(effectiveness: Double, cr: Double): Double =
        Hthx.crossflowBothMixedNtu(effectiveness, cr)
    /**
     * Both-mixed rising-branch NTU (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_ntu_f32`.
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedNtu(effectiveness: Float, cr: Float): Float =
        Hthx.crossflowBothMixedNtu(effectiveness, cr)
    /**
     * Crossflow both mixed correction factor (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_correction_factor`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedCorrectionFactor(p: Double, r: Double): Double =
        Hthx.crossflowBothMixedCorrectionFactor(p, r)
    /**
     * Crossflow both mixed correction factor (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_both_mixed_correction_factor_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedCorrectionFactor(p: Float, r: Float): Float =
        Hthx.crossflowBothMixedCorrectionFactor(p, r)
    /**
     * Shell f p (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_f_p`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellFP(ntu1: Double, r: Double): Double =
        Hthx.shellFP(ntu1, r)
    /**
     * Shell f p (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_f_p_f32`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellFP(ntu1: Float, r: Float): Float =
        Hthx.shellFP(ntu1, r)
    /**
     * Shell f ntu1 (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_f_ntu1`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellFNtu1(p: Double, r: Double): Double =
        Hthx.shellFNtu1(p, r)
    /**
     * Shell f ntu1 (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_f_ntu1_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellFNtu1(p: Float, r: Float): Float =
        Hthx.shellFNtu1(p, r)
    /**
     * Shell f correction factor (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_f_correction_factor`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellFCorrectionFactor(p: Double, r: Double): Double =
        Hthx.shellFCorrectionFactor(p, r)
    /**
     * Shell f correction factor (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_f_correction_factor_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellFCorrectionFactor(p: Float, r: Float): Float =
        Hthx.shellFCorrectionFactor(p, r)
    /**
     * Shell j p (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_j_p`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJP(ntu1: Double, r: Double): Double =
        Hthx.shellJP(ntu1, r)
    /**
     * Shell j p (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_j_p_f32`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJP(ntu1: Float, r: Float): Float =
        Hthx.shellJP(ntu1, r)
    /**
     * Shell j ntu1 (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_j_ntu1`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJNtu1(p: Double, r: Double): Double =
        Hthx.shellJNtu1(p, r)
    /**
     * Shell j ntu1 (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_j_ntu1_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJNtu1(p: Float, r: Float): Float =
        Hthx.shellJNtu1(p, r)
    /**
     * Shell j correction factor (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_j_correction_factor`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJCorrectionFactor(p: Double, r: Double): Double =
        Hthx.shellJCorrectionFactor(p, r)
    /**
     * Shell j correction factor (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_j_correction_factor_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJCorrectionFactor(p: Float, r: Float): Float =
        Hthx.shellJCorrectionFactor(p, r)
    /**
     * Shell x p (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_x_p`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellXP(ntu1: Double, r: Double): Double =
        Hthx.shellXP(ntu1, r)
    /**
     * Shell x p (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_x_p_f32`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellXP(ntu1: Float, r: Float): Float =
        Hthx.shellXP(ntu1, r)
    /**
     * Shell x ntu1 (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_x_ntu1`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellXNtu1(p: Double, r: Double): Double =
        Hthx.shellXNtu1(p, r)
    /**
     * Shell x ntu1 (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_x_ntu1_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellXNtu1(p: Float, r: Float): Float =
        Hthx.shellXNtu1(p, r)
    /**
     * Shell x correction factor (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_x_correction_factor`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellXCorrectionFactor(p: Double, r: Double): Double =
        Hthx.shellXCorrectionFactor(p, r)
    /**
     * Shell x correction factor (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_x_correction_factor_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellXCorrectionFactor(p: Float, r: Float): Float =
        Hthx.shellXCorrectionFactor(p, r)
    /**
     * Shell j2 p (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_j2_p`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2P(ntu1: Double, r: Double): Double =
        Hthx.shellJ2P(ntu1, r)
    /**
     * Shell j2 p (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_j2_p_f32`.
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2P(ntu1: Float, r: Float): Float =
        Hthx.shellJ2P(ntu1, r)
    /**
     * Shell j2 ntu1 (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_j2_ntu1`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2Ntu1(p: Double, r: Double): Double =
        Hthx.shellJ2Ntu1(p, r)
    /**
     * Shell j2 ntu1 (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_j2_ntu1_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2Ntu1(p: Float, r: Float): Float =
        Hthx.shellJ2Ntu1(p, r)
    /**
     * Shell j2 correction factor (dimensionless) (double precision).
     *
     * C function: `rm_hx_shell_j2_correction_factor`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2CorrectionFactor(p: Double, r: Double): Double =
        Hthx.shellJ2CorrectionFactor(p, r)
    /**
     * Shell j2 correction factor (dimensionless) (single precision).
     *
     * C function: `rm_hx_shell_j2_correction_factor_f32`.
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2CorrectionFactor(p: Float, r: Float): Float =
        Hthx.shellJ2CorrectionFactor(p, r)
    /**
     * Approximate unmixed effectiveness (dimensionless) (double precision).
     *
     * C function: `rm_hx_crossflow_unmixed_effectiveness_approx`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedEffectivenessApprox(ntu: Double, cr: Double): Double =
        Hthx.crossflowUnmixedEffectivenessApprox(ntu, cr)
    /**
     * Approximate unmixed effectiveness (dimensionless) (single precision).
     *
     * C function: `rm_hx_crossflow_unmixed_effectiveness_approx_f32`.
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedEffectivenessApprox(ntu: Float, cr: Float): Float =
        Hthx.crossflowUnmixedEffectivenessApprox(ntu, cr)
    /**
     * Correction factor by arrangement (dimensionless) (double precision).
     *
     * C function: `rm_hx_correction_factor`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun correctionFactor(arrangement: Arrangement, shellPasses: Int = 1, p: Double, r: Double): Double =
        Hthx.correctionFactor(arrangement, shellPasses, p, r)
    /**
     * Correction factor by arrangement (dimensionless) (single precision).
     *
     * C function: `rm_hx_correction_factor_f32`.
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    fun correctionFactor(arrangement: Arrangement, shellPasses: Int = 1, p: Float, r: Float): Float =
        Hthx.correctionFactor(arrangement, shellPasses, p, r)
    /**
     * Uncertain form of counterflowEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_counterflow_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowEffectiveness(ntu: Measured, cr: Measured): UncertainResult =
        Hthx.counterflowEffectiveness(ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of parallelFlowEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_parallel_flow_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowEffectiveness(ntu: Measured, cr: Measured): UncertainResult =
        Hthx.parallelFlowEffectiveness(ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of phaseChangeEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_phase_change_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun phaseChangeEffectiveness(ntu: Measured): UncertainResult =
        Hthx.phaseChangeEffectiveness(ntu.toJava())
    /**
     * Uncertain form of counterflowNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_counterflow_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowNtu(effectiveness: Measured, cr: Measured): UncertainResult =
        Hthx.counterflowNtu(effectiveness.toJava(), cr.toJava())
    /**
     * Uncertain form of parallelFlowNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_parallel_flow_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowNtu(effectiveness: Measured, cr: Measured): UncertainResult =
        Hthx.parallelFlowNtu(effectiveness.toJava(), cr.toJava())
    /**
     * Uncertain form of phaseChangeNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_phase_change_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun phaseChangeNtu(effectiveness: Measured): UncertainResult =
        Hthx.phaseChangeNtu(effectiveness.toJava())
    /**
     * Uncertain form of logMeanTemperatureDifference: the value has the bits of the plain result.
     *
     * C function: `rm_hx_log_mean_temperature_difference_propagate`.
     * @param dtA the input with its standard deviation
     * @param dtB the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun logMeanTemperatureDifference(dtA: Measured, dtB: Measured): UncertainResult =
        Hthx.logMeanTemperatureDifference(dtA.toJava(), dtB.toJava())
    /**
     * Uncertain form of counterflowLmtd: the value has the bits of the plain result.
     *
     * C function: `rm_hx_counterflow_lmtd_propagate`.
     * @param tHotIn the input with its standard deviation
     * @param tHotOut the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param tColdOut the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowLmtd(tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured): UncertainResult =
        Hthx.counterflowLmtd(tHotIn.toJava(), tHotOut.toJava(), tColdIn.toJava(), tColdOut.toJava())
    /**
     * Uncertain form of parallelFlowLmtd: the value has the bits of the plain result.
     *
     * C function: `rm_hx_parallel_flow_lmtd_propagate`.
     * @param tHotIn the input with its standard deviation
     * @param tHotOut the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param tColdOut the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowLmtd(tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured): UncertainResult =
        Hthx.parallelFlowLmtd(tHotIn.toJava(), tHotOut.toJava(), tColdIn.toJava(), tColdOut.toJava())
    /**
     * Uncertain form of crossflowUnmixedEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_unmixed_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedEffectiveness(ntu: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowUnmixedEffectiveness(ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of crossflowCmaxMixedEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_cmax_mixed_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCmaxMixedEffectiveness(ntu: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowCmaxMixedEffectiveness(ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of crossflowCminMixedEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_cmin_mixed_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCminMixedEffectiveness(ntu: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowCminMixedEffectiveness(ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of crossflowBothMixedEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_both_mixed_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedEffectiveness(ntu: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowBothMixedEffectiveness(ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of crossflowCmaxMixedNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_cmax_mixed_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCmaxMixedNtu(effectiveness: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowCmaxMixedNtu(effectiveness.toJava(), cr.toJava())
    /**
     * Uncertain form of crossflowCminMixedNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_cmin_mixed_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowCminMixedNtu(effectiveness: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowCminMixedNtu(effectiveness.toJava(), cr.toJava())
    /**
     * Uncertain form of crossflowUnmixedNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_unmixed_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedNtu(effectiveness: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowUnmixedNtu(effectiveness.toJava(), cr.toJava())
    /**
     * Uncertain form of shellTubeEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_tube_effectiveness_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @param shellPasses the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeEffectiveness(ntu: Measured, cr: Measured, shellPasses: Int = 1): UncertainResult =
        Hthx.shellTubeEffectiveness(ntu.toJava(), cr.toJava(), shellPasses)
    /**
     * Uncertain form of shellTubeNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_tube_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @param shellPasses the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeNtu(effectiveness: Measured, cr: Measured, shellPasses: Int = 1): UncertainResult =
        Hthx.shellTubeNtu(effectiveness.toJava(), cr.toJava(), shellPasses)
    /**
     * Uncertain form of shellTubeCorrectionFactor: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_tube_correction_factor_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @param shellPasses the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeCorrectionFactor(p: Measured, r: Measured, shellPasses: Int = 1): UncertainResult =
        Hthx.shellTubeCorrectionFactor(p.toJava(), r.toJava(), shellPasses)
    /**
     * Uncertain form of shellTubeMaxP: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_tube_max_p_propagate`.
     * @param r the input with its standard deviation
     * @param shellPasses the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellTubeMaxP(r: Measured, shellPasses: Int = 1): UncertainResult =
        Hthx.shellTubeMaxP(r.toJava(), shellPasses)
    /**
     * Uncertain form of effectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_effectiveness_propagate`.
     * @param arrangement the exact input
     * @param shellPasses the exact input
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun effectiveness(arrangement: Arrangement, shellPasses: Int = 1, ntu: Measured, cr: Measured): UncertainResult =
        Hthx.effectiveness(arrangement, shellPasses, ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of rate: the value has the bits of the plain result.
     *
     * C function: `rm_hx_rate_propagate`.
     * @param arrangement the exact input
     * @param shellPasses the exact input
     * @param tHotIn the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param cHot the input with its standard deviation
     * @param cCold the input with its standard deviation
     * @param ua the input with its standard deviation
     * @return one result for each of the 3 outputs
     * @throws HtHxException when the library rejects an input
     */
    fun rate(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, ua: Measured): List<UncertainResult> =
        Hthx.rate(arrangement, shellPasses, tHotIn.toJava(), tColdIn.toJava(), cHot.toJava(), cCold.toJava(), ua.toJava())
    /**
     * Uncertain form of pAndR: the value has the bits of the plain result.
     *
     * C function: `rm_hx_p_and_r_propagate`.
     * @param tIn the input with its standard deviation
     * @param tOut the input with its standard deviation
     * @param tOtherIn the input with its standard deviation
     * @param tOtherOut the input with its standard deviation
     * @return one result for each of the 2 outputs
     * @throws HtHxException when the library rejects an input
     */
    fun pAndR(tIn: Measured, tOut: Measured, tOtherIn: Measured, tOtherOut: Measured): List<UncertainResult> =
        Hthx.pAndR(tIn.toJava(), tOut.toJava(), tOtherIn.toJava(), tOtherOut.toJava())
    /**
     * Uncertain form of meanTemperatureDifference: the value has the bits of the plain result.
     *
     * C function: `rm_hx_mean_temperature_difference_propagate`.
     * @param arrangement the exact input
     * @param shellPasses the exact input
     * @param tHotIn the input with its standard deviation
     * @param tHotOut the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param tColdOut the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun meanTemperatureDifference(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured): UncertainResult =
        Hthx.meanTemperatureDifference(arrangement, shellPasses, tHotIn.toJava(), tHotOut.toJava(), tColdIn.toJava(), tColdOut.toJava())
    /**
     * Uncertain form of uaFromTemperatures: the value has the bits of the plain result.
     *
     * C function: `rm_hx_ua_from_temperatures_propagate`.
     * @param arrangement the exact input
     * @param shellPasses the exact input
     * @param tHotIn the input with its standard deviation
     * @param tHotOut the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param tColdOut the input with its standard deviation
     * @param duty the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun uaFromTemperatures(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured, duty: Measured): UncertainResult =
        Hthx.uaFromTemperatures(arrangement, shellPasses, tHotIn.toJava(), tHotOut.toJava(), tColdIn.toJava(), tColdOut.toJava(), duty.toJava())
    /**
     * Uncertain form of seriesCounterflowEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_series_counterflow_effectiveness_propagate`.
     * @param unitEffectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @param units the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun seriesCounterflowEffectiveness(unitEffectiveness: Measured, cr: Measured, units: Int): UncertainResult =
        Hthx.seriesCounterflowEffectiveness(unitEffectiveness.toJava(), cr.toJava(), units)
    /**
     * Uncertain form of seriesCounterflowUnitEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_series_counterflow_unit_effectiveness_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @param units the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun seriesCounterflowUnitEffectiveness(effectiveness: Measured, cr: Measured, units: Int): UncertainResult =
        Hthx.seriesCounterflowUnitEffectiveness(effectiveness.toJava(), cr.toJava(), units)
    /**
     * Uncertain form of seriesParallelEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_series_parallel_effectiveness_propagate`.
     * @param unitEffectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @param units the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun seriesParallelEffectiveness(unitEffectiveness: Measured, cr: Measured, units: Int): UncertainResult =
        Hthx.seriesParallelEffectiveness(unitEffectiveness.toJava(), cr.toJava(), units)
    /**
     * Uncertain form of seriesParallelUnitEffectiveness: the value has the bits of the plain result.
     *
     * C function: `rm_hx_series_parallel_unit_effectiveness_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @param units the exact input
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun seriesParallelUnitEffectiveness(effectiveness: Measured, cr: Measured, units: Int): UncertainResult =
        Hthx.seriesParallelUnitEffectiveness(effectiveness.toJava(), cr.toJava(), units)
    /**
     * Uncertain form of counterflowTemperaturesAt: the value has the bits of the plain result.
     *
     * C function: `rm_hx_counterflow_temperatures_at_propagate`.
     * @param tHotIn the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param cHot the input with its standard deviation
     * @param cCold the input with its standard deviation
     * @param ua the input with its standard deviation
     * @param z the input with its standard deviation
     * @return one result for each of the 2 outputs
     * @throws HtHxException when the library rejects an input
     */
    fun counterflowTemperaturesAt(tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, ua: Measured, z: Measured): List<UncertainResult> =
        Hthx.counterflowTemperaturesAt(tHotIn.toJava(), tColdIn.toJava(), cHot.toJava(), cCold.toJava(), ua.toJava(), z.toJava())
    /**
     * Uncertain form of parallelFlowTemperaturesAt: the value has the bits of the plain result.
     *
     * C function: `rm_hx_parallel_flow_temperatures_at_propagate`.
     * @param tHotIn the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param cHot the input with its standard deviation
     * @param cCold the input with its standard deviation
     * @param ua the input with its standard deviation
     * @param z the input with its standard deviation
     * @return one result for each of the 2 outputs
     * @throws HtHxException when the library rejects an input
     */
    fun parallelFlowTemperaturesAt(tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, ua: Measured, z: Measured): List<UncertainResult> =
        Hthx.parallelFlowTemperaturesAt(tHotIn.toJava(), tColdIn.toJava(), cHot.toJava(), cCold.toJava(), ua.toJava(), z.toJava())
    /**
     * Uncertain form of ntu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_ntu_propagate`.
     * @param arrangement the exact input
     * @param shellPasses the exact input
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun ntu(arrangement: Arrangement, shellPasses: Int = 1, effectiveness: Measured, cr: Measured): UncertainResult =
        Hthx.ntu(arrangement, shellPasses, effectiveness.toJava(), cr.toJava())
    /**
     * Uncertain form of sizeUa: the value has the bits of the plain result.
     *
     * C function: `rm_hx_size_ua_propagate`.
     * @param arrangement the exact input
     * @param shellPasses the exact input
     * @param tHotIn the input with its standard deviation
     * @param tColdIn the input with its standard deviation
     * @param cHot the input with its standard deviation
     * @param cCold the input with its standard deviation
     * @param duty the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun sizeUa(arrangement: Arrangement, shellPasses: Int = 1, tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, duty: Measured): UncertainResult =
        Hthx.sizeUa(arrangement, shellPasses, tHotIn.toJava(), tColdIn.toJava(), cHot.toJava(), cCold.toJava(), duty.toJava())
    /**
     * Uncertain form of crossflowBothMixedPeak: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_both_mixed_peak_propagate`.
     * @param cr the input with its standard deviation
     * @return one result for each of the 2 outputs
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedPeak(cr: Measured): List<UncertainResult> =
        Hthx.crossflowBothMixedPeak(cr.toJava())
    /**
     * Uncertain form of crossflowBothMixedNtu: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_both_mixed_ntu_propagate`.
     * @param effectiveness the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedNtu(effectiveness: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowBothMixedNtu(effectiveness.toJava(), cr.toJava())
    /**
     * Uncertain form of crossflowBothMixedCorrectionFactor: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_both_mixed_correction_factor_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowBothMixedCorrectionFactor(p: Measured, r: Measured): UncertainResult =
        Hthx.crossflowBothMixedCorrectionFactor(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellFP: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_f_p_propagate`.
     * @param ntu1 the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellFP(ntu1: Measured, r: Measured): UncertainResult =
        Hthx.shellFP(ntu1.toJava(), r.toJava())
    /**
     * Uncertain form of shellFNtu1: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_f_ntu1_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellFNtu1(p: Measured, r: Measured): UncertainResult =
        Hthx.shellFNtu1(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellFCorrectionFactor: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_f_correction_factor_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellFCorrectionFactor(p: Measured, r: Measured): UncertainResult =
        Hthx.shellFCorrectionFactor(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellJP: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_j_p_propagate`.
     * @param ntu1 the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellJP(ntu1: Measured, r: Measured): UncertainResult =
        Hthx.shellJP(ntu1.toJava(), r.toJava())
    /**
     * Uncertain form of shellJNtu1: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_j_ntu1_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellJNtu1(p: Measured, r: Measured): UncertainResult =
        Hthx.shellJNtu1(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellJCorrectionFactor: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_j_correction_factor_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellJCorrectionFactor(p: Measured, r: Measured): UncertainResult =
        Hthx.shellJCorrectionFactor(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellXP: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_x_p_propagate`.
     * @param ntu1 the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellXP(ntu1: Measured, r: Measured): UncertainResult =
        Hthx.shellXP(ntu1.toJava(), r.toJava())
    /**
     * Uncertain form of shellXNtu1: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_x_ntu1_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellXNtu1(p: Measured, r: Measured): UncertainResult =
        Hthx.shellXNtu1(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellXCorrectionFactor: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_x_correction_factor_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellXCorrectionFactor(p: Measured, r: Measured): UncertainResult =
        Hthx.shellXCorrectionFactor(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellJ2P: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_j2_p_propagate`.
     * @param ntu1 the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2P(ntu1: Measured, r: Measured): UncertainResult =
        Hthx.shellJ2P(ntu1.toJava(), r.toJava())
    /**
     * Uncertain form of shellJ2Ntu1: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_j2_ntu1_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2Ntu1(p: Measured, r: Measured): UncertainResult =
        Hthx.shellJ2Ntu1(p.toJava(), r.toJava())
    /**
     * Uncertain form of shellJ2CorrectionFactor: the value has the bits of the plain result.
     *
     * C function: `rm_hx_shell_j2_correction_factor_propagate`.
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun shellJ2CorrectionFactor(p: Measured, r: Measured): UncertainResult =
        Hthx.shellJ2CorrectionFactor(p.toJava(), r.toJava())
    /**
     * Uncertain form of crossflowUnmixedEffectivenessApprox: the value has the bits of the plain result.
     *
     * C function: `rm_hx_crossflow_unmixed_effectiveness_approx_propagate`.
     * @param ntu the input with its standard deviation
     * @param cr the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun crossflowUnmixedEffectivenessApprox(ntu: Measured, cr: Measured): UncertainResult =
        Hthx.crossflowUnmixedEffectivenessApprox(ntu.toJava(), cr.toJava())
    /**
     * Uncertain form of correctionFactor: the value has the bits of the plain result.
     *
     * C function: `rm_hx_correction_factor_propagate`.
     * @param arrangement the exact input
     * @param shellPasses the exact input
     * @param p the input with its standard deviation
     * @param r the input with its standard deviation
     * @return the result with its standard deviation and gradient
     * @throws HtHxException when the library rejects an input
     */
    fun correctionFactor(arrangement: Arrangement, shellPasses: Int = 1, p: Measured, r: Measured): UncertainResult =
        Hthx.correctionFactor(arrangement, shellPasses, p.toJava(), r.toJava())
}
