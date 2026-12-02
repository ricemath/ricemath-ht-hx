// Package hthxcgo calls the Rust heat-exchanger library through its C API.
// It requires cgo, a C compiler, and target/release/libricemath_ht_hx_capi.a,
// built with cargo build --release -p ricemath-ht-hx-capi before using Go.
// The pure Go package hthx is the default and needs no C or Rust toolchain.
//
// Calculations accept float64; functions ending in F32 accept float32.
// Arrangement, Rating and typed errors come from package hthx. Results have
// the bits of the Rust implementation at the corresponding precision.
//
// The C API covers 22 calculations in each precision and three metadata calls.
// These calculations remain available only in pure Go: CorrectionFactor,
// CrossflowBothMixedPeak, CrossflowBothMixedNtu, CrossflowUnmixedEffectivenessApprox,
// CounterflowTemperaturesAt, ParallelFlowTemperaturesAt, PAndR,
// MeanTemperatureDifference, UaFromTemperatures, Ntu, SizeUa,
// SeriesCounterflowEffectiveness, SeriesCounterflowUnitEffectiveness,
// SeriesParallelEffectiveness and SeriesParallelUnitEffectiveness.
// With CGO_ENABLED=0 only this package documentation is built.
package hthxcgo
