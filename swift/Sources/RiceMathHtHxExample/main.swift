import RiceMathHtHx

do {
    let effectiveness = try counterflowEffectiveness(ntu: 1.0, cr: 1.0)
    print("Effectiveness: \(String(format: "%.6f", effectiveness))")
} catch {
    print(error)
}
