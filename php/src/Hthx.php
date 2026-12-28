<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.

declare(strict_types=1);

namespace RiceMath\HtHx;

/** One static method for each function of the C library. */
final class Hthx
{
    /** Call `rm_hx_version`. */
    public static function version(): string
    {
        return Library::text('rm_hx_version', []);
    }

    /** Call `rm_hx_counterflow_effectiveness`. */
    public static function counterflowEffectiveness(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_counterflow_effectiveness', 'double', [$ntu, $cr]);
    }

    /** Call `rm_hx_counterflow_effectiveness_f32`. */
    public static function counterflowEffectivenessF32(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_counterflow_effectiveness_f32', 'float', [$ntu, $cr]);
    }

    /** Call `rm_hx_parallel_flow_effectiveness`. */
    public static function parallelFlowEffectiveness(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_parallel_flow_effectiveness', 'double', [$ntu, $cr]);
    }

    /** Call `rm_hx_parallel_flow_effectiveness_f32`. */
    public static function parallelFlowEffectivenessF32(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_parallel_flow_effectiveness_f32', 'float', [$ntu, $cr]);
    }

    /** Call `rm_hx_phase_change_effectiveness`. */
    public static function phaseChangeEffectiveness(float $ntu): float
    {
        return Library::scalar('rm_hx_phase_change_effectiveness', 'double', [$ntu]);
    }

    /** Call `rm_hx_phase_change_effectiveness_f32`. */
    public static function phaseChangeEffectivenessF32(float $ntu): float
    {
        return Library::scalar('rm_hx_phase_change_effectiveness_f32', 'float', [$ntu]);
    }

    /** Call `rm_hx_counterflow_ntu`. */
    public static function counterflowNtu(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_counterflow_ntu', 'double', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_counterflow_ntu_f32`. */
    public static function counterflowNtuF32(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_counterflow_ntu_f32', 'float', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_parallel_flow_ntu`. */
    public static function parallelFlowNtu(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_parallel_flow_ntu', 'double', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_parallel_flow_ntu_f32`. */
    public static function parallelFlowNtuF32(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_parallel_flow_ntu_f32', 'float', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_phase_change_ntu`. */
    public static function phaseChangeNtu(float $effectiveness): float
    {
        return Library::scalar('rm_hx_phase_change_ntu', 'double', [$effectiveness]);
    }

    /** Call `rm_hx_phase_change_ntu_f32`. */
    public static function phaseChangeNtuF32(float $effectiveness): float
    {
        return Library::scalar('rm_hx_phase_change_ntu_f32', 'float', [$effectiveness]);
    }

    /** Call `rm_hx_log_mean_temperature_difference`. */
    public static function logMeanTemperatureDifference(float $dtA, float $dtB): float
    {
        return Library::scalar('rm_hx_log_mean_temperature_difference', 'double', [$dtA, $dtB]);
    }

    /** Call `rm_hx_log_mean_temperature_difference_f32`. */
    public static function logMeanTemperatureDifferenceF32(float $dtA, float $dtB): float
    {
        return Library::scalar('rm_hx_log_mean_temperature_difference_f32', 'float', [$dtA, $dtB]);
    }

    /** Call `rm_hx_counterflow_lmtd`. */
    public static function counterflowLmtd(float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut): float
    {
        return Library::scalar('rm_hx_counterflow_lmtd', 'double', [$tHotIn, $tHotOut, $tColdIn, $tColdOut]);
    }

    /** Call `rm_hx_counterflow_lmtd_f32`. */
    public static function counterflowLmtdF32(float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut): float
    {
        return Library::scalar('rm_hx_counterflow_lmtd_f32', 'float', [$tHotIn, $tHotOut, $tColdIn, $tColdOut]);
    }

    /** Call `rm_hx_parallel_flow_lmtd`. */
    public static function parallelFlowLmtd(float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut): float
    {
        return Library::scalar('rm_hx_parallel_flow_lmtd', 'double', [$tHotIn, $tHotOut, $tColdIn, $tColdOut]);
    }

    /** Call `rm_hx_parallel_flow_lmtd_f32`. */
    public static function parallelFlowLmtdF32(float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut): float
    {
        return Library::scalar('rm_hx_parallel_flow_lmtd_f32', 'float', [$tHotIn, $tHotOut, $tColdIn, $tColdOut]);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness`. */
    public static function crossflowUnmixedEffectiveness(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_unmixed_effectiveness', 'double', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness_f32`. */
    public static function crossflowUnmixedEffectivenessF32(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_unmixed_effectiveness_f32', 'float', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_effectiveness`. */
    public static function crossflowCmaxMixedEffectiveness(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmax_mixed_effectiveness', 'double', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_effectiveness_f32`. */
    public static function crossflowCmaxMixedEffectivenessF32(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmax_mixed_effectiveness_f32', 'float', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_effectiveness`. */
    public static function crossflowCminMixedEffectiveness(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmin_mixed_effectiveness', 'double', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_effectiveness_f32`. */
    public static function crossflowCminMixedEffectivenessF32(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmin_mixed_effectiveness_f32', 'float', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_both_mixed_effectiveness`. */
    public static function crossflowBothMixedEffectiveness(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_both_mixed_effectiveness', 'double', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_both_mixed_effectiveness_f32`. */
    public static function crossflowBothMixedEffectivenessF32(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_both_mixed_effectiveness_f32', 'float', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_ntu`. */
    public static function crossflowCmaxMixedNtu(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmax_mixed_ntu', 'double', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_ntu_f32`. */
    public static function crossflowCmaxMixedNtuF32(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmax_mixed_ntu_f32', 'float', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_ntu`. */
    public static function crossflowCminMixedNtu(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmin_mixed_ntu', 'double', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_ntu_f32`. */
    public static function crossflowCminMixedNtuF32(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_cmin_mixed_ntu_f32', 'float', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_crossflow_unmixed_ntu`. */
    public static function crossflowUnmixedNtu(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_unmixed_ntu', 'double', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_crossflow_unmixed_ntu_f32`. */
    public static function crossflowUnmixedNtuF32(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_unmixed_ntu_f32', 'float', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_shell_tube_effectiveness`. */
    public static function shellTubeEffectiveness(float $ntu, float $cr, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_effectiveness', 'double', [$ntu, $cr, $shellPasses]);
    }

    /** Call `rm_hx_shell_tube_effectiveness_f32`. */
    public static function shellTubeEffectivenessF32(float $ntu, float $cr, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_effectiveness_f32', 'float', [$ntu, $cr, $shellPasses]);
    }

    /** Call `rm_hx_shell_tube_ntu`. */
    public static function shellTubeNtu(float $effectiveness, float $cr, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_ntu', 'double', [$effectiveness, $cr, $shellPasses]);
    }

    /** Call `rm_hx_shell_tube_ntu_f32`. */
    public static function shellTubeNtuF32(float $effectiveness, float $cr, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_ntu_f32', 'float', [$effectiveness, $cr, $shellPasses]);
    }

    /** Call `rm_hx_shell_tube_correction_factor`. */
    public static function shellTubeCorrectionFactor(float $p, float $r, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_correction_factor', 'double', [$p, $r, $shellPasses]);
    }

    /** Call `rm_hx_shell_tube_correction_factor_f32`. */
    public static function shellTubeCorrectionFactorF32(float $p, float $r, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_correction_factor_f32', 'float', [$p, $r, $shellPasses]);
    }

    /** Call `rm_hx_shell_tube_max_p`. */
    public static function shellTubeMaxP(float $r, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_max_p', 'double', [$r, $shellPasses]);
    }

    /** Call `rm_hx_shell_tube_max_p_f32`. */
    public static function shellTubeMaxPF32(float $r, int $shellPasses): float
    {
        return Library::scalar('rm_hx_shell_tube_max_p_f32', 'float', [$r, $shellPasses]);
    }

    /** Call `rm_hx_effectiveness`. */
    public static function effectiveness(Arrangement $arrangement, int $shellPasses, float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_effectiveness', 'double', [$arrangement->value, $shellPasses, $ntu, $cr]);
    }

    /** Call `rm_hx_rate`. */
    public static function rate(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $ua): Rating
    {
        return new Rating(...Library::struct('rm_hx_rate', 'rm_hx_rating', ['duty', 't_hot_out', 't_cold_out'], [$arrangement->value, $shellPasses, $tHotIn, $tColdIn, $cHot, $cCold, $ua]));
    }

    /** Call `rm_hx_effectiveness_f32`. */
    public static function effectivenessF32(Arrangement $arrangement, int $shellPasses, float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_effectiveness_f32', 'float', [$arrangement->value, $shellPasses, $ntu, $cr]);
    }

    /** Call `rm_hx_rate_f32`. */
    public static function rateF32(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $ua): Rating
    {
        return new Rating(...Library::struct('rm_hx_rate_f32', 'rm_hx_rating_f32', ['duty', 't_hot_out', 't_cold_out'], [$arrangement->value, $shellPasses, $tHotIn, $tColdIn, $cHot, $cCold, $ua]));
    }

    /** Call `rm_hx_crossflow_both_mixed_correction_factor`. */
    public static function crossflowBothMixedCorrectionFactor(float $p, float $r): float
    {
        return Library::scalar('rm_hx_crossflow_both_mixed_correction_factor', 'double', [$p, $r]);
    }

    /** Call `rm_hx_crossflow_both_mixed_correction_factor_f32`. */
    public static function crossflowBothMixedCorrectionFactorF32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_crossflow_both_mixed_correction_factor_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_f_p`. */
    public static function shellFP(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_f_p', 'double', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_f_p_f32`. */
    public static function shellFPF32(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_f_p_f32', 'float', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_f_ntu1`. */
    public static function shellFNtu1(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_f_ntu1', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_f_ntu1_f32`. */
    public static function shellFNtu1F32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_f_ntu1_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_f_correction_factor`. */
    public static function shellFCorrectionFactor(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_f_correction_factor', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_f_correction_factor_f32`. */
    public static function shellFCorrectionFactorF32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_f_correction_factor_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_j_p`. */
    public static function shellJP(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_j_p', 'double', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_j_p_f32`. */
    public static function shellJPF32(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_j_p_f32', 'float', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_j_ntu1`. */
    public static function shellJNtu1(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j_ntu1', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_j_ntu1_f32`. */
    public static function shellJNtu1F32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j_ntu1_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_j_correction_factor`. */
    public static function shellJCorrectionFactor(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j_correction_factor', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_j_correction_factor_f32`. */
    public static function shellJCorrectionFactorF32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j_correction_factor_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_x_p`. */
    public static function shellXP(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_x_p', 'double', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_x_p_f32`. */
    public static function shellXPF32(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_x_p_f32', 'float', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_x_ntu1`. */
    public static function shellXNtu1(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_x_ntu1', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_x_ntu1_f32`. */
    public static function shellXNtu1F32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_x_ntu1_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_x_correction_factor`. */
    public static function shellXCorrectionFactor(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_x_correction_factor', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_x_correction_factor_f32`. */
    public static function shellXCorrectionFactorF32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_x_correction_factor_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_j2_p`. */
    public static function shellJ2P(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_j2_p', 'double', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_j2_p_f32`. */
    public static function shellJ2PF32(float $ntu1, float $r): float
    {
        return Library::scalar('rm_hx_shell_j2_p_f32', 'float', [$ntu1, $r]);
    }

    /** Call `rm_hx_shell_j2_ntu1`. */
    public static function shellJ2Ntu1(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j2_ntu1', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_j2_ntu1_f32`. */
    public static function shellJ2Ntu1F32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j2_ntu1_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_shell_j2_correction_factor`. */
    public static function shellJ2CorrectionFactor(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j2_correction_factor', 'double', [$p, $r]);
    }

    /** Call `rm_hx_shell_j2_correction_factor_f32`. */
    public static function shellJ2CorrectionFactorF32(float $p, float $r): float
    {
        return Library::scalar('rm_hx_shell_j2_correction_factor_f32', 'float', [$p, $r]);
    }

    /** Call `rm_hx_p_and_r`. */
    public static function pAndR(float $tIn, float $tOut, float $tOtherIn, float $tOtherOut): array
    {
        return Library::vector('rm_hx_p_and_r', 'double', 2, [$tIn, $tOut, $tOtherIn, $tOtherOut]);
    }

    /** Call `rm_hx_p_and_r_f32`. */
    public static function pAndRF32(float $tIn, float $tOut, float $tOtherIn, float $tOtherOut): array
    {
        return Library::vector('rm_hx_p_and_r_f32', 'float', 2, [$tIn, $tOut, $tOtherIn, $tOtherOut]);
    }

    /** Call `rm_hx_mean_temperature_difference`. */
    public static function meanTemperatureDifference(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut): float
    {
        return Library::scalar('rm_hx_mean_temperature_difference', 'double', [$arrangement->value, $shellPasses, $tHotIn, $tHotOut, $tColdIn, $tColdOut]);
    }

    /** Call `rm_hx_mean_temperature_difference_f32`. */
    public static function meanTemperatureDifferenceF32(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut): float
    {
        return Library::scalar('rm_hx_mean_temperature_difference_f32', 'float', [$arrangement->value, $shellPasses, $tHotIn, $tHotOut, $tColdIn, $tColdOut]);
    }

    /** Call `rm_hx_ua_from_temperatures`. */
    public static function uaFromTemperatures(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut, float $duty): float
    {
        return Library::scalar('rm_hx_ua_from_temperatures', 'double', [$arrangement->value, $shellPasses, $tHotIn, $tHotOut, $tColdIn, $tColdOut, $duty]);
    }

    /** Call `rm_hx_ua_from_temperatures_f32`. */
    public static function uaFromTemperaturesF32(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tHotOut, float $tColdIn, float $tColdOut, float $duty): float
    {
        return Library::scalar('rm_hx_ua_from_temperatures_f32', 'float', [$arrangement->value, $shellPasses, $tHotIn, $tHotOut, $tColdIn, $tColdOut, $duty]);
    }

    /** Call `rm_hx_series_counterflow_effectiveness`. */
    public static function seriesCounterflowEffectiveness(float $unitEffectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_counterflow_effectiveness', 'double', [$unitEffectiveness, $cr, $units]);
    }

    /** Call `rm_hx_series_counterflow_effectiveness_f32`. */
    public static function seriesCounterflowEffectivenessF32(float $unitEffectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_counterflow_effectiveness_f32', 'float', [$unitEffectiveness, $cr, $units]);
    }

    /** Call `rm_hx_series_counterflow_unit_effectiveness`. */
    public static function seriesCounterflowUnitEffectiveness(float $effectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_counterflow_unit_effectiveness', 'double', [$effectiveness, $cr, $units]);
    }

    /** Call `rm_hx_series_counterflow_unit_effectiveness_f32`. */
    public static function seriesCounterflowUnitEffectivenessF32(float $effectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_counterflow_unit_effectiveness_f32', 'float', [$effectiveness, $cr, $units]);
    }

    /** Call `rm_hx_series_parallel_effectiveness`. */
    public static function seriesParallelEffectiveness(float $unitEffectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_parallel_effectiveness', 'double', [$unitEffectiveness, $cr, $units]);
    }

    /** Call `rm_hx_series_parallel_effectiveness_f32`. */
    public static function seriesParallelEffectivenessF32(float $unitEffectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_parallel_effectiveness_f32', 'float', [$unitEffectiveness, $cr, $units]);
    }

    /** Call `rm_hx_series_parallel_unit_effectiveness`. */
    public static function seriesParallelUnitEffectiveness(float $effectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_parallel_unit_effectiveness', 'double', [$effectiveness, $cr, $units]);
    }

    /** Call `rm_hx_series_parallel_unit_effectiveness_f32`. */
    public static function seriesParallelUnitEffectivenessF32(float $effectiveness, float $cr, int $units): float
    {
        return Library::scalar('rm_hx_series_parallel_unit_effectiveness_f32', 'float', [$effectiveness, $cr, $units]);
    }

    /** Call `rm_hx_counterflow_temperatures_at`. */
    public static function counterflowTemperaturesAt(float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $ua, float $z): array
    {
        return Library::vector('rm_hx_counterflow_temperatures_at', 'double', 2, [$tHotIn, $tColdIn, $cHot, $cCold, $ua, $z]);
    }

    /** Call `rm_hx_counterflow_temperatures_at_f32`. */
    public static function counterflowTemperaturesAtF32(float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $ua, float $z): array
    {
        return Library::vector('rm_hx_counterflow_temperatures_at_f32', 'float', 2, [$tHotIn, $tColdIn, $cHot, $cCold, $ua, $z]);
    }

    /** Call `rm_hx_parallel_flow_temperatures_at`. */
    public static function parallelFlowTemperaturesAt(float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $ua, float $z): array
    {
        return Library::vector('rm_hx_parallel_flow_temperatures_at', 'double', 2, [$tHotIn, $tColdIn, $cHot, $cCold, $ua, $z]);
    }

    /** Call `rm_hx_parallel_flow_temperatures_at_f32`. */
    public static function parallelFlowTemperaturesAtF32(float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $ua, float $z): array
    {
        return Library::vector('rm_hx_parallel_flow_temperatures_at_f32', 'float', 2, [$tHotIn, $tColdIn, $cHot, $cCold, $ua, $z]);
    }

    /** Call `rm_hx_ntu`. */
    public static function ntu(Arrangement $arrangement, int $shellPasses, float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_ntu', 'double', [$arrangement->value, $shellPasses, $effectiveness, $cr]);
    }

    /** Call `rm_hx_ntu_f32`. */
    public static function ntuF32(Arrangement $arrangement, int $shellPasses, float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_ntu_f32', 'float', [$arrangement->value, $shellPasses, $effectiveness, $cr]);
    }

    /** Call `rm_hx_size_ua`. */
    public static function sizeUa(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $duty): float
    {
        return Library::scalar('rm_hx_size_ua', 'double', [$arrangement->value, $shellPasses, $tHotIn, $tColdIn, $cHot, $cCold, $duty]);
    }

    /** Call `rm_hx_size_ua_f32`. */
    public static function sizeUaF32(Arrangement $arrangement, int $shellPasses, float $tHotIn, float $tColdIn, float $cHot, float $cCold, float $duty): float
    {
        return Library::scalar('rm_hx_size_ua_f32', 'float', [$arrangement->value, $shellPasses, $tHotIn, $tColdIn, $cHot, $cCold, $duty]);
    }

    /** Call `rm_hx_crossflow_both_mixed_peak`. */
    public static function crossflowBothMixedPeak(float $cr): Peak
    {
        return new Peak(...Library::struct('rm_hx_crossflow_both_mixed_peak', 'rm_hx_peak', ['ntu', 'effectiveness'], [$cr]));
    }

    /** Call `rm_hx_crossflow_both_mixed_peak_f32`. */
    public static function crossflowBothMixedPeakF32(float $cr): Peak
    {
        return new Peak(...Library::struct('rm_hx_crossflow_both_mixed_peak_f32', 'rm_hx_peak_f32', ['ntu', 'effectiveness'], [$cr]));
    }

    /** Call `rm_hx_crossflow_both_mixed_ntu`. */
    public static function crossflowBothMixedNtu(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_both_mixed_ntu', 'double', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_crossflow_both_mixed_ntu_f32`. */
    public static function crossflowBothMixedNtuF32(float $effectiveness, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_both_mixed_ntu_f32', 'float', [$effectiveness, $cr]);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness_approx`. */
    public static function crossflowUnmixedEffectivenessApprox(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_unmixed_effectiveness_approx', 'double', [$ntu, $cr]);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness_approx_f32`. */
    public static function crossflowUnmixedEffectivenessApproxF32(float $ntu, float $cr): float
    {
        return Library::scalar('rm_hx_crossflow_unmixed_effectiveness_approx_f32', 'float', [$ntu, $cr]);
    }

    /** Call `rm_hx_correction_factor`. */
    public static function correctionFactor(Arrangement $arrangement, int $shellPasses, float $p, float $r): float
    {
        return Library::scalar('rm_hx_correction_factor', 'double', [$arrangement->value, $shellPasses, $p, $r]);
    }

    /** Call `rm_hx_correction_factor_f32`. */
    public static function correctionFactorF32(Arrangement $arrangement, int $shellPasses, float $p, float $r): float
    {
        return Library::scalar('rm_hx_correction_factor_f32', 'float', [$arrangement->value, $shellPasses, $p, $r]);
    }

    /** Call `rm_ht_hx_note_text`. */
    public static function noteText(int $note): string
    {
        return Library::text('rm_ht_hx_note_text', [$note]);
    }

    /** Call `rm_hx_correction_factor_propagate`. */
    public static function correctionFactorPropagate(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_correction_factor_propagate', 'double', [2, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_correction_factor_propagate_f32`. */
    public static function correctionFactorPropagateF32(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_correction_factor_propagate_f32', 'float', [2, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_effectiveness_propagate`. */
    public static function counterflowEffectivenessPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_effectiveness_propagate_f32`. */
    public static function counterflowEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_lmtd_propagate`. */
    public static function counterflowLmtdPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_lmtd_propagate', 'double', [4, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_lmtd_propagate_f32`. */
    public static function counterflowLmtdPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_lmtd_propagate_f32', 'float', [4, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_ntu_propagate`. */
    public static function counterflowNtuPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_ntu_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_ntu_propagate_f32`. */
    public static function counterflowNtuPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_ntu_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_temperatures_at_propagate`. */
    public static function counterflowTemperaturesAtPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_temperatures_at_propagate', 'double', [6, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_counterflow_temperatures_at_propagate_f32`. */
    public static function counterflowTemperaturesAtPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_counterflow_temperatures_at_propagate_f32', 'float', [6, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_correction_factor_propagate`. */
    public static function crossflowBothMixedCorrectionFactorPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_correction_factor_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_correction_factor_propagate_f32`. */
    public static function crossflowBothMixedCorrectionFactorPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_correction_factor_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_effectiveness_propagate`. */
    public static function crossflowBothMixedEffectivenessPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_effectiveness_propagate_f32`. */
    public static function crossflowBothMixedEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_ntu_propagate`. */
    public static function crossflowBothMixedNtuPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_ntu_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_ntu_propagate_f32`. */
    public static function crossflowBothMixedNtuPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_ntu_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_peak_propagate`. */
    public static function crossflowBothMixedPeakPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_peak_propagate', 'double', [1, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_both_mixed_peak_propagate_f32`. */
    public static function crossflowBothMixedPeakPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_both_mixed_peak_propagate_f32', 'float', [1, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_effectiveness_propagate`. */
    public static function crossflowCmaxMixedEffectivenessPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmax_mixed_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32`. */
    public static function crossflowCmaxMixedEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmax_mixed_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_ntu_propagate`. */
    public static function crossflowCmaxMixedNtuPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmax_mixed_ntu_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmax_mixed_ntu_propagate_f32`. */
    public static function crossflowCmaxMixedNtuPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmax_mixed_ntu_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_effectiveness_propagate`. */
    public static function crossflowCminMixedEffectivenessPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmin_mixed_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32`. */
    public static function crossflowCminMixedEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmin_mixed_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_ntu_propagate`. */
    public static function crossflowCminMixedNtuPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmin_mixed_ntu_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_cmin_mixed_ntu_propagate_f32`. */
    public static function crossflowCminMixedNtuPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_cmin_mixed_ntu_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness_propagate`. */
    public static function crossflowUnmixedEffectivenessPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_unmixed_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness_propagate_f32`. */
    public static function crossflowUnmixedEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_unmixed_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness_approx_propagate`. */
    public static function crossflowUnmixedEffectivenessApproxPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_unmixed_effectiveness_approx_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32`. */
    public static function crossflowUnmixedEffectivenessApproxPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_unmixed_effectiveness_approx_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_unmixed_ntu_propagate`. */
    public static function crossflowUnmixedNtuPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_unmixed_ntu_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_crossflow_unmixed_ntu_propagate_f32`. */
    public static function crossflowUnmixedNtuPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_crossflow_unmixed_ntu_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_effectiveness_propagate`. */
    public static function effectivenessPropagate(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_effectiveness_propagate', 'double', [2, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_effectiveness_propagate_f32`. */
    public static function effectivenessPropagateF32(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_effectiveness_propagate_f32', 'float', [2, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_log_mean_temperature_difference_propagate`. */
    public static function logMeanTemperatureDifferencePropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_log_mean_temperature_difference_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_log_mean_temperature_difference_propagate_f32`. */
    public static function logMeanTemperatureDifferencePropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_log_mean_temperature_difference_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_mean_temperature_difference_propagate`. */
    public static function meanTemperatureDifferencePropagate(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_mean_temperature_difference_propagate', 'double', [4, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_mean_temperature_difference_propagate_f32`. */
    public static function meanTemperatureDifferencePropagateF32(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_mean_temperature_difference_propagate_f32', 'float', [4, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_ntu_propagate`. */
    public static function ntuPropagate(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_ntu_propagate', 'double', [2, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_ntu_propagate_f32`. */
    public static function ntuPropagateF32(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_ntu_propagate_f32', 'float', [2, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_p_and_r_propagate`. */
    public static function pAndRPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_p_and_r_propagate', 'double', [4, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_p_and_r_propagate_f32`. */
    public static function pAndRPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_p_and_r_propagate_f32', 'float', [4, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_effectiveness_propagate`. */
    public static function parallelFlowEffectivenessPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_effectiveness_propagate_f32`. */
    public static function parallelFlowEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_lmtd_propagate`. */
    public static function parallelFlowLmtdPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_lmtd_propagate', 'double', [4, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_lmtd_propagate_f32`. */
    public static function parallelFlowLmtdPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_lmtd_propagate_f32', 'float', [4, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_ntu_propagate`. */
    public static function parallelFlowNtuPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_ntu_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_ntu_propagate_f32`. */
    public static function parallelFlowNtuPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_ntu_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_temperatures_at_propagate`. */
    public static function parallelFlowTemperaturesAtPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_temperatures_at_propagate', 'double', [6, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_parallel_flow_temperatures_at_propagate_f32`. */
    public static function parallelFlowTemperaturesAtPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_parallel_flow_temperatures_at_propagate_f32', 'float', [6, 2], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_phase_change_effectiveness_propagate`. */
    public static function phaseChangeEffectivenessPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_phase_change_effectiveness_propagate', 'double', [1, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_phase_change_effectiveness_propagate_f32`. */
    public static function phaseChangeEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_phase_change_effectiveness_propagate_f32', 'float', [1, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_phase_change_ntu_propagate`. */
    public static function phaseChangeNtuPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_phase_change_ntu_propagate', 'double', [1, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_phase_change_ntu_propagate_f32`. */
    public static function phaseChangeNtuPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_phase_change_ntu_propagate_f32', 'float', [1, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_rate_propagate`. */
    public static function ratePropagate(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_rate_propagate', 'double', [5, 3], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_rate_propagate_f32`. */
    public static function ratePropagateF32(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_rate_propagate_f32', 'float', [5, 3], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_series_counterflow_effectiveness_propagate`. */
    public static function seriesCounterflowEffectivenessPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_counterflow_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_series_counterflow_effectiveness_propagate_f32`. */
    public static function seriesCounterflowEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_counterflow_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_series_counterflow_unit_effectiveness_propagate`. */
    public static function seriesCounterflowUnitEffectivenessPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_counterflow_unit_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_series_counterflow_unit_effectiveness_propagate_f32`. */
    public static function seriesCounterflowUnitEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_counterflow_unit_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_series_parallel_effectiveness_propagate`. */
    public static function seriesParallelEffectivenessPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_parallel_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_series_parallel_effectiveness_propagate_f32`. */
    public static function seriesParallelEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_parallel_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_series_parallel_unit_effectiveness_propagate`. */
    public static function seriesParallelUnitEffectivenessPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_parallel_unit_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_series_parallel_unit_effectiveness_propagate_f32`. */
    public static function seriesParallelUnitEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_series_parallel_unit_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_f_correction_factor_propagate`. */
    public static function shellFCorrectionFactorPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_f_correction_factor_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_f_correction_factor_propagate_f32`. */
    public static function shellFCorrectionFactorPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_f_correction_factor_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_f_ntu1_propagate`. */
    public static function shellFNtu1Propagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_f_ntu1_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_f_ntu1_propagate_f32`. */
    public static function shellFNtu1PropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_f_ntu1_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_f_p_propagate`. */
    public static function shellFPPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_f_p_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_f_p_propagate_f32`. */
    public static function shellFPPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_f_p_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j2_correction_factor_propagate`. */
    public static function shellJ2CorrectionFactorPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j2_correction_factor_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j2_correction_factor_propagate_f32`. */
    public static function shellJ2CorrectionFactorPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j2_correction_factor_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j2_ntu1_propagate`. */
    public static function shellJ2Ntu1Propagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j2_ntu1_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j2_ntu1_propagate_f32`. */
    public static function shellJ2Ntu1PropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j2_ntu1_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j2_p_propagate`. */
    public static function shellJ2PPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j2_p_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j2_p_propagate_f32`. */
    public static function shellJ2PPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j2_p_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j_correction_factor_propagate`. */
    public static function shellJCorrectionFactorPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j_correction_factor_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j_correction_factor_propagate_f32`. */
    public static function shellJCorrectionFactorPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j_correction_factor_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j_ntu1_propagate`. */
    public static function shellJNtu1Propagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j_ntu1_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j_ntu1_propagate_f32`. */
    public static function shellJNtu1PropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j_ntu1_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j_p_propagate`. */
    public static function shellJPPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j_p_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_j_p_propagate_f32`. */
    public static function shellJPPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_j_p_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_tube_correction_factor_propagate`. */
    public static function shellTubeCorrectionFactorPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_correction_factor_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_tube_correction_factor_propagate_f32`. */
    public static function shellTubeCorrectionFactorPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_correction_factor_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_tube_effectiveness_propagate`. */
    public static function shellTubeEffectivenessPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_effectiveness_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_tube_effectiveness_propagate_f32`. */
    public static function shellTubeEffectivenessPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_effectiveness_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_tube_max_p_propagate`. */
    public static function shellTubeMaxPPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_max_p_propagate', 'double', [1, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_tube_max_p_propagate_f32`. */
    public static function shellTubeMaxPPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_max_p_propagate_f32', 'float', [1, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_tube_ntu_propagate`. */
    public static function shellTubeNtuPropagate(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_ntu_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_tube_ntu_propagate_f32`. */
    public static function shellTubeNtuPropagateF32(array $value, array $stdDev, ?array $corr, int $count): Propagation
    {
        return Library::propagate('rm_hx_shell_tube_ntu_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], [$count]);
    }

    /** Call `rm_hx_shell_x_correction_factor_propagate`. */
    public static function shellXCorrectionFactorPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_x_correction_factor_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_x_correction_factor_propagate_f32`. */
    public static function shellXCorrectionFactorPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_x_correction_factor_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_x_ntu1_propagate`. */
    public static function shellXNtu1Propagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_x_ntu1_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_x_ntu1_propagate_f32`. */
    public static function shellXNtu1PropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_x_ntu1_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_x_p_propagate`. */
    public static function shellXPPropagate(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_x_p_propagate', 'double', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_shell_x_p_propagate_f32`. */
    public static function shellXPPropagateF32(array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_shell_x_p_propagate_f32', 'float', [2, 1], [], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_size_ua_propagate`. */
    public static function sizeUaPropagate(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_size_ua_propagate', 'double', [5, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_size_ua_propagate_f32`. */
    public static function sizeUaPropagateF32(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_size_ua_propagate_f32', 'float', [5, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_ua_from_temperatures_propagate`. */
    public static function uaFromTemperaturesPropagate(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_ua_from_temperatures_propagate', 'double', [5, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_hx_ua_from_temperatures_propagate_f32`. */
    public static function uaFromTemperaturesPropagateF32(Arrangement $arrangement, int $shellPasses, array $value, array $stdDev, ?array $corr): Propagation
    {
        return Library::propagate('rm_hx_ua_from_temperatures_propagate_f32', 'float', [5, 1], [$arrangement->value, $shellPasses], [$value, $stdDev, $corr], []);
    }

    /** Call `rm_ht_hx_correction_factor_u`. */
    public static function correctionFactorU(Arrangement $arrangement, int $shellPasses, Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_correction_factor_u', 'rm_measured_out', 1, [$arrangement->value, $shellPasses, Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_correction_factor_f32_u`. */
    public static function correctionFactorF32U(Arrangement $arrangement, int $shellPasses, Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_correction_factor_f32_u', 'rm_measured_out_f32', 1, [$arrangement->value, $shellPasses, Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_counterflow_effectiveness_u`. */
    public static function counterflowEffectivenessU(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_counterflow_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_counterflow_effectiveness_f32_u`. */
    public static function counterflowEffectivenessF32U(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_counterflow_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_counterflow_lmtd_u`. */
    public static function counterflowLmtdU(Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_counterflow_lmtd_u', 'rm_measured_out', 1, [Library::measured($tHotIn, 'rm_measured'), Library::measured($tHotOut, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($tColdOut, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_counterflow_lmtd_f32_u`. */
    public static function counterflowLmtdF32U(Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_counterflow_lmtd_f32_u', 'rm_measured_out_f32', 1, [Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tHotOut, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($tColdOut, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_counterflow_ntu_u`. */
    public static function counterflowNtuU(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_counterflow_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_counterflow_ntu_f32_u`. */
    public static function counterflowNtuF32U(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_counterflow_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_counterflow_temperatures_at_u`. */
    public static function counterflowTemperaturesAtU(Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $ua, Measured $z): array
    {
        return Library::measured_out('rm_ht_hx_counterflow_temperatures_at_u', 'rm_measured_out', 2, [Library::measured($tHotIn, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($cHot, 'rm_measured'), Library::measured($cCold, 'rm_measured'), Library::measured($ua, 'rm_measured'), Library::measured($z, 'rm_measured')]);
    }

    /** Call `rm_ht_hx_counterflow_temperatures_at_f32_u`. */
    public static function counterflowTemperaturesAtF32U(Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $ua, Measured $z): array
    {
        return Library::measured_out('rm_ht_hx_counterflow_temperatures_at_f32_u', 'rm_measured_out_f32', 2, [Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($cHot, 'rm_measured_f32'), Library::measured($cCold, 'rm_measured_f32'), Library::measured($ua, 'rm_measured_f32'), Library::measured($z, 'rm_measured_f32')]);
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_correction_factor_u`. */
    public static function crossflowBothMixedCorrectionFactorU(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_both_mixed_correction_factor_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u`. */
    public static function crossflowBothMixedCorrectionFactorF32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_effectiveness_u`. */
    public static function crossflowBothMixedEffectivenessU(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_both_mixed_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u`. */
    public static function crossflowBothMixedEffectivenessF32U(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_ntu_u`. */
    public static function crossflowBothMixedNtuU(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_both_mixed_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_ntu_f32_u`. */
    public static function crossflowBothMixedNtuF32U(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_both_mixed_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_peak_u`. */
    public static function crossflowBothMixedPeakU(Measured $cr): PeakU
    {
        return new PeakU(...Library::measured_struct('rm_ht_hx_crossflow_both_mixed_peak_u', 'rm_hx_peak_u', ['ntu', 'effectiveness'], [Library::measured($cr, 'rm_measured')]));
    }

    /** Call `rm_ht_hx_crossflow_both_mixed_peak_f32_u`. */
    public static function crossflowBothMixedPeakF32U(Measured $cr): PeakU
    {
        return new PeakU(...Library::measured_struct('rm_ht_hx_crossflow_both_mixed_peak_f32_u', 'rm_hx_peak_u_f32', ['ntu', 'effectiveness'], [Library::measured($cr, 'rm_measured_f32')]));
    }

    /** Call `rm_ht_hx_crossflow_cmax_mixed_effectiveness_u`. */
    public static function crossflowCmaxMixedEffectivenessU(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmax_mixed_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u`. */
    public static function crossflowCmaxMixedEffectivenessF32U(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_cmax_mixed_ntu_u`. */
    public static function crossflowCmaxMixedNtuU(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmax_mixed_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u`. */
    public static function crossflowCmaxMixedNtuF32U(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_cmin_mixed_effectiveness_u`. */
    public static function crossflowCminMixedEffectivenessU(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmin_mixed_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u`. */
    public static function crossflowCminMixedEffectivenessF32U(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_cmin_mixed_ntu_u`. */
    public static function crossflowCminMixedNtuU(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmin_mixed_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u`. */
    public static function crossflowCminMixedNtuF32U(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_unmixed_effectiveness_u`. */
    public static function crossflowUnmixedEffectivenessU(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_unmixed_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_unmixed_effectiveness_f32_u`. */
    public static function crossflowUnmixedEffectivenessF32U(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_unmixed_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_unmixed_effectiveness_approx_u`. */
    public static function crossflowUnmixedEffectivenessApproxU(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_unmixed_effectiveness_approx_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u`. */
    public static function crossflowUnmixedEffectivenessApproxF32U(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_crossflow_unmixed_ntu_u`. */
    public static function crossflowUnmixedNtuU(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_unmixed_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_crossflow_unmixed_ntu_f32_u`. */
    public static function crossflowUnmixedNtuF32U(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_crossflow_unmixed_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_effectiveness_u`. */
    public static function effectivenessU(Arrangement $arrangement, int $shellPasses, Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_effectiveness_u', 'rm_measured_out', 1, [$arrangement->value, $shellPasses, Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_effectiveness_f32_u`. */
    public static function effectivenessF32U(Arrangement $arrangement, int $shellPasses, Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_effectiveness_f32_u', 'rm_measured_out_f32', 1, [$arrangement->value, $shellPasses, Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_log_mean_temperature_difference_u`. */
    public static function logMeanTemperatureDifferenceU(Measured $dtA, Measured $dtB): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_log_mean_temperature_difference_u', 'rm_measured_out', 1, [Library::measured($dtA, 'rm_measured'), Library::measured($dtB, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_log_mean_temperature_difference_f32_u`. */
    public static function logMeanTemperatureDifferenceF32U(Measured $dtA, Measured $dtB): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_log_mean_temperature_difference_f32_u', 'rm_measured_out_f32', 1, [Library::measured($dtA, 'rm_measured_f32'), Library::measured($dtB, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_mean_temperature_difference_u`. */
    public static function meanTemperatureDifferenceU(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_mean_temperature_difference_u', 'rm_measured_out', 1, [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured'), Library::measured($tHotOut, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($tColdOut, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_mean_temperature_difference_f32_u`. */
    public static function meanTemperatureDifferenceF32U(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_mean_temperature_difference_f32_u', 'rm_measured_out_f32', 1, [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tHotOut, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($tColdOut, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_ntu_u`. */
    public static function ntuU(Arrangement $arrangement, int $shellPasses, Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_ntu_u', 'rm_measured_out', 1, [$arrangement->value, $shellPasses, Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_ntu_f32_u`. */
    public static function ntuF32U(Arrangement $arrangement, int $shellPasses, Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_ntu_f32_u', 'rm_measured_out_f32', 1, [$arrangement->value, $shellPasses, Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_p_and_r_u`. */
    public static function pAndRU(Measured $tIn, Measured $tOut, Measured $tOtherIn, Measured $tOtherOut): array
    {
        return Library::measured_out('rm_ht_hx_p_and_r_u', 'rm_measured_out', 2, [Library::measured($tIn, 'rm_measured'), Library::measured($tOut, 'rm_measured'), Library::measured($tOtherIn, 'rm_measured'), Library::measured($tOtherOut, 'rm_measured')]);
    }

    /** Call `rm_ht_hx_p_and_r_f32_u`. */
    public static function pAndRF32U(Measured $tIn, Measured $tOut, Measured $tOtherIn, Measured $tOtherOut): array
    {
        return Library::measured_out('rm_ht_hx_p_and_r_f32_u', 'rm_measured_out_f32', 2, [Library::measured($tIn, 'rm_measured_f32'), Library::measured($tOut, 'rm_measured_f32'), Library::measured($tOtherIn, 'rm_measured_f32'), Library::measured($tOtherOut, 'rm_measured_f32')]);
    }

    /** Call `rm_ht_hx_parallel_flow_effectiveness_u`. */
    public static function parallelFlowEffectivenessU(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_parallel_flow_effectiveness_f32_u`. */
    public static function parallelFlowEffectivenessF32U(Measured $ntu, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_parallel_flow_lmtd_u`. */
    public static function parallelFlowLmtdU(Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_lmtd_u', 'rm_measured_out', 1, [Library::measured($tHotIn, 'rm_measured'), Library::measured($tHotOut, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($tColdOut, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_parallel_flow_lmtd_f32_u`. */
    public static function parallelFlowLmtdF32U(Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_lmtd_f32_u', 'rm_measured_out_f32', 1, [Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tHotOut, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($tColdOut, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_parallel_flow_ntu_u`. */
    public static function parallelFlowNtuU(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_parallel_flow_ntu_f32_u`. */
    public static function parallelFlowNtuF32U(Measured $effectiveness, Measured $cr): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_parallel_flow_temperatures_at_u`. */
    public static function parallelFlowTemperaturesAtU(Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $ua, Measured $z): array
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_temperatures_at_u', 'rm_measured_out', 2, [Library::measured($tHotIn, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($cHot, 'rm_measured'), Library::measured($cCold, 'rm_measured'), Library::measured($ua, 'rm_measured'), Library::measured($z, 'rm_measured')]);
    }

    /** Call `rm_ht_hx_parallel_flow_temperatures_at_f32_u`. */
    public static function parallelFlowTemperaturesAtF32U(Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $ua, Measured $z): array
    {
        return Library::measured_out('rm_ht_hx_parallel_flow_temperatures_at_f32_u', 'rm_measured_out_f32', 2, [Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($cHot, 'rm_measured_f32'), Library::measured($cCold, 'rm_measured_f32'), Library::measured($ua, 'rm_measured_f32'), Library::measured($z, 'rm_measured_f32')]);
    }

    /** Call `rm_ht_hx_phase_change_effectiveness_u`. */
    public static function phaseChangeEffectivenessU(Measured $ntu): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_phase_change_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_phase_change_effectiveness_f32_u`. */
    public static function phaseChangeEffectivenessF32U(Measured $ntu): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_phase_change_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_phase_change_ntu_u`. */
    public static function phaseChangeNtuU(Measured $effectiveness): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_phase_change_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_phase_change_ntu_f32_u`. */
    public static function phaseChangeNtuF32U(Measured $effectiveness): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_phase_change_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_rate_u`. */
    public static function rateU(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $ua): RatingU
    {
        return new RatingU(...Library::measured_struct('rm_ht_hx_rate_u', 'rm_hx_rating_u', ['duty', 't_hot_out', 't_cold_out'], [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($cHot, 'rm_measured'), Library::measured($cCold, 'rm_measured'), Library::measured($ua, 'rm_measured')]));
    }

    /** Call `rm_ht_hx_rate_f32_u`. */
    public static function rateF32U(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $ua): RatingU
    {
        return new RatingU(...Library::measured_struct('rm_ht_hx_rate_f32_u', 'rm_hx_rating_u_f32', ['duty', 't_hot_out', 't_cold_out'], [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($cHot, 'rm_measured_f32'), Library::measured($cCold, 'rm_measured_f32'), Library::measured($ua, 'rm_measured_f32')]));
    }

    /** Call `rm_ht_hx_series_counterflow_effectiveness_u`. */
    public static function seriesCounterflowEffectivenessU(Measured $unitEffectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_counterflow_effectiveness_u', 'rm_measured_out', 1, [Library::measured($unitEffectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured'), $units])[0];
    }

    /** Call `rm_ht_hx_series_counterflow_effectiveness_f32_u`. */
    public static function seriesCounterflowEffectivenessF32U(Measured $unitEffectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_counterflow_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($unitEffectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32'), $units])[0];
    }

    /** Call `rm_ht_hx_series_counterflow_unit_effectiveness_u`. */
    public static function seriesCounterflowUnitEffectivenessU(Measured $effectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_counterflow_unit_effectiveness_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured'), $units])[0];
    }

    /** Call `rm_ht_hx_series_counterflow_unit_effectiveness_f32_u`. */
    public static function seriesCounterflowUnitEffectivenessF32U(Measured $effectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_counterflow_unit_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32'), $units])[0];
    }

    /** Call `rm_ht_hx_series_parallel_effectiveness_u`. */
    public static function seriesParallelEffectivenessU(Measured $unitEffectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_parallel_effectiveness_u', 'rm_measured_out', 1, [Library::measured($unitEffectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured'), $units])[0];
    }

    /** Call `rm_ht_hx_series_parallel_effectiveness_f32_u`. */
    public static function seriesParallelEffectivenessF32U(Measured $unitEffectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_parallel_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($unitEffectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32'), $units])[0];
    }

    /** Call `rm_ht_hx_series_parallel_unit_effectiveness_u`. */
    public static function seriesParallelUnitEffectivenessU(Measured $effectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_parallel_unit_effectiveness_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured'), $units])[0];
    }

    /** Call `rm_ht_hx_series_parallel_unit_effectiveness_f32_u`. */
    public static function seriesParallelUnitEffectivenessF32U(Measured $effectiveness, Measured $cr, int $units): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_series_parallel_unit_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32'), $units])[0];
    }

    /** Call `rm_ht_hx_shell_f_correction_factor_u`. */
    public static function shellFCorrectionFactorU(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_f_correction_factor_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_f_correction_factor_f32_u`. */
    public static function shellFCorrectionFactorF32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_f_correction_factor_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_f_ntu1_u`. */
    public static function shellFNtu1U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_f_ntu1_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_f_ntu1_f32_u`. */
    public static function shellFNtu1F32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_f_ntu1_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_f_p_u`. */
    public static function shellFPU(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_f_p_u', 'rm_measured_out', 1, [Library::measured($ntu1, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_f_p_f32_u`. */
    public static function shellFPF32U(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_f_p_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu1, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_j2_correction_factor_u`. */
    public static function shellJ2CorrectionFactorU(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j2_correction_factor_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_j2_correction_factor_f32_u`. */
    public static function shellJ2CorrectionFactorF32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j2_correction_factor_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_j2_ntu1_u`. */
    public static function shellJ2Ntu1U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j2_ntu1_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_j2_ntu1_f32_u`. */
    public static function shellJ2Ntu1F32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j2_ntu1_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_j2_p_u`. */
    public static function shellJ2PU(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j2_p_u', 'rm_measured_out', 1, [Library::measured($ntu1, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_j2_p_f32_u`. */
    public static function shellJ2PF32U(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j2_p_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu1, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_j_correction_factor_u`. */
    public static function shellJCorrectionFactorU(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j_correction_factor_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_j_correction_factor_f32_u`. */
    public static function shellJCorrectionFactorF32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j_correction_factor_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_j_ntu1_u`. */
    public static function shellJNtu1U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j_ntu1_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_j_ntu1_f32_u`. */
    public static function shellJNtu1F32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j_ntu1_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_j_p_u`. */
    public static function shellJPU(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j_p_u', 'rm_measured_out', 1, [Library::measured($ntu1, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_j_p_f32_u`. */
    public static function shellJPF32U(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_j_p_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu1, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_tube_correction_factor_u`. */
    public static function shellTubeCorrectionFactorU(Measured $p, Measured $r, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_correction_factor_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_tube_correction_factor_f32_u`. */
    public static function shellTubeCorrectionFactorF32U(Measured $p, Measured $r, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_correction_factor_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_tube_effectiveness_u`. */
    public static function shellTubeEffectivenessU(Measured $ntu, Measured $cr, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_effectiveness_u', 'rm_measured_out', 1, [Library::measured($ntu, 'rm_measured'), Library::measured($cr, 'rm_measured'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_tube_effectiveness_f32_u`. */
    public static function shellTubeEffectivenessF32U(Measured $ntu, Measured $cr, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_effectiveness_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_tube_max_p_u`. */
    public static function shellTubeMaxPU(Measured $r, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_max_p_u', 'rm_measured_out', 1, [Library::measured($r, 'rm_measured'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_tube_max_p_f32_u`. */
    public static function shellTubeMaxPF32U(Measured $r, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_max_p_f32_u', 'rm_measured_out_f32', 1, [Library::measured($r, 'rm_measured_f32'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_tube_ntu_u`. */
    public static function shellTubeNtuU(Measured $effectiveness, Measured $cr, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_ntu_u', 'rm_measured_out', 1, [Library::measured($effectiveness, 'rm_measured'), Library::measured($cr, 'rm_measured'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_tube_ntu_f32_u`. */
    public static function shellTubeNtuF32U(Measured $effectiveness, Measured $cr, int $shellPasses): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_tube_ntu_f32_u', 'rm_measured_out_f32', 1, [Library::measured($effectiveness, 'rm_measured_f32'), Library::measured($cr, 'rm_measured_f32'), $shellPasses])[0];
    }

    /** Call `rm_ht_hx_shell_x_correction_factor_u`. */
    public static function shellXCorrectionFactorU(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_x_correction_factor_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_x_correction_factor_f32_u`. */
    public static function shellXCorrectionFactorF32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_x_correction_factor_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_x_ntu1_u`. */
    public static function shellXNtu1U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_x_ntu1_u', 'rm_measured_out', 1, [Library::measured($p, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_x_ntu1_f32_u`. */
    public static function shellXNtu1F32U(Measured $p, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_x_ntu1_f32_u', 'rm_measured_out_f32', 1, [Library::measured($p, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_shell_x_p_u`. */
    public static function shellXPU(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_x_p_u', 'rm_measured_out', 1, [Library::measured($ntu1, 'rm_measured'), Library::measured($r, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_shell_x_p_f32_u`. */
    public static function shellXPF32U(Measured $ntu1, Measured $r): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_shell_x_p_f32_u', 'rm_measured_out_f32', 1, [Library::measured($ntu1, 'rm_measured_f32'), Library::measured($r, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_size_ua_u`. */
    public static function sizeUaU(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $duty): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_size_ua_u', 'rm_measured_out', 1, [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($cHot, 'rm_measured'), Library::measured($cCold, 'rm_measured'), Library::measured($duty, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_size_ua_f32_u`. */
    public static function sizeUaF32U(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tColdIn, Measured $cHot, Measured $cCold, Measured $duty): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_size_ua_f32_u', 'rm_measured_out_f32', 1, [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($cHot, 'rm_measured_f32'), Library::measured($cCold, 'rm_measured_f32'), Library::measured($duty, 'rm_measured_f32')])[0];
    }

    /** Call `rm_ht_hx_ua_from_temperatures_u`. */
    public static function uaFromTemperaturesU(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut, Measured $duty): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_ua_from_temperatures_u', 'rm_measured_out', 1, [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured'), Library::measured($tHotOut, 'rm_measured'), Library::measured($tColdIn, 'rm_measured'), Library::measured($tColdOut, 'rm_measured'), Library::measured($duty, 'rm_measured')])[0];
    }

    /** Call `rm_ht_hx_ua_from_temperatures_f32_u`. */
    public static function uaFromTemperaturesF32U(Arrangement $arrangement, int $shellPasses, Measured $tHotIn, Measured $tHotOut, Measured $tColdIn, Measured $tColdOut, Measured $duty): UncertainResult
    {
        return Library::measured_out('rm_ht_hx_ua_from_temperatures_f32_u', 'rm_measured_out_f32', 1, [$arrangement->value, $shellPasses, Library::measured($tHotIn, 'rm_measured_f32'), Library::measured($tHotOut, 'rm_measured_f32'), Library::measured($tColdIn, 'rm_measured_f32'), Library::measured($tColdOut, 'rm_measured_f32'), Library::measured($duty, 'rm_measured_f32')])[0];
    }
}
