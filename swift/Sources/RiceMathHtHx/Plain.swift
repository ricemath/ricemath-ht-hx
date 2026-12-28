// DO NOT EDIT. Written by python3 tools/gen_swift.py from the C headers.

import CRiceMathHtHx

/// Counterflow effectiveness (dimensionless).
public func counterflowEffectiveness(ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_effectiveness(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func counterflowEffectiveness(ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_effectiveness_f32(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Parallel-flow effectiveness (dimensionless).
public func parallelFlowEffectiveness(ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_effectiveness(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func parallelFlowEffectiveness(ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_effectiveness_f32(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Phase-change effectiveness (dimensionless).
public func phaseChangeEffectiveness(ntu: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_phase_change_effectiveness(ntu, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func phaseChangeEffectiveness(ntu: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_phase_change_effectiveness_f32(ntu, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Counterflow NTU (dimensionless).
public func counterflowNtu(effectiveness: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_ntu(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func counterflowNtu(effectiveness: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_ntu_f32(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Parallel-flow NTU (dimensionless).
public func parallelFlowNtu(effectiveness: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_ntu(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func parallelFlowNtu(effectiveness: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_ntu_f32(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Phase-change NTU (dimensionless).
public func phaseChangeNtu(effectiveness: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_phase_change_ntu(effectiveness, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func phaseChangeNtu(effectiveness: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_phase_change_ntu_f32(effectiveness, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Log mean temperature difference in the input temperature unit.
public func logMeanTemperatureDifference(dtA: Double, dtB: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_log_mean_temperature_difference(dtA, dtB, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func logMeanTemperatureDifference(dtA: Float, dtB: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_log_mean_temperature_difference_f32(dtA, dtB, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Counterflow LMTD in the input temperature unit.
public func counterflowLmtd(tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_lmtd(tHotIn, tHotOut, tColdIn, tColdOut, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func counterflowLmtd(tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_lmtd_f32(tHotIn, tHotOut, tColdIn, tColdOut, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Parallel-flow LMTD in the input temperature unit.
public func parallelFlowLmtd(tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_lmtd(tHotIn, tHotOut, tColdIn, tColdOut, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func parallelFlowLmtd(tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_lmtd_f32(tHotIn, tHotOut, tColdIn, tColdOut, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Crossflow unmixed effectiveness (dimensionless).
public func crossflowUnmixedEffectiveness(ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_unmixed_effectiveness(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowUnmixedEffectiveness(ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_unmixed_effectiveness_f32(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Crossflow cmax mixed effectiveness (dimensionless).
public func crossflowCmaxMixedEffectiveness(ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmax_mixed_effectiveness(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowCmaxMixedEffectiveness(ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmax_mixed_effectiveness_f32(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Crossflow cmin mixed effectiveness (dimensionless).
public func crossflowCminMixedEffectiveness(ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmin_mixed_effectiveness(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowCminMixedEffectiveness(ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmin_mixed_effectiveness_f32(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Crossflow both mixed effectiveness (dimensionless).
public func crossflowBothMixedEffectiveness(ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_effectiveness(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowBothMixedEffectiveness(ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_effectiveness_f32(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Crossflow cmax mixed ntu (dimensionless).
public func crossflowCmaxMixedNtu(effectiveness: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmax_mixed_ntu(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowCmaxMixedNtu(effectiveness: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmax_mixed_ntu_f32(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Crossflow cmin mixed ntu (dimensionless).
public func crossflowCminMixedNtu(effectiveness: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmin_mixed_ntu(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowCminMixedNtu(effectiveness: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_cmin_mixed_ntu_f32(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Crossflow unmixed ntu (dimensionless).
public func crossflowUnmixedNtu(effectiveness: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_unmixed_ntu(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowUnmixedNtu(effectiveness: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_unmixed_ntu_f32(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell tube effectiveness (dimensionless).
public func shellTubeEffectiveness(ntu: Double, cr: Double, shellPasses: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_effectiveness(ntu, cr, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellTubeEffectiveness(ntu: Float, cr: Float, shellPasses: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_effectiveness_f32(ntu, cr, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell tube ntu (dimensionless).
public func shellTubeNtu(effectiveness: Double, cr: Double, shellPasses: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_ntu(effectiveness, cr, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellTubeNtu(effectiveness: Float, cr: Float, shellPasses: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_ntu_f32(effectiveness, cr, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell tube correction factor (dimensionless).
public func shellTubeCorrectionFactor(p: Double, r: Double, shellPasses: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_correction_factor(p, r, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellTubeCorrectionFactor(p: Float, r: Float, shellPasses: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_correction_factor_f32(p, r, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell tube max p (dimensionless).
public func shellTubeMaxP(r: Double, shellPasses: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_max_p(r, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellTubeMaxP(r: Float, shellPasses: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_tube_max_p_f32(r, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Effectiveness by arrangement code (dimensionless).
public func effectiveness(arrangement: Arrangement, shellPasses: UInt32, ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_effectiveness(arrangement.rawValue, shellPasses, ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Duty in capacity-rate times temperature units; outlets in inlet temperature units.
public func rate(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, ua: Double) throws -> Rating {
    var out = rm_hx_rating()
    var detail = rm_hx_error_detail()
    let status = rm_hx_rate(arrangement.rawValue, shellPasses, tHotIn, tColdIn, cHot, cCold, ua, &out, &detail)
    try throwIfFailed(status, detail)
    return Rating(duty: (out.duty), tHotOut: (out.t_hot_out), tColdOut: (out.t_cold_out))
}

/// Effectiveness by arrangement code (dimensionless).
public func effectiveness(arrangement: Arrangement, shellPasses: UInt32, ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_effectiveness_f32(arrangement.rawValue, shellPasses, ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Duty in capacity-rate times temperature units; outlets in inlet temperature units.
public func rate(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, ua: Float) throws -> RatingFloat {
    var out = rm_hx_rating_f32()
    var detail = rm_hx_error_detail()
    let status = rm_hx_rate_f32(arrangement.rawValue, shellPasses, tHotIn, tColdIn, cHot, cCold, ua, &out, &detail)
    try throwIfFailed(status, detail)
    return RatingFloat(duty: (out.duty), tHotOut: (out.t_hot_out), tColdOut: (out.t_cold_out))
}

/// Crossflow both mixed correction factor (dimensionless).
public func crossflowBothMixedCorrectionFactor(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_correction_factor(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowBothMixedCorrectionFactor(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_correction_factor_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell f p (dimensionless).
public func shellFP(ntu1: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_f_p(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellFP(ntu1: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_f_p_f32(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell f ntu1 (dimensionless).
public func shellFNtu1(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_f_ntu1(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellFNtu1(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_f_ntu1_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell f correction factor (dimensionless).
public func shellFCorrectionFactor(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_f_correction_factor(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellFCorrectionFactor(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_f_correction_factor_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell j p (dimensionless).
public func shellJP(ntu1: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j_p(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellJP(ntu1: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j_p_f32(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell j ntu1 (dimensionless).
public func shellJNtu1(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j_ntu1(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellJNtu1(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j_ntu1_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell j correction factor (dimensionless).
public func shellJCorrectionFactor(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j_correction_factor(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellJCorrectionFactor(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j_correction_factor_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell x p (dimensionless).
public func shellXP(ntu1: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_x_p(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellXP(ntu1: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_x_p_f32(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell x ntu1 (dimensionless).
public func shellXNtu1(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_x_ntu1(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellXNtu1(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_x_ntu1_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell x correction factor (dimensionless).
public func shellXCorrectionFactor(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_x_correction_factor(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellXCorrectionFactor(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_x_correction_factor_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell j2 p (dimensionless).
public func shellJ2P(ntu1: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j2_p(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellJ2P(ntu1: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j2_p_f32(ntu1, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell j2 ntu1 (dimensionless).
public func shellJ2Ntu1(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j2_ntu1(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellJ2Ntu1(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j2_ntu1_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Shell j2 correction factor (dimensionless).
public func shellJ2CorrectionFactor(p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j2_correction_factor(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func shellJ2CorrectionFactor(p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_shell_j2_correction_factor_f32(p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// P and R of the temperatures; `out` holds two values, P then R (dimensionless).
public func pAndR(tIn: Double, tOut: Double, tOtherIn: Double, tOtherOut: Double) throws -> PAndR {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_hx_p_and_r(tIn, tOut, tOtherIn, tOtherOut, &out, &detail)
    try throwIfFailed(status, detail)
    return PAndR(p: out[0], r: out[1])
}

public func pAndR(tIn: Float, tOut: Float, tOtherIn: Float, tOtherOut: Float) throws -> PAndRFloat {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_hx_p_and_r_f32(tIn, tOut, tOtherIn, tOtherOut, &out, &detail)
    try throwIfFailed(status, detail)
    return PAndRFloat(p: out[0], r: out[1])
}

/// Mean temperature difference by arrangement code, in the input temperature unit.
public func meanTemperatureDifference(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_mean_temperature_difference(arrangement.rawValue, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Mean temperature difference by arrangement code, in the input temperature unit.
public func meanTemperatureDifference(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_mean_temperature_difference_f32(arrangement.rawValue, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// UA from the four temperatures and the duty, by arrangement code.
public func uaFromTemperatures(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Double, tHotOut: Double, tColdIn: Double, tColdOut: Double, duty: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_ua_from_temperatures(arrangement.rawValue, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// UA from the four temperatures and the duty, by arrangement code.
public func uaFromTemperatures(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Float, tHotOut: Float, tColdIn: Float, tColdOut: Float, duty: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_ua_from_temperatures_f32(arrangement.rawValue, shellPasses, tHotIn, tHotOut, tColdIn, tColdOut, duty, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Effectiveness of counterflow units in series (dimensionless).
public func seriesCounterflowEffectiveness(unitEffectiveness: Double, cr: Double, units: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_counterflow_effectiveness(unitEffectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func seriesCounterflowEffectiveness(unitEffectiveness: Float, cr: Float, units: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_counterflow_effectiveness_f32(unitEffectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Unit effectiveness of counterflow units in series (dimensionless).
public func seriesCounterflowUnitEffectiveness(effectiveness: Double, cr: Double, units: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_counterflow_unit_effectiveness(effectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func seriesCounterflowUnitEffectiveness(effectiveness: Float, cr: Float, units: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_counterflow_unit_effectiveness_f32(effectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Effectiveness of parallel-flow units in series (dimensionless).
public func seriesParallelEffectiveness(unitEffectiveness: Double, cr: Double, units: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_parallel_effectiveness(unitEffectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func seriesParallelEffectiveness(unitEffectiveness: Float, cr: Float, units: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_parallel_effectiveness_f32(unitEffectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Unit effectiveness of parallel-flow units in series (dimensionless).
public func seriesParallelUnitEffectiveness(effectiveness: Double, cr: Double, units: UInt32) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_parallel_unit_effectiveness(effectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func seriesParallelUnitEffectiveness(effectiveness: Float, cr: Float, units: UInt32) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_series_parallel_unit_effectiveness_f32(effectiveness, cr, units, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Counterflow temperatures at position z; `out` holds two values, hot then cold.
public func counterflowTemperaturesAt(tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, ua: Double, z: Double) throws -> Temperatures {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_temperatures_at(tHotIn, tColdIn, cHot, cCold, ua, z, &out, &detail)
    try throwIfFailed(status, detail)
    return Temperatures(tHot: out[0], tCold: out[1])
}

public func counterflowTemperaturesAt(tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, ua: Float, z: Float) throws -> TemperaturesFloat {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_hx_counterflow_temperatures_at_f32(tHotIn, tColdIn, cHot, cCold, ua, z, &out, &detail)
    try throwIfFailed(status, detail)
    return TemperaturesFloat(tHot: out[0], tCold: out[1])
}

/// Parallel-flow temperatures at position z; `out` holds two values, hot then cold.
public func parallelFlowTemperaturesAt(tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, ua: Double, z: Double) throws -> Temperatures {
    var out = [Double](repeating: 0, count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_temperatures_at(tHotIn, tColdIn, cHot, cCold, ua, z, &out, &detail)
    try throwIfFailed(status, detail)
    return Temperatures(tHot: out[0], tCold: out[1])
}

public func parallelFlowTemperaturesAt(tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, ua: Float, z: Float) throws -> TemperaturesFloat {
    var out = [Float](repeating: 0, count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_hx_parallel_flow_temperatures_at_f32(tHotIn, tColdIn, cHot, cCold, ua, z, &out, &detail)
    try throwIfFailed(status, detail)
    return TemperaturesFloat(tHot: out[0], tCold: out[1])
}

/// NTU by arrangement code (dimensionless).
public func ntu(arrangement: Arrangement, shellPasses: UInt32, effectiveness: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_ntu(arrangement.rawValue, shellPasses, effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// NTU by arrangement code (dimensionless).
public func ntu(arrangement: Arrangement, shellPasses: UInt32, effectiveness: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_ntu_f32(arrangement.rawValue, shellPasses, effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// UA that gives the duty, by arrangement code, in capacity-rate units.
public func sizeUa(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Double, tColdIn: Double, cHot: Double, cCold: Double, duty: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_size_ua(arrangement.rawValue, shellPasses, tHotIn, tColdIn, cHot, cCold, duty, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// UA that gives the duty, by arrangement code, in capacity-rate units.
public func sizeUa(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Float, tColdIn: Float, cHot: Float, cCold: Float, duty: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_size_ua_f32(arrangement.rawValue, shellPasses, tHotIn, tColdIn, cHot, cCold, duty, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Both-mixed peak NTU and effectiveness (dimensionless).
public func crossflowBothMixedPeak(cr: Double) throws -> Peak {
    var out = rm_hx_peak()
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_peak(cr, &out, &detail)
    try throwIfFailed(status, detail)
    return Peak(ntu: (out.ntu), effectiveness: (out.effectiveness))
}

public func crossflowBothMixedPeak(cr: Float) throws -> PeakFloat {
    var out = rm_hx_peak_f32()
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_peak_f32(cr, &out, &detail)
    try throwIfFailed(status, detail)
    return PeakFloat(ntu: (out.ntu), effectiveness: (out.effectiveness))
}

/// Both-mixed rising-branch NTU (dimensionless).
public func crossflowBothMixedNtu(effectiveness: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_ntu(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowBothMixedNtu(effectiveness: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_both_mixed_ntu_f32(effectiveness, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Approximate unmixed effectiveness (dimensionless).
public func crossflowUnmixedEffectivenessApprox(ntu: Double, cr: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_unmixed_effectiveness_approx(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

public func crossflowUnmixedEffectivenessApprox(ntu: Float, cr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_crossflow_unmixed_effectiveness_approx_f32(ntu, cr, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Correction factor by arrangement (dimensionless).
public func correctionFactor(arrangement: Arrangement, shellPasses: UInt32, p: Double, r: Double) throws -> Double {
    var out: Double = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_correction_factor(arrangement.rawValue, shellPasses, p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}

/// Correction factor by arrangement (dimensionless).
public func correctionFactor(arrangement: Arrangement, shellPasses: UInt32, p: Float, r: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_hx_error_detail()
    let status = rm_hx_correction_factor_f32(arrangement.rawValue, shellPasses, p, r, &out, &detail)
    try throwIfFailed(status, detail)
    return out
}
