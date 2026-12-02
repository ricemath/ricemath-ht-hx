// Package hthx provides heat exchanger effectiveness-NTU, LMTD, correction
// factors, and rating. It ports the Rust crate ricemath-ht-hx in this repository.
// The package is unit-neutral: temperatures use one unit; capacity rates, UA,
// and duty use a consistent set (for example W/K, W/K, and W). NTU, Cr,
// effectiveness, P, R, and F are dimensionless.
package hthx

// Version is the library version, shared with the Rust crate.
const Version = "0.1.0"

// Float is a floating-point type supported by the heat exchanger relations.
type Float interface{ ~float32 | ~float64 }
