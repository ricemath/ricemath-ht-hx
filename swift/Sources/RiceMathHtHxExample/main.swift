import Foundation
import RiceMathHtHx

func show(_ label: String, _ value: Double) {
    print("\(label): \(String(format: "%.6f", value))")
}

do {
    show("Effectiveness", try counterflowEffectiveness(ntu: 1.0, cr: 1.0))
    let rating = try rate(
        arrangement: .counterflow, shellPasses: 1,
        tHotIn: 400.0, tColdIn: 300.0, cHot: 10.0, cCold: 20.0, ua: 15.0)
    show("Duty", rating.duty)
    show("Hot outlet", rating.tHotOut)
    let measured = try counterflowEffectiveness(
        ntu: Measured(1.0, stdDev: 0.1), cr: Measured(1.0, stdDev: 0.0))
    show("Effectiveness (measured)", measured.value)
    show("Standard deviation", measured.stdDev)
    print("Note: \(measured.note?.text ?? "none")")
    _ = try counterflowEffectiveness(ntu: -1.0, cr: 1.0)
} catch {
    print(error)
}
