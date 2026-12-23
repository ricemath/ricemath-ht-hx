// Copyright (c) 2026 Kevin J. Rice
using System;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.HtHx;

/// <summary>Source-generated P/Invoke declarations for the C library.</summary>
internal static partial class Native
{
    internal const string Library = "ricemath_ht_hx_capi";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Loader.Resolve);
    }

    [LibraryImport(Library, EntryPoint = "rm_hx_version")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial IntPtr rm_hx_version();

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_effectiveness(double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_effectiveness_f32(float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_effectiveness(double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_effectiveness_f32(float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_phase_change_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_phase_change_effectiveness(double ntu, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_phase_change_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_phase_change_effectiveness_f32(float ntu, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_ntu(double effectiveness, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_ntu_f32(float effectiveness, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_ntu(double effectiveness, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_ntu_f32(float effectiveness, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_phase_change_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_phase_change_ntu(double effectiveness, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_phase_change_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_phase_change_ntu_f32(float effectiveness, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_log_mean_temperature_difference")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_log_mean_temperature_difference(double dtA, double dtB, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_log_mean_temperature_difference_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_log_mean_temperature_difference_f32(float dtA, float dtB, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_lmtd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_lmtd(double tHotIn, double tHotOut, double tColdIn, double tColdOut, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_lmtd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_lmtd_f32(float tHotIn, float tHotOut, float tColdIn, float tColdOut, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_lmtd")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_lmtd(double tHotIn, double tHotOut, double tColdIn, double tColdOut, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_lmtd_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_lmtd_f32(float tHotIn, float tHotOut, float tColdIn, float tColdOut, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_unmixed_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_unmixed_effectiveness(double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_unmixed_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_unmixed_effectiveness_f32(float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmax_mixed_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmax_mixed_effectiveness(double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmax_mixed_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmax_mixed_effectiveness_f32(float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmin_mixed_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmin_mixed_effectiveness(double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmin_mixed_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmin_mixed_effectiveness_f32(float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_effectiveness(double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_effectiveness_f32(float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmax_mixed_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmax_mixed_ntu(double effectiveness, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmax_mixed_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmax_mixed_ntu_f32(float effectiveness, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmin_mixed_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmin_mixed_ntu(double effectiveness, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_cmin_mixed_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_cmin_mixed_ntu_f32(float effectiveness, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_unmixed_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_unmixed_ntu(double effectiveness, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_unmixed_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_unmixed_ntu_f32(float effectiveness, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_effectiveness(double ntu, double cr, uint shellPasses, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_effectiveness_f32(float ntu, float cr, uint shellPasses, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_ntu(double effectiveness, double cr, uint shellPasses, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_ntu_f32(float effectiveness, float cr, uint shellPasses, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_correction_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_correction_factor(double p, double r, uint shellPasses, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_correction_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_correction_factor_f32(float p, float r, uint shellPasses, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_max_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_max_p(double r, uint shellPasses, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_tube_max_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_tube_max_p_f32(float r, uint shellPasses, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_effectiveness(int arrangement, uint shellPasses, double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_rate")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_rate(int arrangement, uint shellPasses, double tHotIn, double tColdIn, double cHot, double cCold, double ua, out Rating result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_effectiveness_f32(int arrangement, uint shellPasses, float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_rate_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_rate_f32(int arrangement, uint shellPasses, float tHotIn, float tColdIn, float cHot, float cCold, float ua, out RatingF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_p_and_r")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_p_and_r(double tIn, double tOut, double tOtherIn, double tOtherOut, out PAndR result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_p_and_r_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_p_and_r_f32(float tIn, float tOut, float tOtherIn, float tOtherOut, out PAndRF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_mean_temperature_difference")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_mean_temperature_difference(int arrangement, uint shellPasses, double tHotIn, double tHotOut, double tColdIn, double tColdOut, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_mean_temperature_difference_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_mean_temperature_difference_f32(int arrangement, uint shellPasses, float tHotIn, float tHotOut, float tColdIn, float tColdOut, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_ua_from_temperatures")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_ua_from_temperatures(int arrangement, uint shellPasses, double tHotIn, double tHotOut, double tColdIn, double tColdOut, double duty, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_ua_from_temperatures_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_ua_from_temperatures_f32(int arrangement, uint shellPasses, float tHotIn, float tHotOut, float tColdIn, float tColdOut, float duty, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_counterflow_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_counterflow_effectiveness(double unitEffectiveness, double cr, uint units, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_counterflow_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_counterflow_effectiveness_f32(float unitEffectiveness, float cr, uint units, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_counterflow_unit_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_counterflow_unit_effectiveness(double effectiveness, double cr, uint units, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_counterflow_unit_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_counterflow_unit_effectiveness_f32(float effectiveness, float cr, uint units, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_parallel_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_parallel_effectiveness(double unitEffectiveness, double cr, uint units, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_parallel_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_parallel_effectiveness_f32(float unitEffectiveness, float cr, uint units, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_parallel_unit_effectiveness")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_parallel_unit_effectiveness(double effectiveness, double cr, uint units, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_series_parallel_unit_effectiveness_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_series_parallel_unit_effectiveness_f32(float effectiveness, float cr, uint units, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_temperatures_at")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_temperatures_at(double tHotIn, double tColdIn, double cHot, double cCold, double ua, double z, out Temperatures result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_counterflow_temperatures_at_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_counterflow_temperatures_at_f32(float tHotIn, float tColdIn, float cHot, float cCold, float ua, float z, out TemperaturesF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_temperatures_at")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_temperatures_at(double tHotIn, double tColdIn, double cHot, double cCold, double ua, double z, out Temperatures result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_parallel_flow_temperatures_at_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_parallel_flow_temperatures_at_f32(float tHotIn, float tColdIn, float cHot, float cCold, float ua, float z, out TemperaturesF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_ntu(int arrangement, uint shellPasses, double effectiveness, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_ntu_f32(int arrangement, uint shellPasses, float effectiveness, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_size_ua")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_size_ua(int arrangement, uint shellPasses, double tHotIn, double tColdIn, double cHot, double cCold, double duty, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_size_ua_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_size_ua_f32(int arrangement, uint shellPasses, float tHotIn, float tColdIn, float cHot, float cCold, float duty, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_peak")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_peak(double cr, out Peak result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_peak_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_peak_f32(float cr, out PeakF32 result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_ntu")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_ntu(double effectiveness, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_ntu_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_ntu_f32(float effectiveness, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_unmixed_effectiveness_approx")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_unmixed_effectiveness_approx(double ntu, double cr, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_unmixed_effectiveness_approx_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_unmixed_effectiveness_approx_f32(float ntu, float cr, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_correction_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_correction_factor(int arrangement, uint shellPasses, double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_correction_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_correction_factor_f32(int arrangement, uint shellPasses, float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_correction_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_correction_factor(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_crossflow_both_mixed_correction_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_crossflow_both_mixed_correction_factor_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_f_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_f_p(double ntu1, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_f_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_f_p_f32(float ntu1, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_f_ntu1")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_f_ntu1(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_f_ntu1_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_f_ntu1_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_f_correction_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_f_correction_factor(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_f_correction_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_f_correction_factor_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j_p(double ntu1, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j_p_f32(float ntu1, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j_ntu1")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j_ntu1(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j_ntu1_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j_ntu1_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j_correction_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j_correction_factor(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j_correction_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j_correction_factor_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_x_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_x_p(double ntu1, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_x_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_x_p_f32(float ntu1, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_x_ntu1")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_x_ntu1(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_x_ntu1_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_x_ntu1_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_x_correction_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_x_correction_factor(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_x_correction_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_x_correction_factor_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j2_p")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j2_p(double ntu1, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j2_p_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j2_p_f32(float ntu1, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j2_ntu1")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j2_ntu1(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j2_ntu1_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j2_ntu1_f32(float p, float r, out float result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j2_correction_factor")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j2_correction_factor(double p, double r, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_hx_shell_j2_correction_factor_f32")]
    [UnmanagedCallConv(CallConvs = new[] { typeof(CallConvCdecl) })]
    internal static partial int rm_hx_shell_j2_correction_factor_f32(float p, float r, out float result, ref ErrorDetail detail);
}
