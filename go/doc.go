// Package hthx calculates the heat moved in a heat exchanger. It ports the
// Rust crate ricemath-ht-hx of this repository.
//
// The package gives effectiveness-NTU relations, inverse relations,
// log-mean temperature difference (LMTD), correction factors, rating and
// sizing. Flow types are counterflow, parallel flow, phase change, shell and
// tube, and four crossflow types.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// The package is unit-neutral. Use one unit for all temperatures. Use a
// consistent set for capacity rates, UA and duty, for example W/K, W/K and
// W. NTU, Cr, effectiveness, P, R and F have no unit.
//
// # Types
//
// [Float] is the set of supported number types: float32 and float64, and
// named types with those underlying types. [Arrangement] names the flow
// type. Build it with [Counterflow], [ParallelFlow], [ShellTube],
// [CrossflowUnmixed], [CrossflowCmaxMixed], [CrossflowCminMixed] or
// [CrossflowBothMixed]. [Rating] holds the result of [Rate].
//
// # Errors
//
// Each calculation returns a result and an error. The error is nil when the
// call works. Test it with [errors.Is] against [ErrInvalidInput],
// [ErrNoValue] or [ErrNoConvergence]. Use [errors.As] with
// [InvalidInputError], [NoValueError] or [NoConvergenceError] to read the
// detail.
//
// # Examples
//
// The runnable examples in this package show how to call the functions. The
// README of the module has an example for each function.
package hthx
