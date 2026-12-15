package hthx

// Version is the library version, shared with the Rust crate.
const Version = "0.1.1"

// Float is a floating-point type supported by the heat exchanger relations.
type Float interface{ ~float32 | ~float64 }
