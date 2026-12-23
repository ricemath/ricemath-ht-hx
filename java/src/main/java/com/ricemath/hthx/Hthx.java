// Copyright (c) 2026 Kevin J. Rice
package com.ricemath.hthx;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/**
 * Heat exchanger calculations of the RiceMath C library.
 *
 * <p>Temperatures are in one unit of your choice. Capacity rates, UA and duty are in one
 * consistent set of units. NTU, capacity ratio, effectiveness, P, R and F have no unit. Every
 * method creates its own memory and keeps none after it returns, so you can call the methods from
 * more than one thread. A method throws {@link HtHxException} when the library rejects an input.
 */
public final class Hthx {
    private Hthx() {}

    /**
     * Returns the version text of the native library.
     *
     * @return the version, for example {@code 0.1.1}
     */
    public static String version() {
        return Native.version();
    }

    /**
     * Counterflow effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double counterflowEffectiveness(double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_counterflow_effectiveness", ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Counterflow effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float counterflowEffectiveness(float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_counterflow_effectiveness_f32", ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Parallel-flow effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double parallelFlowEffectiveness(double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_effectiveness", ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Parallel-flow effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float parallelFlowEffectiveness(float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_effectiveness_f32", ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Phase-change effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double phaseChangeEffectiveness(double ntu) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_phase_change_effectiveness", ntu);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Phase-change effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float phaseChangeEffectiveness(float ntu) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_phase_change_effectiveness_f32", ntu);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Counterflow NTU (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double counterflowNtu(double effectiveness, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_counterflow_ntu", effectiveness, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Counterflow NTU (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float counterflowNtu(float effectiveness, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_counterflow_ntu_f32", effectiveness, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Parallel-flow NTU (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double parallelFlowNtu(double effectiveness, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_ntu", effectiveness, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Parallel-flow NTU (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float parallelFlowNtu(float effectiveness, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_ntu_f32", effectiveness, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Phase-change NTU (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double phaseChangeNtu(double effectiveness) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_phase_change_ntu", effectiveness);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Phase-change NTU (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float phaseChangeNtu(float effectiveness) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_phase_change_ntu_f32", effectiveness);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Log mean temperature difference in the input temperature unit (double precision).
     *
     * @param dtA the input value; see the page of this function
     * @param dtB the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double logMeanTemperatureDifference(double dtA, double dtB) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_log_mean_temperature_difference", dtA, dtB);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Log mean temperature difference in the input temperature unit (single precision).
     *
     * @param dtA the input value; see the page of this function
     * @param dtB the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float logMeanTemperatureDifference(float dtA, float dtB) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_log_mean_temperature_difference_f32", dtA, dtB);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Counterflow LMTD in the input temperature unit (double precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double counterflowLmtd(double tHotIn, double tHotOut, double tColdIn, double tColdOut) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_counterflow_lmtd", tHotIn, tHotOut, tColdIn, tColdOut);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Counterflow LMTD in the input temperature unit (single precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float counterflowLmtd(float tHotIn, float tHotOut, float tColdIn, float tColdOut) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_counterflow_lmtd_f32", tHotIn, tHotOut, tColdIn, tColdOut);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Parallel-flow LMTD in the input temperature unit (double precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double parallelFlowLmtd(double tHotIn, double tHotOut, double tColdIn, double tColdOut) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_lmtd", tHotIn, tHotOut, tColdIn, tColdOut);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Parallel-flow LMTD in the input temperature unit (single precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float parallelFlowLmtd(float tHotIn, float tHotOut, float tColdIn, float tColdOut) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_lmtd_f32", tHotIn, tHotOut, tColdIn, tColdOut);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow unmixed effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowUnmixedEffectiveness(double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_unmixed_effectiveness", ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow unmixed effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowUnmixedEffectiveness(float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_unmixed_effectiveness_f32", ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow cmax mixed effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowCmaxMixedEffectiveness(double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmax_mixed_effectiveness", ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow cmax mixed effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowCmaxMixedEffectiveness(float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmax_mixed_effectiveness_f32", ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow cmin mixed effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowCminMixedEffectiveness(double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmin_mixed_effectiveness", ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow cmin mixed effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowCminMixedEffectiveness(float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmin_mixed_effectiveness_f32", ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow both mixed effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowBothMixedEffectiveness(double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_effectiveness", ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow both mixed effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowBothMixedEffectiveness(float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_effectiveness_f32", ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow cmax mixed ntu (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowCmaxMixedNtu(double effectiveness, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmax_mixed_ntu", effectiveness, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow cmax mixed ntu (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowCmaxMixedNtu(float effectiveness, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmax_mixed_ntu_f32", effectiveness, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow cmin mixed ntu (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowCminMixedNtu(double effectiveness, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmin_mixed_ntu", effectiveness, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow cmin mixed ntu (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowCminMixedNtu(float effectiveness, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_cmin_mixed_ntu_f32", effectiveness, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow unmixed ntu (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowUnmixedNtu(double effectiveness, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_unmixed_ntu", effectiveness, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow unmixed ntu (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowUnmixedNtu(float effectiveness, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_unmixed_ntu_f32", effectiveness, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell tube effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellTubeEffectiveness(double ntu, double cr, int shellPasses) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_effectiveness", ntu, cr, shellPasses);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell tube effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellTubeEffectiveness(float ntu, float cr, int shellPasses) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_effectiveness_f32", ntu, cr, shellPasses);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell tube ntu (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellTubeNtu(double effectiveness, double cr, int shellPasses) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_ntu", effectiveness, cr, shellPasses);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell tube ntu (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellTubeNtu(float effectiveness, float cr, int shellPasses) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_ntu_f32", effectiveness, cr, shellPasses);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell tube correction factor (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellTubeCorrectionFactor(double p, double r, int shellPasses) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_correction_factor", p, r, shellPasses);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell tube correction factor (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellTubeCorrectionFactor(float p, float r, int shellPasses) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_correction_factor_f32", p, r, shellPasses);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell tube max p (dimensionless) (double precision).
     *
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellTubeMaxP(double r, int shellPasses) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_max_p", r, shellPasses);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell tube max p (dimensionless) (single precision).
     *
     * @param r the input value; see the page of this function
     * @param shellPasses the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellTubeMaxP(float r, int shellPasses) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_tube_max_p_f32", r, shellPasses);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Effectiveness by arrangement code (dimensionless) (double precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double effectiveness(Arrangement arrangement, int shellPasses, double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_effectiveness", arrangement.code(), shellPasses, ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Duty in capacity-rate times temperature units; outlets in inlet temperature units (double precision).
     *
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
    public static Rating rate(Arrangement arrangement, int shellPasses, double tHotIn, double tColdIn, double cHot, double cCold, double ua) {
        try (var call = new Native.Call(24L)) {
            MemorySegment out = call.run("rm_hx_rate", arrangement.code(), shellPasses, tHotIn, tColdIn, cHot, cCold, ua);
            return new Rating(out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 2));
        }
    }

    /**
     * Effectiveness by arrangement code (dimensionless) (single precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float effectiveness(Arrangement arrangement, int shellPasses, float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_effectiveness_f32", arrangement.code(), shellPasses, ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Duty in capacity-rate times temperature units; outlets in inlet temperature units (single precision).
     *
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
    public static RatingF32 rate(Arrangement arrangement, int shellPasses, float tHotIn, float tColdIn, float cHot, float cCold, float ua) {
        try (var call = new Native.Call(12L)) {
            MemorySegment out = call.run("rm_hx_rate_f32", arrangement.code(), shellPasses, tHotIn, tColdIn, cHot, cCold, ua);
            return new RatingF32(out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), out.getAtIndex(ValueLayout.JAVA_FLOAT, 1), out.getAtIndex(ValueLayout.JAVA_FLOAT, 2));
        }
    }

    /**
     * P and R of the temperatures; out holds two values, P then R (dimensionless) (double precision).
     *
     * @param tIn the input value; see the page of this function
     * @param tOut the input value; see the page of this function
     * @param tOtherIn the input value; see the page of this function
     * @param tOtherOut the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    public static double[] pAndR(double tIn, double tOut, double tOtherIn, double tOtherOut) {
        try (var call = new Native.Call(16L)) {
            MemorySegment out = call.run("rm_hx_p_and_r", tIn, tOut, tOtherIn, tOtherOut);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * P and R of the temperatures; out holds two values, P then R (dimensionless) (single precision).
     *
     * @param tIn the input value; see the page of this function
     * @param tOut the input value; see the page of this function
     * @param tOtherIn the input value; see the page of this function
     * @param tOtherOut the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    public static float[] pAndR(float tIn, float tOut, float tOtherIn, float tOtherOut) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_p_and_r_f32", tIn, tOut, tOtherIn, tOtherOut);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Mean temperature difference by arrangement code, in the input temperature unit (double precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double meanTemperatureDifference(Arrangement arrangement, int shellPasses, double tHotIn, double tHotOut, double tColdIn, double tColdOut) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_mean_temperature_difference", arrangement.code(), shellPasses, tHotIn, tHotOut, tColdIn, tColdOut);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Mean temperature difference by arrangement code, in the input temperature unit (single precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param tHotIn the input value; see the page of this function
     * @param tHotOut the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param tColdOut the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float meanTemperatureDifference(Arrangement arrangement, int shellPasses, float tHotIn, float tHotOut, float tColdIn, float tColdOut) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_mean_temperature_difference_f32", arrangement.code(), shellPasses, tHotIn, tHotOut, tColdIn, tColdOut);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * UA from the four temperatures and the duty, by arrangement code (double precision).
     *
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
    public static double uaFromTemperatures(Arrangement arrangement, int shellPasses, double tHotIn, double tHotOut, double tColdIn, double tColdOut, double duty) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_ua_from_temperatures", arrangement.code(), shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * UA from the four temperatures and the duty, by arrangement code (single precision).
     *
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
    public static float uaFromTemperatures(Arrangement arrangement, int shellPasses, float tHotIn, float tHotOut, float tColdIn, float tColdOut, float duty) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_ua_from_temperatures_f32", arrangement.code(), shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Effectiveness of counterflow units in series (dimensionless) (double precision).
     *
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double seriesCounterflowEffectiveness(double unitEffectiveness, double cr, int units) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_series_counterflow_effectiveness", unitEffectiveness, cr, units);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Effectiveness of counterflow units in series (dimensionless) (single precision).
     *
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float seriesCounterflowEffectiveness(float unitEffectiveness, float cr, int units) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_series_counterflow_effectiveness_f32", unitEffectiveness, cr, units);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Unit effectiveness of counterflow units in series (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double seriesCounterflowUnitEffectiveness(double effectiveness, double cr, int units) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_series_counterflow_unit_effectiveness", effectiveness, cr, units);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Unit effectiveness of counterflow units in series (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float seriesCounterflowUnitEffectiveness(float effectiveness, float cr, int units) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_series_counterflow_unit_effectiveness_f32", effectiveness, cr, units);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Effectiveness of parallel-flow units in series (dimensionless) (double precision).
     *
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double seriesParallelEffectiveness(double unitEffectiveness, double cr, int units) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_series_parallel_effectiveness", unitEffectiveness, cr, units);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Effectiveness of parallel-flow units in series (dimensionless) (single precision).
     *
     * @param unitEffectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float seriesParallelEffectiveness(float unitEffectiveness, float cr, int units) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_series_parallel_effectiveness_f32", unitEffectiveness, cr, units);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Unit effectiveness of parallel-flow units in series (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double seriesParallelUnitEffectiveness(double effectiveness, double cr, int units) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_series_parallel_unit_effectiveness", effectiveness, cr, units);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Unit effectiveness of parallel-flow units in series (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @param units the number of passes or units
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float seriesParallelUnitEffectiveness(float effectiveness, float cr, int units) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_series_parallel_unit_effectiveness_f32", effectiveness, cr, units);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Counterflow temperatures at position z; out holds two values, hot then cold (double precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    public static double[] counterflowTemperaturesAt(double tHotIn, double tColdIn, double cHot, double cCold, double ua, double z) {
        try (var call = new Native.Call(16L)) {
            MemorySegment out = call.run("rm_hx_counterflow_temperatures_at", tHotIn, tColdIn, cHot, cCold, ua, z);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Counterflow temperatures at position z; out holds two values, hot then cold (single precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    public static float[] counterflowTemperaturesAt(float tHotIn, float tColdIn, float cHot, float cCold, float ua, float z) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_counterflow_temperatures_at_f32", tHotIn, tColdIn, cHot, cCold, ua, z);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * Parallel-flow temperatures at position z; out holds two values, hot then cold (double precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    public static double[] parallelFlowTemperaturesAt(double tHotIn, double tColdIn, double cHot, double cCold, double ua, double z) {
        try (var call = new Native.Call(16L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_temperatures_at", tHotIn, tColdIn, cHot, cCold, ua, z);
            return out.toArray(ValueLayout.JAVA_DOUBLE);
        }
    }

    /**
     * Parallel-flow temperatures at position z; out holds two values, hot then cold (single precision).
     *
     * @param tHotIn the input value; see the page of this function
     * @param tColdIn the input value; see the page of this function
     * @param cHot the input value; see the page of this function
     * @param cCold the input value; see the page of this function
     * @param ua the input value; see the page of this function
     * @param z the input value; see the page of this function
     * @return the values, in the order of the description
     * @throws HtHxException when the library rejects an input
     */
    public static float[] parallelFlowTemperaturesAt(float tHotIn, float tColdIn, float cHot, float cCold, float ua, float z) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_parallel_flow_temperatures_at_f32", tHotIn, tColdIn, cHot, cCold, ua, z);
            return out.toArray(ValueLayout.JAVA_FLOAT);
        }
    }

    /**
     * NTU by arrangement code (dimensionless) (double precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double ntu(Arrangement arrangement, int shellPasses, double effectiveness, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_ntu", arrangement.code(), shellPasses, effectiveness, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * NTU by arrangement code (dimensionless) (single precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float ntu(Arrangement arrangement, int shellPasses, float effectiveness, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_ntu_f32", arrangement.code(), shellPasses, effectiveness, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * UA that gives the duty, by arrangement code, in capacity-rate units (double precision).
     *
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
    public static double sizeUa(Arrangement arrangement, int shellPasses, double tHotIn, double tColdIn, double cHot, double cCold, double duty) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_size_ua", arrangement.code(), shellPasses, tHotIn, tColdIn, cHot, cCold, duty);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * UA that gives the duty, by arrangement code, in capacity-rate units (single precision).
     *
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
    public static float sizeUa(Arrangement arrangement, int shellPasses, float tHotIn, float tColdIn, float cHot, float cCold, float duty) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_size_ua_f32", arrangement.code(), shellPasses, tHotIn, tColdIn, cHot, cCold, duty);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Both-mixed peak NTU and effectiveness (dimensionless) (double precision).
     *
     * @param cr the input value; see the page of this function
     * @return the result record
     * @throws HtHxException when the library rejects an input
     */
    public static Peak crossflowBothMixedPeak(double cr) {
        try (var call = new Native.Call(16L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_peak", cr);
            return new Peak(out.getAtIndex(ValueLayout.JAVA_DOUBLE, 0), out.getAtIndex(ValueLayout.JAVA_DOUBLE, 1));
        }
    }

    /**
     * Both-mixed peak NTU and effectiveness (dimensionless) (single precision).
     *
     * @param cr the input value; see the page of this function
     * @return the result record
     * @throws HtHxException when the library rejects an input
     */
    public static PeakF32 crossflowBothMixedPeak(float cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_peak_f32", cr);
            return new PeakF32(out.getAtIndex(ValueLayout.JAVA_FLOAT, 0), out.getAtIndex(ValueLayout.JAVA_FLOAT, 1));
        }
    }

    /**
     * Both-mixed rising-branch NTU (dimensionless) (double precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowBothMixedNtu(double effectiveness, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_ntu", effectiveness, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Both-mixed rising-branch NTU (dimensionless) (single precision).
     *
     * @param effectiveness the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowBothMixedNtu(float effectiveness, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_ntu_f32", effectiveness, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Crossflow both mixed correction factor (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowBothMixedCorrectionFactor(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_correction_factor", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Crossflow both mixed correction factor (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowBothMixedCorrectionFactor(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_both_mixed_correction_factor_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell f p (dimensionless) (double precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellFP(double ntu1, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_f_p", ntu1, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell f p (dimensionless) (single precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellFP(float ntu1, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_f_p_f32", ntu1, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell f ntu1 (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellFNtu1(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_f_ntu1", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell f ntu1 (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellFNtu1(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_f_ntu1_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell f correction factor (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellFCorrectionFactor(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_f_correction_factor", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell f correction factor (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellFCorrectionFactor(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_f_correction_factor_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell j p (dimensionless) (double precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellJP(double ntu1, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_j_p", ntu1, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell j p (dimensionless) (single precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellJP(float ntu1, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_j_p_f32", ntu1, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell j ntu1 (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellJNtu1(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_j_ntu1", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell j ntu1 (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellJNtu1(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_j_ntu1_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell j correction factor (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellJCorrectionFactor(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_j_correction_factor", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell j correction factor (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellJCorrectionFactor(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_j_correction_factor_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell x p (dimensionless) (double precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellXP(double ntu1, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_x_p", ntu1, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell x p (dimensionless) (single precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellXP(float ntu1, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_x_p_f32", ntu1, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell x ntu1 (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellXNtu1(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_x_ntu1", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell x ntu1 (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellXNtu1(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_x_ntu1_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell x correction factor (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellXCorrectionFactor(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_x_correction_factor", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell x correction factor (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellXCorrectionFactor(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_x_correction_factor_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell j2 p (dimensionless) (double precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellJ2P(double ntu1, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_j2_p", ntu1, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell j2 p (dimensionless) (single precision).
     *
     * @param ntu1 the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellJ2P(float ntu1, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_j2_p_f32", ntu1, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell j2 ntu1 (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellJ2Ntu1(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_j2_ntu1", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell j2 ntu1 (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellJ2Ntu1(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_j2_ntu1_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Shell j2 correction factor (dimensionless) (double precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double shellJ2CorrectionFactor(double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_shell_j2_correction_factor", p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Shell j2 correction factor (dimensionless) (single precision).
     *
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float shellJ2CorrectionFactor(float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_shell_j2_correction_factor_f32", p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Approximate unmixed effectiveness (dimensionless) (double precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double crossflowUnmixedEffectivenessApprox(double ntu, double cr) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_crossflow_unmixed_effectiveness_approx", ntu, cr);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Approximate unmixed effectiveness (dimensionless) (single precision).
     *
     * @param ntu the input value; see the page of this function
     * @param cr the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float crossflowUnmixedEffectivenessApprox(float ntu, float cr) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_crossflow_unmixed_effectiveness_approx_f32", ntu, cr);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

    /**
     * Correction factor by arrangement (dimensionless) (double precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static double correctionFactor(Arrangement arrangement, int shellPasses, double p, double r) {
        try (var call = new Native.Call(8L)) {
            MemorySegment out = call.run("rm_hx_correction_factor", arrangement.code(), shellPasses, p, r);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    /**
     * Correction factor by arrangement (dimensionless) (single precision).
     *
     * @param arrangement the arrangement
     * @param shellPasses the number of passes or units
     * @param p the input value; see the page of this function
     * @param r the input value; see the page of this function
     * @return the result
     * @throws HtHxException when the library rejects an input
     */
    public static float correctionFactor(Arrangement arrangement, int shellPasses, float p, float r) {
        try (var call = new Native.Call(4L)) {
            MemorySegment out = call.run("rm_hx_correction_factor_f32", arrangement.code(), shellPasses, p, r);
            return out.get(ValueLayout.JAVA_FLOAT, 0);
        }
    }

}
