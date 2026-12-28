// DO NOT EDIT. Written by python3 tools/gen_swift.py from the C headers.

@testable import RiceMathHtHx

func replayCall(_ index: Int, single: Bool, _ a: [Double]) throws -> [String] {
    switch (index, single) {
    case (0, false):
        return try crossflowCmaxMixedEffectiveness(ntu: a[0], cr: a[1]).replayBits
    case (0, true):
        return try crossflowCmaxMixedEffectiveness(ntu: Float(a[0]), cr: Float(a[1])).replayBits
    case (1, false):
        return try crossflowCminMixedEffectiveness(ntu: a[0], cr: a[1]).replayBits
    case (1, true):
        return try crossflowCminMixedEffectiveness(ntu: Float(a[0]), cr: Float(a[1])).replayBits
    case (2, false):
        return try crossflowBothMixedEffectiveness(ntu: a[0], cr: a[1]).replayBits
    case (2, true):
        return try crossflowBothMixedEffectiveness(ntu: Float(a[0]), cr: Float(a[1])).replayBits
    case (3, false):
        return try crossflowCmaxMixedNtu(effectiveness: a[0], cr: a[1]).replayBits
    case (3, true):
        return try crossflowCmaxMixedNtu(effectiveness: Float(a[0]), cr: Float(a[1])).replayBits
    case (4, false):
        return try crossflowCminMixedNtu(effectiveness: a[0], cr: a[1]).replayBits
    case (4, true):
        return try crossflowCminMixedNtu(effectiveness: Float(a[0]), cr: Float(a[1])).replayBits
    case (5, false):
        return try crossflowBothMixedPeak(cr: a[0]).replayBits
    case (5, true):
        return try crossflowBothMixedPeak(cr: Float(a[0])).replayBits
    case (6, false):
        return try crossflowBothMixedNtu(effectiveness: a[0], cr: a[1]).replayBits
    case (6, true):
        return try crossflowBothMixedNtu(effectiveness: Float(a[0]), cr: Float(a[1])).replayBits
    case (7, false):
        return try crossflowUnmixedEffectiveness(ntu: a[0], cr: a[1]).replayBits
    case (7, true):
        return try crossflowUnmixedEffectiveness(ntu: Float(a[0]), cr: Float(a[1])).replayBits
    case (8, false):
        return try crossflowUnmixedEffectivenessApprox(ntu: a[0], cr: a[1]).replayBits
    case (8, true):
        return try crossflowUnmixedEffectivenessApprox(ntu: Float(a[0]), cr: Float(a[1])).replayBits
    case (9, false):
        return try crossflowUnmixedNtu(effectiveness: a[0], cr: a[1]).replayBits
    case (9, true):
        return try crossflowUnmixedNtu(effectiveness: Float(a[0]), cr: Float(a[1])).replayBits
    case (10, false):
        return try counterflowNtu(effectiveness: a[0], cr: a[1]).replayBits
    case (10, true):
        return try counterflowNtu(effectiveness: Float(a[0]), cr: Float(a[1])).replayBits
    case (11, false):
        return try parallelFlowNtu(effectiveness: a[0], cr: a[1]).replayBits
    case (11, true):
        return try parallelFlowNtu(effectiveness: Float(a[0]), cr: Float(a[1])).replayBits
    case (12, false):
        return try phaseChangeNtu(effectiveness: a[0]).replayBits
    case (12, true):
        return try phaseChangeNtu(effectiveness: Float(a[0])).replayBits
    case (13, false):
        return try shellTubeCorrectionFactor(p: a[0], r: a[1], shellPasses: count(a[2])).replayBits
    case (13, true):
        return try shellTubeCorrectionFactor(p: Float(a[0]), r: Float(a[1]), shellPasses: count(a[2])).replayBits
    case (14, false):
        return try shellTubeMaxP(r: a[0], shellPasses: count(a[1])).replayBits
    case (14, true):
        return try shellTubeMaxP(r: Float(a[0]), shellPasses: count(a[1])).replayBits
    case (15, false):
        return try correctionFactor(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), p: a[2], r: a[3]).replayBits
    case (15, true):
        return try correctionFactor(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), p: Float(a[2]), r: Float(a[3])).replayBits
    case (16, false):
        return try logMeanTemperatureDifference(dtA: a[0], dtB: a[1]).replayBits
    case (16, true):
        return try logMeanTemperatureDifference(dtA: Float(a[0]), dtB: Float(a[1])).replayBits
    case (17, false):
        return try counterflowLmtd(tHotIn: a[0], tHotOut: a[1], tColdIn: a[2], tColdOut: a[3]).replayBits
    case (17, true):
        return try counterflowLmtd(tHotIn: Float(a[0]), tHotOut: Float(a[1]), tColdIn: Float(a[2]), tColdOut: Float(a[3])).replayBits
    case (18, false):
        return try parallelFlowLmtd(tHotIn: a[0], tHotOut: a[1], tColdIn: a[2], tColdOut: a[3]).replayBits
    case (18, true):
        return try parallelFlowLmtd(tHotIn: Float(a[0]), tHotOut: Float(a[1]), tColdIn: Float(a[2]), tColdOut: Float(a[3])).replayBits
    case (19, false):
        return try pAndR(tIn: a[0], tOut: a[1], tOtherIn: a[2], tOtherOut: a[3]).replayBits
    case (19, true):
        return try pAndR(tIn: Float(a[0]), tOut: Float(a[1]), tOtherIn: Float(a[2]), tOtherOut: Float(a[3])).replayBits
    case (20, false):
        return try meanTemperatureDifference(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: a[2], tHotOut: a[3], tColdIn: a[4], tColdOut: a[5]).replayBits
    case (20, true):
        return try meanTemperatureDifference(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: Float(a[2]), tHotOut: Float(a[3]), tColdIn: Float(a[4]), tColdOut: Float(a[5])).replayBits
    case (21, false):
        return try uaFromTemperatures(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: a[2], tHotOut: a[3], tColdIn: a[4], tColdOut: a[5], duty: a[6]).replayBits
    case (21, true):
        return try uaFromTemperatures(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: Float(a[2]), tHotOut: Float(a[3]), tColdIn: Float(a[4]), tColdOut: Float(a[5]), duty: Float(a[6])).replayBits
    case (22, false):
        return try shellTubeEffectiveness(ntu: a[0], cr: a[1], shellPasses: count(a[2])).replayBits
    case (22, true):
        return try shellTubeEffectiveness(ntu: Float(a[0]), cr: Float(a[1]), shellPasses: count(a[2])).replayBits
    case (23, false):
        return try shellTubeNtu(effectiveness: a[0], cr: a[1], shellPasses: count(a[2])).replayBits
    case (23, true):
        return try shellTubeNtu(effectiveness: Float(a[0]), cr: Float(a[1]), shellPasses: count(a[2])).replayBits
    case (24, false):
        return try seriesCounterflowEffectiveness(unitEffectiveness: a[0], cr: a[1], units: count(a[2])).replayBits
    case (24, true):
        return try seriesCounterflowEffectiveness(unitEffectiveness: Float(a[0]), cr: Float(a[1]), units: count(a[2])).replayBits
    case (25, false):
        return try seriesCounterflowUnitEffectiveness(effectiveness: a[0], cr: a[1], units: count(a[2])).replayBits
    case (25, true):
        return try seriesCounterflowUnitEffectiveness(effectiveness: Float(a[0]), cr: Float(a[1]), units: count(a[2])).replayBits
    case (26, false):
        return try seriesParallelEffectiveness(unitEffectiveness: a[0], cr: a[1], units: count(a[2])).replayBits
    case (26, true):
        return try seriesParallelEffectiveness(unitEffectiveness: Float(a[0]), cr: Float(a[1]), units: count(a[2])).replayBits
    case (27, false):
        return try seriesParallelUnitEffectiveness(effectiveness: a[0], cr: a[1], units: count(a[2])).replayBits
    case (27, true):
        return try seriesParallelUnitEffectiveness(effectiveness: Float(a[0]), cr: Float(a[1]), units: count(a[2])).replayBits
    case (28, false):
        return try counterflowEffectiveness(ntu: a[0], cr: a[1]).replayBits
    case (28, true):
        return try counterflowEffectiveness(ntu: Float(a[0]), cr: Float(a[1])).replayBits
    case (29, false):
        return try parallelFlowEffectiveness(ntu: a[0], cr: a[1]).replayBits
    case (29, true):
        return try parallelFlowEffectiveness(ntu: Float(a[0]), cr: Float(a[1])).replayBits
    case (30, false):
        return try phaseChangeEffectiveness(ntu: a[0]).replayBits
    case (30, true):
        return try phaseChangeEffectiveness(ntu: Float(a[0])).replayBits
    case (31, false):
        return try counterflowTemperaturesAt(tHotIn: a[0], tColdIn: a[1], cHot: a[2], cCold: a[3], ua: a[4], z: a[5]).replayBits
    case (31, true):
        return try counterflowTemperaturesAt(tHotIn: Float(a[0]), tColdIn: Float(a[1]), cHot: Float(a[2]), cCold: Float(a[3]), ua: Float(a[4]), z: Float(a[5])).replayBits
    case (32, false):
        return try parallelFlowTemperaturesAt(tHotIn: a[0], tColdIn: a[1], cHot: a[2], cCold: a[3], ua: a[4], z: a[5]).replayBits
    case (32, true):
        return try parallelFlowTemperaturesAt(tHotIn: Float(a[0]), tColdIn: Float(a[1]), cHot: Float(a[2]), cCold: Float(a[3]), ua: Float(a[4]), z: Float(a[5])).replayBits
    case (33, false):
        return try effectiveness(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), ntu: a[2], cr: a[3]).replayBits
    case (33, true):
        return try effectiveness(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), ntu: Float(a[2]), cr: Float(a[3])).replayBits
    case (34, false):
        return try rate(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: a[2], tColdIn: a[3], cHot: a[4], cCold: a[5], ua: a[6]).replayBits
    case (34, true):
        return try rate(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: Float(a[2]), tColdIn: Float(a[3]), cHot: Float(a[4]), cCold: Float(a[5]), ua: Float(a[6])).replayBits
    case (35, false):
        return try ntu(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), effectiveness: a[2], cr: a[3]).replayBits
    case (35, true):
        return try ntu(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), effectiveness: Float(a[2]), cr: Float(a[3])).replayBits
    case (36, false):
        return try sizeUa(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: a[2], tColdIn: a[3], cHot: a[4], cCold: a[5], duty: a[6]).replayBits
    case (36, true):
        return try sizeUa(arrangement: try arrangement(a[0]), shellPasses: count(a[1]), tHotIn: Float(a[2]), tColdIn: Float(a[3]), cHot: Float(a[4]), cCold: Float(a[5]), duty: Float(a[6])).replayBits
    default:
        throw ReplayError.unknownFunction(index)
    }
}

let replayNames: Set<String> = ["crossflowCmaxMixedEffectiveness", "crossflowCminMixedEffectiveness", "crossflowBothMixedEffectiveness", "crossflowCmaxMixedNtu", "crossflowCminMixedNtu", "crossflowBothMixedPeak", "crossflowBothMixedNtu", "crossflowUnmixedEffectiveness", "crossflowUnmixedEffectivenessApprox", "crossflowUnmixedNtu", "counterflowNtu", "parallelFlowNtu", "phaseChangeNtu", "shellTubeCorrectionFactor", "shellTubeMaxP", "correctionFactor", "logMeanTemperatureDifference", "counterflowLmtd", "parallelFlowLmtd", "pAndR", "meanTemperatureDifference", "uaFromTemperatures", "shellTubeEffectiveness", "shellTubeNtu", "seriesCounterflowEffectiveness", "seriesCounterflowUnitEffectiveness", "seriesParallelEffectiveness", "seriesParallelUnitEffectiveness", "counterflowEffectiveness", "parallelFlowEffectiveness", "phaseChangeEffectiveness", "counterflowTemperaturesAt", "parallelFlowTemperaturesAt", "effectiveness", "rate", "ntu", "sizeUa"]
let REPLAY_COUNT = 37

extension Peak: ReplayBits {
    var replayBits: [String] { bitStrings([Double(ntu).bitPattern, Double(effectiveness).bitPattern]) }
}

extension PeakFloat: ReplayBits {
    var replayBits: [String] { bitStrings([Double(ntu).bitPattern, Double(effectiveness).bitPattern]) }
}

extension Rating: ReplayBits {
    var replayBits: [String] { bitStrings([Double(duty).bitPattern, Double(tHotOut).bitPattern, Double(tColdOut).bitPattern]) }
}

extension RatingFloat: ReplayBits {
    var replayBits: [String] { bitStrings([Double(duty).bitPattern, Double(tHotOut).bitPattern, Double(tColdOut).bitPattern]) }
}

extension PAndR: ReplayBits {
    var replayBits: [String] { bitStrings([Double(p).bitPattern, Double(r).bitPattern]) }
}

extension PAndRFloat: ReplayBits {
    var replayBits: [String] { bitStrings([Double(p).bitPattern, Double(r).bitPattern]) }
}

extension Temperatures: ReplayBits {
    var replayBits: [String] { bitStrings([Double(tHot).bitPattern, Double(tCold).bitPattern]) }
}

extension TemperaturesFloat: ReplayBits {
    var replayBits: [String] { bitStrings([Double(tHot).bitPattern, Double(tCold).bitPattern]) }
}
