// DO NOT EDIT. Written by python3 tools/gen_swift.py from the C headers.

// Result structs of the package. Each one is Sendable.


public struct Peak: Sendable {
    public let ntu: Double
    public let effectiveness: Double
}


public struct PeakFloat: Sendable {
    public let ntu: Float
    public let effectiveness: Float
}


public struct PeakMeasured: Sendable {
    public let ntu: MeasuredResult
    public let effectiveness: MeasuredResult
}


public struct PeakMeasuredFloat: Sendable {
    public let ntu: MeasuredResultFloat
    public let effectiveness: MeasuredResultFloat
}


public struct Rating: Sendable {
    public let duty: Double
    public let tHotOut: Double
    public let tColdOut: Double
}


public struct RatingFloat: Sendable {
    public let duty: Float
    public let tHotOut: Float
    public let tColdOut: Float
}


public struct RatingMeasured: Sendable {
    public let duty: MeasuredResult
    public let tHotOut: MeasuredResult
    public let tColdOut: MeasuredResult
}


public struct RatingMeasuredFloat: Sendable {
    public let duty: MeasuredResultFloat
    public let tHotOut: MeasuredResultFloat
    public let tColdOut: MeasuredResultFloat
}


public struct PAndR: Sendable {
    public let p: Double
    public let r: Double
}


public struct PAndRFloat: Sendable {
    public let p: Float
    public let r: Float
}


public struct PAndRMeasured: Sendable {
    public let p: MeasuredResult
    public let r: MeasuredResult
}


public struct PAndRMeasuredFloat: Sendable {
    public let p: MeasuredResultFloat
    public let r: MeasuredResultFloat
}


public struct Temperatures: Sendable {
    public let tHot: Double
    public let tCold: Double
}


public struct TemperaturesFloat: Sendable {
    public let tHot: Float
    public let tCold: Float
}


public struct TemperaturesMeasured: Sendable {
    public let tHot: MeasuredResult
    public let tCold: MeasuredResult
}


public struct TemperaturesMeasuredFloat: Sendable {
    public let tHot: MeasuredResultFloat
    public let tCold: MeasuredResultFloat
}
