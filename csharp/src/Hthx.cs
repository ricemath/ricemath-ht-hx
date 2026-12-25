// Copyright (c) 2026 Kevin J. Rice
using System.Collections.Generic;
using System.Runtime.InteropServices;

namespace RiceMath.HtHx;

/// <summary>Heat exchanger calculations of the RiceMath C library. Use one temperature unit for all temperatures.</summary>
public static class Hthx
{
    /// <summary>Gives the version of the native library.</summary>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.rm_hx_version()) ?? string.Empty;
    }

    /// <summary>flow: Counterflow effectiveness (dimensionless).</summary>
    public static double CounterflowEffectiveness(double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_effectiveness(ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Counterflow effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float CounterflowEffectiveness(float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_effectiveness_f32(ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Parallel-flow effectiveness (dimensionless).</summary>
    public static double ParallelFlowEffectiveness(double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_effectiveness(ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Parallel-flow effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float ParallelFlowEffectiveness(float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_effectiveness_f32(ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Phase-change effectiveness (dimensionless).</summary>
    public static double PhaseChangeEffectiveness(double ntu)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_phase_change_effectiveness(ntu, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Phase-change effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float PhaseChangeEffectiveness(float ntu)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_phase_change_effectiveness_f32(ntu, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow_inverse: Counterflow NTU (dimensionless).</summary>
    public static double CounterflowNtu(double effectiveness, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_ntu(effectiveness, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow_inverse: Counterflow NTU (dimensionless). This is the 32-bit form.</summary>
    public static float CounterflowNtu(float effectiveness, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_ntu_f32(effectiveness, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow_inverse: Parallel-flow NTU (dimensionless).</summary>
    public static double ParallelFlowNtu(double effectiveness, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_ntu(effectiveness, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow_inverse: Parallel-flow NTU (dimensionless). This is the 32-bit form.</summary>
    public static float ParallelFlowNtu(float effectiveness, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_ntu_f32(effectiveness, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow_inverse: Phase-change NTU (dimensionless).</summary>
    public static double PhaseChangeNtu(double effectiveness)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_phase_change_ntu(effectiveness, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow_inverse: Phase-change NTU (dimensionless). This is the 32-bit form.</summary>
    public static float PhaseChangeNtu(float effectiveness)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_phase_change_ntu_f32(effectiveness, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Log mean temperature difference in the input temperature unit.</summary>
    public static double LogMeanTemperatureDifference(double dtA, double dtB)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_log_mean_temperature_difference(dtA, dtB, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Log mean temperature difference in the input temperature unit. This is the 32-bit form.</summary>
    public static float LogMeanTemperatureDifference(float dtA, float dtB)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_log_mean_temperature_difference_f32(dtA, dtB, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Counterflow LMTD in the input temperature unit.</summary>
    public static double CounterflowLmtd(double tHotIn, double tHotOut, double tColdIn, double tColdOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_lmtd(tHotIn, tHotOut, tColdIn, tColdOut, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Counterflow LMTD in the input temperature unit. This is the 32-bit form.</summary>
    public static float CounterflowLmtd(float tHotIn, float tHotOut, float tColdIn, float tColdOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_lmtd_f32(tHotIn, tHotOut, tColdIn, tColdOut, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Parallel-flow LMTD in the input temperature unit.</summary>
    public static double ParallelFlowLmtd(double tHotIn, double tHotOut, double tColdIn, double tColdOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_lmtd(tHotIn, tHotOut, tColdIn, tColdOut, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Parallel-flow LMTD in the input temperature unit. This is the 32-bit form.</summary>
    public static float ParallelFlowLmtd(float tHotIn, float tHotOut, float tColdIn, float tColdOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_lmtd_f32(tHotIn, tHotOut, tColdIn, tColdOut, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_unmixed: Crossflow unmixed effectiveness (dimensionless).</summary>
    public static double CrossflowUnmixedEffectiveness(double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_unmixed_effectiveness(ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_unmixed: Crossflow unmixed effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowUnmixedEffectiveness(float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_unmixed_effectiveness_f32(ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmax mixed effectiveness (dimensionless).</summary>
    public static double CrossflowCmaxMixedEffectiveness(double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmax_mixed_effectiveness(ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmax mixed effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowCmaxMixedEffectiveness(float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmax_mixed_effectiveness_f32(ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmin mixed effectiveness (dimensionless).</summary>
    public static double CrossflowCminMixedEffectiveness(double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmin_mixed_effectiveness(ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmin mixed effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowCminMixedEffectiveness(float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmin_mixed_effectiveness_f32(ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow both mixed effectiveness (dimensionless).</summary>
    public static double CrossflowBothMixedEffectiveness(double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_effectiveness(ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow both mixed effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowBothMixedEffectiveness(float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_effectiveness_f32(ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmax mixed ntu (dimensionless).</summary>
    public static double CrossflowCmaxMixedNtu(double effectiveness, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmax_mixed_ntu(effectiveness, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmax mixed ntu (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowCmaxMixedNtu(float effectiveness, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmax_mixed_ntu_f32(effectiveness, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmin mixed ntu (dimensionless).</summary>
    public static double CrossflowCminMixedNtu(double effectiveness, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmin_mixed_ntu(effectiveness, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Crossflow cmin mixed ntu (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowCminMixedNtu(float effectiveness, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_cmin_mixed_ntu_f32(effectiveness, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_inverse: Crossflow unmixed ntu (dimensionless).</summary>
    public static double CrossflowUnmixedNtu(double effectiveness, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_unmixed_ntu(effectiveness, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_inverse: Crossflow unmixed ntu (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowUnmixedNtu(float effectiveness, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_unmixed_ntu_f32(effectiveness, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Shell tube effectiveness (dimensionless).</summary>
    public static double ShellTubeEffectiveness(double ntu, double cr, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_effectiveness(ntu, cr, shellPasses, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Shell tube effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float ShellTubeEffectiveness(float ntu, float cr, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_effectiveness_f32(ntu, cr, shellPasses, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Shell tube ntu (dimensionless).</summary>
    public static double ShellTubeNtu(double effectiveness, double cr, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_ntu(effectiveness, cr, shellPasses, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Shell tube ntu (dimensionless). This is the 32-bit form.</summary>
    public static float ShellTubeNtu(float effectiveness, float cr, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_ntu_f32(effectiveness, cr, shellPasses, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>correction: Shell tube correction factor (dimensionless).</summary>
    public static double ShellTubeCorrectionFactor(double p, double r, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_correction_factor(p, r, shellPasses, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>correction: Shell tube correction factor (dimensionless). This is the 32-bit form.</summary>
    public static float ShellTubeCorrectionFactor(float p, float r, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_correction_factor_f32(p, r, shellPasses, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>correction: Shell tube max p (dimensionless).</summary>
    public static double ShellTubeMaxP(double r, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_max_p(r, shellPasses, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>correction: Shell tube max p (dimensionless). This is the 32-bit form.</summary>
    public static float ShellTubeMaxP(float r, uint shellPasses)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_tube_max_p_f32(r, shellPasses, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: Effectiveness by arrangement code (dimensionless).</summary>
    public static double Effectiveness(Arrangement arrangement, uint shellPasses, double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_effectiveness((int)arrangement, shellPasses, ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: Duty in capacity-rate times temperature units; outlets in inlet temperature units.</summary>
    public static Rating Rate(Arrangement arrangement, uint shellPasses, double tHotIn, double tColdIn, double cHot, double cCold, double ua)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_rate((int)arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, ua, out Rating result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: Effectiveness by arrangement code (dimensionless). This is the 32-bit form.</summary>
    public static float Effectiveness(Arrangement arrangement, uint shellPasses, float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_effectiveness_f32((int)arrangement, shellPasses, ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: Duty in capacity-rate times temperature units; outlets in inlet temperature units. This is the 32-bit form.</summary>
    public static RatingF32 Rate(Arrangement arrangement, uint shellPasses, float tHotIn, float tColdIn, float cHot, float cCold, float ua)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_rate_f32((int)arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, ua, out RatingF32 result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: P and R of the temperatures; out holds two values, P then R (dimensionless).</summary>
    public static PAndR PAndR(double tIn, double tOut, double tOtherIn, double tOtherOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_p_and_r(tIn, tOut, tOtherIn, tOtherOut, out PAndR result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: P and R of the temperatures; out holds two values, P then R (dimensionless). This is the 32-bit form.</summary>
    public static PAndRF32 PAndR(float tIn, float tOut, float tOtherIn, float tOtherOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_p_and_r_f32(tIn, tOut, tOtherIn, tOtherOut, out PAndRF32 result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Mean temperature difference by arrangement code, in the input temperature unit.</summary>
    public static double MeanTemperatureDifference(Arrangement arrangement, uint shellPasses, double tHotIn, double tHotOut, double tColdIn, double tColdOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_mean_temperature_difference((int)arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: Mean temperature difference by arrangement code, in the input temperature unit. This is the 32-bit form.</summary>
    public static float MeanTemperatureDifference(Arrangement arrangement, uint shellPasses, float tHotIn, float tHotOut, float tColdIn, float tColdOut)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_mean_temperature_difference_f32((int)arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: UA from the four temperatures and the duty, by arrangement code.</summary>
    public static double UaFromTemperatures(Arrangement arrangement, uint shellPasses, double tHotIn, double tHotOut, double tColdIn, double tColdOut, double duty)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_ua_from_temperatures((int)arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>lmtd: UA from the four temperatures and the duty, by arrangement code. This is the 32-bit form.</summary>
    public static float UaFromTemperatures(Arrangement arrangement, uint shellPasses, float tHotIn, float tHotOut, float tColdIn, float tColdOut, float duty)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_ua_from_temperatures_f32((int)arrangement, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Effectiveness of counterflow units in series (dimensionless).</summary>
    public static double SeriesCounterflowEffectiveness(double unitEffectiveness, double cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_counterflow_effectiveness(unitEffectiveness, cr, units, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Effectiveness of counterflow units in series (dimensionless). This is the 32-bit form.</summary>
    public static float SeriesCounterflowEffectiveness(float unitEffectiveness, float cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_counterflow_effectiveness_f32(unitEffectiveness, cr, units, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Unit effectiveness of counterflow units in series (dimensionless).</summary>
    public static double SeriesCounterflowUnitEffectiveness(double effectiveness, double cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_counterflow_unit_effectiveness(effectiveness, cr, units, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Unit effectiveness of counterflow units in series (dimensionless). This is the 32-bit form.</summary>
    public static float SeriesCounterflowUnitEffectiveness(float effectiveness, float cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_counterflow_unit_effectiveness_f32(effectiveness, cr, units, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Effectiveness of parallel-flow units in series (dimensionless).</summary>
    public static double SeriesParallelEffectiveness(double unitEffectiveness, double cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_parallel_effectiveness(unitEffectiveness, cr, units, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Effectiveness of parallel-flow units in series (dimensionless). This is the 32-bit form.</summary>
    public static float SeriesParallelEffectiveness(float unitEffectiveness, float cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_parallel_effectiveness_f32(unitEffectiveness, cr, units, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Unit effectiveness of parallel-flow units in series (dimensionless).</summary>
    public static double SeriesParallelUnitEffectiveness(double effectiveness, double cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_parallel_unit_effectiveness(effectiveness, cr, units, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell_tube: Unit effectiveness of parallel-flow units in series (dimensionless). This is the 32-bit form.</summary>
    public static float SeriesParallelUnitEffectiveness(float effectiveness, float cr, uint units)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_series_parallel_unit_effectiveness_f32(effectiveness, cr, units, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Counterflow temperatures at position z; out holds two values, hot then cold.</summary>
    public static Temperatures CounterflowTemperaturesAt(double tHotIn, double tColdIn, double cHot, double cCold, double ua, double z)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_temperatures_at(tHotIn, tColdIn, cHot, cCold, ua, z, out Temperatures result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Counterflow temperatures at position z; out holds two values, hot then cold. This is the 32-bit form.</summary>
    public static TemperaturesF32 CounterflowTemperaturesAt(float tHotIn, float tColdIn, float cHot, float cCold, float ua, float z)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_counterflow_temperatures_at_f32(tHotIn, tColdIn, cHot, cCold, ua, z, out TemperaturesF32 result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Parallel-flow temperatures at position z; out holds two values, hot then cold.</summary>
    public static Temperatures ParallelFlowTemperaturesAt(double tHotIn, double tColdIn, double cHot, double cCold, double ua, double z)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_temperatures_at(tHotIn, tColdIn, cHot, cCold, ua, z, out Temperatures result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>flow: Parallel-flow temperatures at position z; out holds two values, hot then cold. This is the 32-bit form.</summary>
    public static TemperaturesF32 ParallelFlowTemperaturesAt(float tHotIn, float tColdIn, float cHot, float cCold, float ua, float z)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_parallel_flow_temperatures_at_f32(tHotIn, tColdIn, cHot, cCold, ua, z, out TemperaturesF32 result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: NTU by arrangement code (dimensionless).</summary>
    public static double Ntu(Arrangement arrangement, uint shellPasses, double effectiveness, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_ntu((int)arrangement, shellPasses, effectiveness, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: NTU by arrangement code (dimensionless). This is the 32-bit form.</summary>
    public static float Ntu(Arrangement arrangement, uint shellPasses, float effectiveness, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_ntu_f32((int)arrangement, shellPasses, effectiveness, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: UA that gives the duty, by arrangement code, in capacity-rate units.</summary>
    public static double SizeUa(Arrangement arrangement, uint shellPasses, double tHotIn, double tColdIn, double cHot, double cCold, double duty)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_size_ua((int)arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, duty, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>rating: UA that gives the duty, by arrangement code, in capacity-rate units. This is the 32-bit form.</summary>
    public static float SizeUa(Arrangement arrangement, uint shellPasses, float tHotIn, float tColdIn, float cHot, float cCold, float duty)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_size_ua_f32((int)arrangement, shellPasses, tHotIn, tColdIn, cHot, cCold, duty, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Both-mixed peak NTU and effectiveness (dimensionless).</summary>
    public static Peak CrossflowBothMixedPeak(double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_peak(cr, out Peak result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Both-mixed peak NTU and effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static PeakF32 CrossflowBothMixedPeak(float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_peak_f32(cr, out PeakF32 result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Both-mixed rising-branch NTU (dimensionless).</summary>
    public static double CrossflowBothMixedNtu(double effectiveness, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_ntu(effectiveness, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_mixed: Both-mixed rising-branch NTU (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowBothMixedNtu(float effectiveness, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_ntu_f32(effectiveness, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_unmixed: Approximate unmixed effectiveness (dimensionless).</summary>
    public static double CrossflowUnmixedEffectivenessApprox(double ntu, double cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_unmixed_effectiveness_approx(ntu, cr, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>crossflow_unmixed: Approximate unmixed effectiveness (dimensionless). This is the 32-bit form.</summary>
    public static float CrossflowUnmixedEffectivenessApprox(float ntu, float cr)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_unmixed_effectiveness_approx_f32(ntu, cr, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>correction: Correction factor by arrangement (dimensionless).</summary>
    public static double CorrectionFactor(Arrangement arrangement, uint shellPasses, double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_correction_factor((int)arrangement, shellPasses, p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>correction: Correction factor by arrangement (dimensionless). This is the 32-bit form.</summary>
    public static float CorrectionFactor(Arrangement arrangement, uint shellPasses, float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_correction_factor_f32((int)arrangement, shellPasses, p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: CrossflowBothMixedCorrectionFactor (64-bit form).</summary>
    public static double CrossflowBothMixedCorrectionFactor(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_correction_factor(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: CrossflowBothMixedCorrectionFactor (32-bit form).</summary>
    public static float CrossflowBothMixedCorrectionFactor(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_crossflow_both_mixed_correction_factor_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellFP (64-bit form).</summary>
    public static double ShellFP(double ntu1, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_f_p(ntu1, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellFP (32-bit form).</summary>
    public static float ShellFP(float ntu1, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_f_p_f32(ntu1, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellFNtu1 (64-bit form).</summary>
    public static double ShellFNtu1(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_f_ntu1(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellFNtu1 (32-bit form).</summary>
    public static float ShellFNtu1(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_f_ntu1_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellFCorrectionFactor (64-bit form).</summary>
    public static double ShellFCorrectionFactor(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_f_correction_factor(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellFCorrectionFactor (32-bit form).</summary>
    public static float ShellFCorrectionFactor(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_f_correction_factor_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJP (64-bit form).</summary>
    public static double ShellJP(double ntu1, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j_p(ntu1, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJP (32-bit form).</summary>
    public static float ShellJP(float ntu1, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j_p_f32(ntu1, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJNtu1 (64-bit form).</summary>
    public static double ShellJNtu1(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j_ntu1(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJNtu1 (32-bit form).</summary>
    public static float ShellJNtu1(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j_ntu1_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJCorrectionFactor (64-bit form).</summary>
    public static double ShellJCorrectionFactor(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j_correction_factor(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJCorrectionFactor (32-bit form).</summary>
    public static float ShellJCorrectionFactor(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j_correction_factor_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellXP (64-bit form).</summary>
    public static double ShellXP(double ntu1, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_x_p(ntu1, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellXP (32-bit form).</summary>
    public static float ShellXP(float ntu1, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_x_p_f32(ntu1, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellXNtu1 (64-bit form).</summary>
    public static double ShellXNtu1(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_x_ntu1(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellXNtu1 (32-bit form).</summary>
    public static float ShellXNtu1(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_x_ntu1_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellXCorrectionFactor (64-bit form).</summary>
    public static double ShellXCorrectionFactor(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_x_correction_factor(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellXCorrectionFactor (32-bit form).</summary>
    public static float ShellXCorrectionFactor(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_x_correction_factor_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJ2P (64-bit form).</summary>
    public static double ShellJ2P(double ntu1, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j2_p(ntu1, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJ2P (32-bit form).</summary>
    public static float ShellJ2P(float ntu1, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j2_p_f32(ntu1, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJ2Ntu1 (64-bit form).</summary>
    public static double ShellJ2Ntu1(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j2_ntu1(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJ2Ntu1 (32-bit form).</summary>
    public static float ShellJ2Ntu1(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j2_ntu1_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJ2CorrectionFactor (64-bit form).</summary>
    public static double ShellJ2CorrectionFactor(double p, double r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j2_correction_factor(p, r, out double result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>shell: ShellJ2CorrectionFactor (32-bit form).</summary>
    public static float ShellJ2CorrectionFactor(float p, float r)
    {
        ErrorDetail detail = default;
        int status = Native.rm_hx_shell_j2_correction_factor_f32(p, r, out float result, ref detail);
        if (status != 0)
        {
            throw HtHxException.FromStatus(status, in detail);
        }

        return result;
    }

    /// <summary>The uncertain form of <c>CounterflowEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CounterflowEffectiveness(Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_counterflow_effectiveness_propagate", null, null, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ParallelFlowEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ParallelFlowEffectiveness(Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_parallel_flow_effectiveness_propagate", null, null, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>PhaseChangeEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult PhaseChangeEffectiveness(Measured ntu)
    {
        return Uncertain.RunOne("rm_hx_phase_change_effectiveness_propagate", null, null, ["ntu"], [ntu.Value], [ntu.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CounterflowNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CounterflowNtu(Measured effectiveness, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_counterflow_ntu_propagate", null, null, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ParallelFlowNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ParallelFlowNtu(Measured effectiveness, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_parallel_flow_ntu_propagate", null, null, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>PhaseChangeNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult PhaseChangeNtu(Measured effectiveness)
    {
        return Uncertain.RunOne("rm_hx_phase_change_ntu_propagate", null, null, ["effectiveness"], [effectiveness.Value], [effectiveness.StdDev], default);
    }

    /// <summary>The uncertain form of <c>LogMeanTemperatureDifference</c>: the value has the bits of the plain result.</summary>
    /// <param name="dtA">The input with its standard deviation.</param>
    /// <param name="dtB">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult LogMeanTemperatureDifference(Measured dtA, Measured dtB)
    {
        return Uncertain.RunOne("rm_hx_log_mean_temperature_difference_propagate", null, null, ["dt_a", "dt_b"], [dtA.Value, dtB.Value], [dtA.StdDev, dtB.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CounterflowLmtd</c>: the value has the bits of the plain result.</summary>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tHotOut">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="tColdOut">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CounterflowLmtd(Measured tHotIn, Measured tHotOut, Measured tColdIn, Measured tColdOut)
    {
        return Uncertain.RunOne("rm_hx_counterflow_lmtd_propagate", null, null, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"], [tHotIn.Value, tHotOut.Value, tColdIn.Value, tColdOut.Value], [tHotIn.StdDev, tHotOut.StdDev, tColdIn.StdDev, tColdOut.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ParallelFlowLmtd</c>: the value has the bits of the plain result.</summary>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tHotOut">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="tColdOut">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ParallelFlowLmtd(Measured tHotIn, Measured tHotOut, Measured tColdIn, Measured tColdOut)
    {
        return Uncertain.RunOne("rm_hx_parallel_flow_lmtd_propagate", null, null, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"], [tHotIn.Value, tHotOut.Value, tColdIn.Value, tColdOut.Value], [tHotIn.StdDev, tHotOut.StdDev, tColdIn.StdDev, tColdOut.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowUnmixedEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowUnmixedEffectiveness(Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_unmixed_effectiveness_propagate", null, null, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowCmaxMixedEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowCmaxMixedEffectiveness(Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_cmax_mixed_effectiveness_propagate", null, null, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowCminMixedEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowCminMixedEffectiveness(Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_cmin_mixed_effectiveness_propagate", null, null, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowBothMixedEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowBothMixedEffectiveness(Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_both_mixed_effectiveness_propagate", null, null, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowCmaxMixedNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowCmaxMixedNtu(Measured effectiveness, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_cmax_mixed_ntu_propagate", null, null, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowCminMixedNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowCminMixedNtu(Measured effectiveness, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_cmin_mixed_ntu_propagate", null, null, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowUnmixedNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowUnmixedNtu(Measured effectiveness, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_unmixed_ntu_propagate", null, null, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellTubeEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellTubeEffectiveness(Measured ntu, Measured cr, uint shellPasses)
    {
        return Uncertain.RunOne("rm_hx_shell_tube_effectiveness_propagate", null, shellPasses, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellTubeNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellTubeNtu(Measured effectiveness, Measured cr, uint shellPasses)
    {
        return Uncertain.RunOne("rm_hx_shell_tube_ntu_propagate", null, shellPasses, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellTubeCorrectionFactor</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellTubeCorrectionFactor(Measured p, Measured r, uint shellPasses)
    {
        return Uncertain.RunOne("rm_hx_shell_tube_correction_factor_propagate", null, shellPasses, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellTubeMaxP</c>: the value has the bits of the plain result.</summary>
    /// <param name="r">The input with its standard deviation.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellTubeMaxP(Measured r, uint shellPasses)
    {
        return Uncertain.RunOne("rm_hx_shell_tube_max_p_propagate", null, shellPasses, ["r"], [r.Value], [r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>Effectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="arrangement">The exact input.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult Effectiveness(Arrangement arrangement, uint shellPasses, Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_effectiveness_propagate", (int)arrangement, shellPasses, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>Rate</c>: the value has the bits of the plain result.</summary>
    /// <param name="arrangement">The exact input.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="cHot">The input with its standard deviation.</param>
    /// <param name="cCold">The input with its standard deviation.</param>
    /// <param name="ua">The input with its standard deviation.</param>
    /// <returns>One result for each of the 3 outputs.</returns>
    public static IReadOnlyList<UncertainResult> Rate(Arrangement arrangement, uint shellPasses, Measured tHotIn, Measured tColdIn, Measured cHot, Measured cCold, Measured ua)
    {
        return Uncertain.Run("rm_hx_rate_propagate", (int)arrangement, shellPasses, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua"], [tHotIn.Value, tColdIn.Value, cHot.Value, cCold.Value, ua.Value], [tHotIn.StdDev, tColdIn.StdDev, cHot.StdDev, cCold.StdDev, ua.StdDev], default, 3);
    }

    /// <summary>The uncertain form of <c>PAndR</c>: the value has the bits of the plain result.</summary>
    /// <param name="tIn">The input with its standard deviation.</param>
    /// <param name="tOut">The input with its standard deviation.</param>
    /// <param name="tOtherIn">The input with its standard deviation.</param>
    /// <param name="tOtherOut">The input with its standard deviation.</param>
    /// <returns>One result for each of the 2 outputs.</returns>
    public static IReadOnlyList<UncertainResult> PAndR(Measured tIn, Measured tOut, Measured tOtherIn, Measured tOtherOut)
    {
        return Uncertain.Run("rm_hx_p_and_r_propagate", null, null, ["t_in", "t_out", "t_other_in", "t_other_out"], [tIn.Value, tOut.Value, tOtherIn.Value, tOtherOut.Value], [tIn.StdDev, tOut.StdDev, tOtherIn.StdDev, tOtherOut.StdDev], default, 2);
    }

    /// <summary>The uncertain form of <c>MeanTemperatureDifference</c>: the value has the bits of the plain result.</summary>
    /// <param name="arrangement">The exact input.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tHotOut">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="tColdOut">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult MeanTemperatureDifference(Arrangement arrangement, uint shellPasses, Measured tHotIn, Measured tHotOut, Measured tColdIn, Measured tColdOut)
    {
        return Uncertain.RunOne("rm_hx_mean_temperature_difference_propagate", (int)arrangement, shellPasses, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out"], [tHotIn.Value, tHotOut.Value, tColdIn.Value, tColdOut.Value], [tHotIn.StdDev, tHotOut.StdDev, tColdIn.StdDev, tColdOut.StdDev], default);
    }

    /// <summary>The uncertain form of <c>UaFromTemperatures</c>: the value has the bits of the plain result.</summary>
    /// <param name="arrangement">The exact input.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tHotOut">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="tColdOut">The input with its standard deviation.</param>
    /// <param name="duty">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult UaFromTemperatures(Arrangement arrangement, uint shellPasses, Measured tHotIn, Measured tHotOut, Measured tColdIn, Measured tColdOut, Measured duty)
    {
        return Uncertain.RunOne("rm_hx_ua_from_temperatures_propagate", (int)arrangement, shellPasses, ["t_hot_in", "t_hot_out", "t_cold_in", "t_cold_out", "duty"], [tHotIn.Value, tHotOut.Value, tColdIn.Value, tColdOut.Value, duty.Value], [tHotIn.StdDev, tHotOut.StdDev, tColdIn.StdDev, tColdOut.StdDev, duty.StdDev], default);
    }

    /// <summary>The uncertain form of <c>SeriesCounterflowEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="unitEffectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <param name="units">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult SeriesCounterflowEffectiveness(Measured unitEffectiveness, Measured cr, uint units)
    {
        return Uncertain.RunOne("rm_hx_series_counterflow_effectiveness_propagate", null, units, ["unit_effectiveness", "cr"], [unitEffectiveness.Value, cr.Value], [unitEffectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>SeriesCounterflowUnitEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <param name="units">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult SeriesCounterflowUnitEffectiveness(Measured effectiveness, Measured cr, uint units)
    {
        return Uncertain.RunOne("rm_hx_series_counterflow_unit_effectiveness_propagate", null, units, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>SeriesParallelEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="unitEffectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <param name="units">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult SeriesParallelEffectiveness(Measured unitEffectiveness, Measured cr, uint units)
    {
        return Uncertain.RunOne("rm_hx_series_parallel_effectiveness_propagate", null, units, ["unit_effectiveness", "cr"], [unitEffectiveness.Value, cr.Value], [unitEffectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>SeriesParallelUnitEffectiveness</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <param name="units">The exact input.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult SeriesParallelUnitEffectiveness(Measured effectiveness, Measured cr, uint units)
    {
        return Uncertain.RunOne("rm_hx_series_parallel_unit_effectiveness_propagate", null, units, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CounterflowTemperaturesAt</c>: the value has the bits of the plain result.</summary>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="cHot">The input with its standard deviation.</param>
    /// <param name="cCold">The input with its standard deviation.</param>
    /// <param name="ua">The input with its standard deviation.</param>
    /// <param name="z">The input with its standard deviation.</param>
    /// <returns>One result for each of the 2 outputs.</returns>
    public static IReadOnlyList<UncertainResult> CounterflowTemperaturesAt(Measured tHotIn, Measured tColdIn, Measured cHot, Measured cCold, Measured ua, Measured z)
    {
        return Uncertain.Run("rm_hx_counterflow_temperatures_at_propagate", null, null, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"], [tHotIn.Value, tColdIn.Value, cHot.Value, cCold.Value, ua.Value, z.Value], [tHotIn.StdDev, tColdIn.StdDev, cHot.StdDev, cCold.StdDev, ua.StdDev, z.StdDev], default, 2);
    }

    /// <summary>The uncertain form of <c>ParallelFlowTemperaturesAt</c>: the value has the bits of the plain result.</summary>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="cHot">The input with its standard deviation.</param>
    /// <param name="cCold">The input with its standard deviation.</param>
    /// <param name="ua">The input with its standard deviation.</param>
    /// <param name="z">The input with its standard deviation.</param>
    /// <returns>One result for each of the 2 outputs.</returns>
    public static IReadOnlyList<UncertainResult> ParallelFlowTemperaturesAt(Measured tHotIn, Measured tColdIn, Measured cHot, Measured cCold, Measured ua, Measured z)
    {
        return Uncertain.Run("rm_hx_parallel_flow_temperatures_at_propagate", null, null, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "ua", "z"], [tHotIn.Value, tColdIn.Value, cHot.Value, cCold.Value, ua.Value, z.Value], [tHotIn.StdDev, tColdIn.StdDev, cHot.StdDev, cCold.StdDev, ua.StdDev, z.StdDev], default, 2);
    }

    /// <summary>The uncertain form of <c>Ntu</c>: the value has the bits of the plain result.</summary>
    /// <param name="arrangement">The exact input.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult Ntu(Arrangement arrangement, uint shellPasses, Measured effectiveness, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_ntu_propagate", (int)arrangement, shellPasses, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>SizeUa</c>: the value has the bits of the plain result.</summary>
    /// <param name="arrangement">The exact input.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <param name="tHotIn">The input with its standard deviation.</param>
    /// <param name="tColdIn">The input with its standard deviation.</param>
    /// <param name="cHot">The input with its standard deviation.</param>
    /// <param name="cCold">The input with its standard deviation.</param>
    /// <param name="duty">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult SizeUa(Arrangement arrangement, uint shellPasses, Measured tHotIn, Measured tColdIn, Measured cHot, Measured cCold, Measured duty)
    {
        return Uncertain.RunOne("rm_hx_size_ua_propagate", (int)arrangement, shellPasses, ["t_hot_in", "t_cold_in", "c_hot", "c_cold", "duty"], [tHotIn.Value, tColdIn.Value, cHot.Value, cCold.Value, duty.Value], [tHotIn.StdDev, tColdIn.StdDev, cHot.StdDev, cCold.StdDev, duty.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowBothMixedPeak</c>: the value has the bits of the plain result.</summary>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>One result for each of the 2 outputs.</returns>
    public static IReadOnlyList<UncertainResult> CrossflowBothMixedPeak(Measured cr)
    {
        return Uncertain.Run("rm_hx_crossflow_both_mixed_peak_propagate", null, null, ["cr"], [cr.Value], [cr.StdDev], default, 2);
    }

    /// <summary>The uncertain form of <c>CrossflowBothMixedNtu</c>: the value has the bits of the plain result.</summary>
    /// <param name="effectiveness">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowBothMixedNtu(Measured effectiveness, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_both_mixed_ntu_propagate", null, null, ["effectiveness", "cr"], [effectiveness.Value, cr.Value], [effectiveness.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowBothMixedCorrectionFactor</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowBothMixedCorrectionFactor(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_crossflow_both_mixed_correction_factor_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellFP</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu1">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellFP(Measured ntu1, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_f_p_propagate", null, null, ["ntu1", "r"], [ntu1.Value, r.Value], [ntu1.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellFNtu1</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellFNtu1(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_f_ntu1_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellFCorrectionFactor</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellFCorrectionFactor(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_f_correction_factor_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellJP</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu1">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellJP(Measured ntu1, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_j_p_propagate", null, null, ["ntu1", "r"], [ntu1.Value, r.Value], [ntu1.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellJNtu1</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellJNtu1(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_j_ntu1_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellJCorrectionFactor</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellJCorrectionFactor(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_j_correction_factor_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellXP</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu1">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellXP(Measured ntu1, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_x_p_propagate", null, null, ["ntu1", "r"], [ntu1.Value, r.Value], [ntu1.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellXNtu1</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellXNtu1(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_x_ntu1_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellXCorrectionFactor</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellXCorrectionFactor(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_x_correction_factor_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellJ2P</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu1">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellJ2P(Measured ntu1, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_j2_p_propagate", null, null, ["ntu1", "r"], [ntu1.Value, r.Value], [ntu1.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellJ2Ntu1</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellJ2Ntu1(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_j2_ntu1_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>ShellJ2CorrectionFactor</c>: the value has the bits of the plain result.</summary>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult ShellJ2CorrectionFactor(Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_shell_j2_correction_factor_propagate", null, null, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CrossflowUnmixedEffectivenessApprox</c>: the value has the bits of the plain result.</summary>
    /// <param name="ntu">The input with its standard deviation.</param>
    /// <param name="cr">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CrossflowUnmixedEffectivenessApprox(Measured ntu, Measured cr)
    {
        return Uncertain.RunOne("rm_hx_crossflow_unmixed_effectiveness_approx_propagate", null, null, ["ntu", "cr"], [ntu.Value, cr.Value], [ntu.StdDev, cr.StdDev], default);
    }

    /// <summary>The uncertain form of <c>CorrectionFactor</c>: the value has the bits of the plain result.</summary>
    /// <param name="arrangement">The exact input.</param>
    /// <param name="shellPasses">The exact input.</param>
    /// <param name="p">The input with its standard deviation.</param>
    /// <param name="r">The input with its standard deviation.</param>
    /// <returns>The result with its standard deviation and gradient.</returns>
    public static UncertainResult CorrectionFactor(Arrangement arrangement, uint shellPasses, Measured p, Measured r)
    {
        return Uncertain.RunOne("rm_hx_correction_factor_propagate", (int)arrangement, shellPasses, ["p", "r"], [p.Value, r.Value], [p.StdDev, r.StdDev], default);
    }
}
