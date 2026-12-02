// Package hthxcgo calls Rust through the C API; pure Go hthx is the default.
// It needs cgo, a C compiler, and target/release/libricemath_ht_hx_capi.a
// (cargo build --release -p ricemath-ht-hx-capi). Functions accept float64;
// F32 variants accept float32. Arrangement, Rating and errors use hthx types.
// It covers 22 calculations and three metadata calls; results match Rust bits.
// Pure Go only: CorrectionFactor, CrossflowBothMixedPeak, CrossflowBothMixedNtu,
// CrossflowUnmixedEffectivenessApprox, CounterflowTemperaturesAt, ParallelFlowTemperaturesAt,
// PAndR, MeanTemperatureDifference, UaFromTemperatures, Ntu, SizeUa,
// SeriesCounterflowEffectiveness, SeriesCounterflowUnitEffectiveness,
// SeriesParallelEffectiveness, SeriesParallelUnitEffectiveness.
// With CGO_ENABLED=0 only this documentation is built.
package hthxcgo
