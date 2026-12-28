// DO NOT EDIT. Written by python3 tools/gen_swift.py from the C headers.

import CRiceMathHtHx

public func correctionFactor(arrangement: Arrangement, shellPasses: UInt32, p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_correction_factor_u(arrangement.rawValue, shellPasses, p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func correctionFactor(arrangement: Arrangement, shellPasses: UInt32, p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_correction_factor_f32_u(arrangement.rawValue, shellPasses, p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func counterflowEffectiveness(ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_effectiveness_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func counterflowEffectiveness(ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_effectiveness_f32_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func counterflowLmtd(tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_lmtd_u(tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func counterflowLmtd(tHotIn: MeasuredFloat, tHotOut: MeasuredFloat, tColdIn: MeasuredFloat, tColdOut: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_lmtd_f32_u(tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func counterflowNtu(effectiveness: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_ntu_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func counterflowNtu(effectiveness: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_ntu_f32_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func counterflowTemperaturesAt(tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, ua: Measured, z: Measured) throws -> TemperaturesMeasured {
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_temperatures_at_u(tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, ua.raw, z.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return TemperaturesMeasured(tHot: MeasuredResult(out[0]), tCold: MeasuredResult(out[1]))
}

public func counterflowTemperaturesAt(tHotIn: MeasuredFloat, tColdIn: MeasuredFloat, cHot: MeasuredFloat, cCold: MeasuredFloat, ua: MeasuredFloat, z: MeasuredFloat) throws -> TemperaturesMeasuredFloat {
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_counterflow_temperatures_at_f32_u(tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, ua.raw, z.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return TemperaturesMeasuredFloat(tHot: MeasuredResultFloat(out[0]), tCold: MeasuredResultFloat(out[1]))
}

public func crossflowBothMixedCorrectionFactor(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_correction_factor_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowBothMixedCorrectionFactor(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_correction_factor_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowBothMixedEffectiveness(ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_effectiveness_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowBothMixedEffectiveness(ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_effectiveness_f32_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowBothMixedNtu(effectiveness: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_ntu_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowBothMixedNtu(effectiveness: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_ntu_f32_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowBothMixedPeak(cr: Measured) throws -> PeakMeasured {
    var out = rm_hx_peak_u()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_peak_u(cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return PeakMeasured(ntu: MeasuredResult(out.ntu), effectiveness: MeasuredResult(out.effectiveness))
}

public func crossflowBothMixedPeak(cr: MeasuredFloat) throws -> PeakMeasuredFloat {
    var out = rm_hx_peak_u_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_both_mixed_peak_f32_u(cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return PeakMeasuredFloat(ntu: MeasuredResultFloat(out.ntu), effectiveness: MeasuredResultFloat(out.effectiveness))
}

public func crossflowCmaxMixedEffectiveness(ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmax_mixed_effectiveness_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowCmaxMixedEffectiveness(ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmax_mixed_effectiveness_f32_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowCmaxMixedNtu(effectiveness: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmax_mixed_ntu_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowCmaxMixedNtu(effectiveness: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmax_mixed_ntu_f32_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowCminMixedEffectiveness(ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmin_mixed_effectiveness_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowCminMixedEffectiveness(ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmin_mixed_effectiveness_f32_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowCminMixedNtu(effectiveness: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmin_mixed_ntu_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowCminMixedNtu(effectiveness: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_cmin_mixed_ntu_f32_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowUnmixedEffectiveness(ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_unmixed_effectiveness_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowUnmixedEffectiveness(ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_unmixed_effectiveness_f32_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowUnmixedEffectivenessApprox(ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_unmixed_effectiveness_approx_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowUnmixedEffectivenessApprox(ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_unmixed_effectiveness_approx_f32_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func crossflowUnmixedNtu(effectiveness: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_unmixed_ntu_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func crossflowUnmixedNtu(effectiveness: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_crossflow_unmixed_ntu_f32_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func effectiveness(arrangement: Arrangement, shellPasses: UInt32, ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_effectiveness_u(arrangement.rawValue, shellPasses, ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func effectiveness(arrangement: Arrangement, shellPasses: UInt32, ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_effectiveness_f32_u(arrangement.rawValue, shellPasses, ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func logMeanTemperatureDifference(dtA: Measured, dtB: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_log_mean_temperature_difference_u(dtA.raw, dtB.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func logMeanTemperatureDifference(dtA: MeasuredFloat, dtB: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_log_mean_temperature_difference_f32_u(dtA.raw, dtB.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func meanTemperatureDifference(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_mean_temperature_difference_u(arrangement.rawValue, shellPasses, tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func meanTemperatureDifference(arrangement: Arrangement, shellPasses: UInt32, tHotIn: MeasuredFloat, tHotOut: MeasuredFloat, tColdIn: MeasuredFloat, tColdOut: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_mean_temperature_difference_f32_u(arrangement.rawValue, shellPasses, tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func ntu(arrangement: Arrangement, shellPasses: UInt32, effectiveness: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_ntu_u(arrangement.rawValue, shellPasses, effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func ntu(arrangement: Arrangement, shellPasses: UInt32, effectiveness: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_ntu_f32_u(arrangement.rawValue, shellPasses, effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func pAndR(tIn: Measured, tOut: Measured, tOtherIn: Measured, tOtherOut: Measured) throws -> PAndRMeasured {
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_p_and_r_u(tIn.raw, tOut.raw, tOtherIn.raw, tOtherOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return PAndRMeasured(p: MeasuredResult(out[0]), r: MeasuredResult(out[1]))
}

public func pAndR(tIn: MeasuredFloat, tOut: MeasuredFloat, tOtherIn: MeasuredFloat, tOtherOut: MeasuredFloat) throws -> PAndRMeasuredFloat {
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_p_and_r_f32_u(tIn.raw, tOut.raw, tOtherIn.raw, tOtherOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return PAndRMeasuredFloat(p: MeasuredResultFloat(out[0]), r: MeasuredResultFloat(out[1]))
}

public func parallelFlowEffectiveness(ntu: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_effectiveness_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func parallelFlowEffectiveness(ntu: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_effectiveness_f32_u(ntu.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func parallelFlowLmtd(tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_lmtd_u(tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func parallelFlowLmtd(tHotIn: MeasuredFloat, tHotOut: MeasuredFloat, tColdIn: MeasuredFloat, tColdOut: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_lmtd_f32_u(tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func parallelFlowNtu(effectiveness: Measured, cr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_ntu_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func parallelFlowNtu(effectiveness: MeasuredFloat, cr: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_ntu_f32_u(effectiveness.raw, cr.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func parallelFlowTemperaturesAt(tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, ua: Measured, z: Measured) throws -> TemperaturesMeasured {
    var out = [rm_measured_out](repeating: rm_measured_out(), count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_temperatures_at_u(tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, ua.raw, z.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return TemperaturesMeasured(tHot: MeasuredResult(out[0]), tCold: MeasuredResult(out[1]))
}

public func parallelFlowTemperaturesAt(tHotIn: MeasuredFloat, tColdIn: MeasuredFloat, cHot: MeasuredFloat, cCold: MeasuredFloat, ua: MeasuredFloat, z: MeasuredFloat) throws -> TemperaturesMeasuredFloat {
    var out = [rm_measured_out_f32](repeating: rm_measured_out_f32(), count: 2)
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_parallel_flow_temperatures_at_f32_u(tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, ua.raw, z.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return TemperaturesMeasuredFloat(tHot: MeasuredResultFloat(out[0]), tCold: MeasuredResultFloat(out[1]))
}

public func phaseChangeEffectiveness(ntu: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_phase_change_effectiveness_u(ntu.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func phaseChangeEffectiveness(ntu: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_phase_change_effectiveness_f32_u(ntu.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func phaseChangeNtu(effectiveness: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_phase_change_ntu_u(effectiveness.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func phaseChangeNtu(effectiveness: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_phase_change_ntu_f32_u(effectiveness.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func rate(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, ua: Measured) throws -> RatingMeasured {
    var out = rm_hx_rating_u()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_rate_u(arrangement.rawValue, shellPasses, tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, ua.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return RatingMeasured(duty: MeasuredResult(out.duty), tHotOut: MeasuredResult(out.t_hot_out), tColdOut: MeasuredResult(out.t_cold_out))
}

public func rate(arrangement: Arrangement, shellPasses: UInt32, tHotIn: MeasuredFloat, tColdIn: MeasuredFloat, cHot: MeasuredFloat, cCold: MeasuredFloat, ua: MeasuredFloat) throws -> RatingMeasuredFloat {
    var out = rm_hx_rating_u_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_rate_f32_u(arrangement.rawValue, shellPasses, tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, ua.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return RatingMeasuredFloat(duty: MeasuredResultFloat(out.duty), tHotOut: MeasuredResultFloat(out.t_hot_out), tColdOut: MeasuredResultFloat(out.t_cold_out))
}

public func seriesCounterflowEffectiveness(unitEffectiveness: Measured, cr: Measured, units: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_counterflow_effectiveness_u(unitEffectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func seriesCounterflowEffectiveness(unitEffectiveness: MeasuredFloat, cr: MeasuredFloat, units: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_counterflow_effectiveness_f32_u(unitEffectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func seriesCounterflowUnitEffectiveness(effectiveness: Measured, cr: Measured, units: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_counterflow_unit_effectiveness_u(effectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func seriesCounterflowUnitEffectiveness(effectiveness: MeasuredFloat, cr: MeasuredFloat, units: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_counterflow_unit_effectiveness_f32_u(effectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func seriesParallelEffectiveness(unitEffectiveness: Measured, cr: Measured, units: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_parallel_effectiveness_u(unitEffectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func seriesParallelEffectiveness(unitEffectiveness: MeasuredFloat, cr: MeasuredFloat, units: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_parallel_effectiveness_f32_u(unitEffectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func seriesParallelUnitEffectiveness(effectiveness: Measured, cr: Measured, units: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_parallel_unit_effectiveness_u(effectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func seriesParallelUnitEffectiveness(effectiveness: MeasuredFloat, cr: MeasuredFloat, units: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_series_parallel_unit_effectiveness_f32_u(effectiveness.raw, cr.raw, units, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellFCorrectionFactor(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_f_correction_factor_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellFCorrectionFactor(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_f_correction_factor_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellFNtu1(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_f_ntu1_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellFNtu1(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_f_ntu1_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellFP(ntu1: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_f_p_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellFP(ntu1: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_f_p_f32_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellJ2CorrectionFactor(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j2_correction_factor_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellJ2CorrectionFactor(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j2_correction_factor_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellJ2Ntu1(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j2_ntu1_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellJ2Ntu1(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j2_ntu1_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellJ2P(ntu1: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j2_p_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellJ2P(ntu1: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j2_p_f32_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellJCorrectionFactor(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j_correction_factor_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellJCorrectionFactor(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j_correction_factor_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellJNtu1(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j_ntu1_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellJNtu1(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j_ntu1_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellJP(ntu1: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j_p_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellJP(ntu1: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_j_p_f32_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellTubeCorrectionFactor(p: Measured, r: Measured, shellPasses: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_correction_factor_u(p.raw, r.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellTubeCorrectionFactor(p: MeasuredFloat, r: MeasuredFloat, shellPasses: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_correction_factor_f32_u(p.raw, r.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellTubeEffectiveness(ntu: Measured, cr: Measured, shellPasses: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_effectiveness_u(ntu.raw, cr.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellTubeEffectiveness(ntu: MeasuredFloat, cr: MeasuredFloat, shellPasses: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_effectiveness_f32_u(ntu.raw, cr.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellTubeMaxP(r: Measured, shellPasses: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_max_p_u(r.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellTubeMaxP(r: MeasuredFloat, shellPasses: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_max_p_f32_u(r.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellTubeNtu(effectiveness: Measured, cr: Measured, shellPasses: UInt32) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_ntu_u(effectiveness.raw, cr.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellTubeNtu(effectiveness: MeasuredFloat, cr: MeasuredFloat, shellPasses: UInt32) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_tube_ntu_f32_u(effectiveness.raw, cr.raw, shellPasses, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellXCorrectionFactor(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_x_correction_factor_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellXCorrectionFactor(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_x_correction_factor_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellXNtu1(p: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_x_ntu1_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellXNtu1(p: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_x_ntu1_f32_u(p.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func shellXP(ntu1: Measured, r: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_x_p_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func shellXP(ntu1: MeasuredFloat, r: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_shell_x_p_f32_u(ntu1.raw, r.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func sizeUa(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Measured, tColdIn: Measured, cHot: Measured, cCold: Measured, duty: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_size_ua_u(arrangement.rawValue, shellPasses, tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, duty.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func sizeUa(arrangement: Arrangement, shellPasses: UInt32, tHotIn: MeasuredFloat, tColdIn: MeasuredFloat, cHot: MeasuredFloat, cCold: MeasuredFloat, duty: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_size_ua_f32_u(arrangement.rawValue, shellPasses, tHotIn.raw, tColdIn.raw, cHot.raw, cCold.raw, duty.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}

public func uaFromTemperatures(arrangement: Arrangement, shellPasses: UInt32, tHotIn: Measured, tHotOut: Measured, tColdIn: Measured, tColdOut: Measured, duty: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_ua_from_temperatures_u(arrangement.rawValue, shellPasses, tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, duty.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResult(out)
}

public func uaFromTemperatures(arrangement: Arrangement, shellPasses: UInt32, tHotIn: MeasuredFloat, tHotOut: MeasuredFloat, tColdIn: MeasuredFloat, tColdOut: MeasuredFloat, duty: MeasuredFloat) throws -> MeasuredResultFloat {
    var out = rm_measured_out_f32()
    var detail = rm_hx_error_detail()
    let status = rm_ht_hx_ua_from_temperatures_f32_u(arrangement.rawValue, shellPasses, tHotIn.raw, tHotOut.raw, tColdIn.raw, tColdOut.raw, duty.raw, &out, &detail)
    try throwIfFailed(status, detail)
    return MeasuredResultFloat(out)
}
