// Package hthxcgo calls Rust through its C API; pure Go hthx is the default.
// It needs cgo, a C compiler, and target/release/libricemath_ht_hx_capi.a (cargo build --release -p ricemath-ht-hx-capi).
// Its 22 calculations support float64 and F32 variants with hthx Arrangement, Rating and errors; results match Rust bits. Without the ricemath_capi build tag, only this documentation builds.
// Pure Go only: CorrectionFactor, CrossflowBothMixedPeak, CrossflowBothMixedNtu, CrossflowUnmixedEffectivenessApprox, CounterflowTemperaturesAt, ParallelFlowTemperaturesAt, PAndR, MeanTemperatureDifference,
// UaFromTemperatures, Ntu, SizeUa, SeriesCounterflowEffectiveness, SeriesCounterflowUnitEffectiveness, SeriesParallelEffectiveness, SeriesParallelUnitEffectiveness.
//
// This package is for tests in a clone of this repository.
// Build the C library first with cargo build --release -p ricemath-ht-hx-capi,
// as tools/gate.sh does. Then run go test -tags ricemath_capi ./cgo/... in go/.
// It does not work from the module cache.
package hthxcgo
