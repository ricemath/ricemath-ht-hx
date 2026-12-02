# Go library

`go/` is a pure Go port of every public Rust function, in package `hthx`. It uses only the standard library and needs no C library or cgo.

## Status

| Part | Content | Status |
|---|---|---|
| 1 | Module, floating-point helpers and errors | Done |
| 2 | Arrangement and rating types | Done |
| 3 | Shell-and-tube and series units | Done |
| 4 | Mixed crossflow | Done |
| 5 | Flow inverses and unmixed crossflow | Done |
| 6 | LMTD and correction factors | Done |
| 7 | Flow, dispatch and rating | Done |
| 8 | Guide and checked examples | Done |
| 9 | cgo package | Done |

## Use

Use Go 1.24 or newer. The module path is `github.com/ricemath/ricemath-ht-hx-rust/go`; its package name is `hthx`. The module is not published. Clone this repository, then add a local replacement in your application's `go.mod` (replace the path with your clone):

```go
require github.com/ricemath/ricemath-ht-hx-rust/go v0.0.0

replace github.com/ricemath/ricemath-ht-hx-rust/go => /path/to/ricemath-ht-hx-rust/go
```

Import `github.com/ricemath/ricemath-ht-hx-rust/go` as `hthx`.

## API

Generic calculations accept `float32` and `float64`, including named types with those underlying types, through the type set `Float` (`~float32 | ~float64`). Arguments follow the Rust signatures; fallible functions return `(T, error)`, `([2]T, error)` or `(Rating[T], error)` instead of a Rust `Result`. For example, `hthx.CounterflowEffectiveness[float32](1, 0.5)` selects float32; `hthx.CounterflowEffectiveness(1.0, 0.5)` infers float64. Shell and unit counts are `uint32`.

The library is unit-neutral. Give all temperatures in one unit and use one consistent set for capacity rates, UA and duty, for example degrees C, W/K, W/K and W. Temperature differences use that temperature scale. NTU = UA/Cmin, Cr = Cmin/Cmax, effectiveness, P, R and correction factor F are dimensionless. Position `z` in the temperature-profile functions is a dimensionless fraction.

| Rust function | Go function |
|---|---|
| `shell_tube_correction_factor` | `ShellTubeCorrectionFactor` |
| `shell_tube_max_p` | `ShellTubeMaxP` |
| `correction_factor` | `CorrectionFactor` |
| `crossflow_unmixed_ntu` | `CrossflowUnmixedNtu` |
| `crossflow_cmax_mixed_effectiveness` | `CrossflowCmaxMixedEffectiveness` |
| `crossflow_cmin_mixed_effectiveness` | `CrossflowCminMixedEffectiveness` |
| `crossflow_both_mixed_effectiveness` | `CrossflowBothMixedEffectiveness` |
| `crossflow_cmax_mixed_ntu` | `CrossflowCmaxMixedNtu` |
| `crossflow_cmin_mixed_ntu` | `CrossflowCminMixedNtu` |
| `crossflow_both_mixed_peak` | `CrossflowBothMixedPeak` |
| `crossflow_both_mixed_ntu` | `CrossflowBothMixedNtu` |
| `crossflow_unmixed_effectiveness` | `CrossflowUnmixedEffectiveness` |
| `crossflow_unmixed_effectiveness_approx` | `CrossflowUnmixedEffectivenessApprox` |
| `counterflow_effectiveness` | `CounterflowEffectiveness` |
| `parallel_flow_effectiveness` | `ParallelFlowEffectiveness` |
| `phase_change_effectiveness` | `PhaseChangeEffectiveness` |
| `counterflow_temperatures_at` | `CounterflowTemperaturesAt` |
| `parallel_flow_temperatures_at` | `ParallelFlowTemperaturesAt` |
| `counterflow_ntu` | `CounterflowNtu` |
| `parallel_flow_ntu` | `ParallelFlowNtu` |
| `phase_change_ntu` | `PhaseChangeNtu` |
| `log_mean_temperature_difference` | `LogMeanTemperatureDifference` |
| `counterflow_lmtd` | `CounterflowLmtd` |
| `parallel_flow_lmtd` | `ParallelFlowLmtd` |
| `p_and_r` | `PAndR` |
| `mean_temperature_difference` | `MeanTemperatureDifference` |
| `ua_from_temperatures` | `UaFromTemperatures` |
| `effectiveness` | `Effectiveness` |
| `rate` | `Rate` |
| `ntu` | `Ntu` |
| `size_ua` | `SizeUa` |
| `shell_tube_effectiveness` | `ShellTubeEffectiveness` |
| `shell_tube_ntu` | `ShellTubeNtu` |
| `series_counterflow_effectiveness` | `SeriesCounterflowEffectiveness` |
| `series_counterflow_unit_effectiveness` | `SeriesCounterflowUnitEffectiveness` |
| `series_parallel_effectiveness` | `SeriesParallelEffectiveness` |
| `series_parallel_unit_effectiveness` | `SeriesParallelUnitEffectiveness` |

| Rust type, variant or field | Go name |
|---|---|
| `Float` | `Float` |
| `Arrangement` | `Arrangement` (`Kind`, `ShellPasses`) |
| Arrangement discriminant | `ArrangementKind` |
| `Arrangement::Counterflow` | `Counterflow()`, `ArrangementCounterflow` |
| `Arrangement::ParallelFlow` | `ParallelFlow()`, `ArrangementParallelFlow` |
| `Arrangement::ShellTube { shell_passes }` | `ShellTube(shellPasses)`, `ArrangementShellTube` |
| `Arrangement::CrossflowUnmixed` | `CrossflowUnmixed()`, `ArrangementCrossflowUnmixed` |
| `Arrangement::CrossflowCmaxMixed` | `CrossflowCmaxMixed()`, `ArrangementCrossflowCmaxMixed` |
| `Arrangement::CrossflowCminMixed` | `CrossflowCminMixed()`, `ArrangementCrossflowCminMixed` |
| `Arrangement::CrossflowBothMixed` | `CrossflowBothMixed()`, `ArrangementCrossflowBothMixed` |
| `Rating<T>` | `Rating[T]` |
| `duty`, `t_hot_out`, `t_cold_out` | `Duty`, `THotOut`, `TColdOut` |
| `Error` | `error` interface |
| `Error::InvalidInput { name, reason }` | `*InvalidInputError { Name, Reason }`, `ErrInvalidInput` |
| `Error::NoValue { reason }` | `*NoValueError { Reason }`, `ErrNoValue` |
| `Error::NoConvergence { reason }` | `*NoConvergenceError { Reason }`, `ErrNoConvergence` |

`Version` is the library version shared with Rust. Arrangement constructors store the geometry without validating it. Calculation functions validate it; `ShellPasses` is used only for shell-and-tube. `Rating[T]` holds duty in units of capacity rate times temperature difference, and outlets in the inlet unit. The paired temperature results are ordered hot then cold; `PAndR` returns P then R; `CrossflowBothMixedPeak` returns NTU then effectiveness. `CrossflowBothMixedNtu` returns the smaller root, on the rising branch before the peak.

## Errors

Check the returned error before using a result. `errors.Is` matches the three sentinels even through wrapping with `fmt.Errorf("context: %w", err)`. `errors.As` retrieves a pointer to the corresponding detail type:

| Sentinel | Detail type | Meaning |
|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | An input is outside its domain; `Name` identifies it and `Reason` explains why. |
| `ErrNoValue` | `*NoValueError` | Valid inputs have no finite result; see `Reason`. |
| `ErrNoConvergence` | `*NoConvergenceError` | An iteration did not meet its stop rule; see `Reason`. |

The detail types' `Error()` strings match Rust's `Display` texts:

```text
invalid input {name}: {reason}
no value: {reason}
no convergence: {reason}
```

## Results and bits

The Go functions take the same calculation steps as the Rust code. Go's `math` transcendental functions use algorithms different from Rust's `libm`; Go also computes the float32 transcendental operations in float64 before rounding back. A Go result can therefore differ from Rust in the last bits: results are not promised to be bit-identical. Go tests hold every result within the tolerance of each fixture row, using the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`. The explicit conversion rounds the product, preventing an architecture from fusing it into an FMA (fused multiply-add) with a different rounding result.

## Tests

The Go tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, and the following additional tables under `tests/data/`, each with its `_f32.tsv` pair: `series_units.tsv`, `both_mixed_inverse.tsv`, `crossflow_approximation.tsv`, `mean_difference.tsv`, `sizing.tsv` and `flow_profiles.tsv`. They also check error categories, input order, inverse round trips and properties. The five examples run as Go output tests. The document tests compare the two marked snippets and their output exactly, and check all 37 function mappings.

Run the full repository gate from the root: `nice -n 10 tools/gate.sh`.

Its Go steps run these commands from `go/`, with `GOTOOLCHAIN=local`, `GOPROXY=off` and `GOWORK=off`. Formatting tools must print no paths. The gate also checks that the module has no `require` and no `go.sum`. Tools that are not installed are reported as skipped by the gate.

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
```

`golangci-lint` uses `go/.golangci.yml`. The race detector requires a C compiler; without one the gate runs tests with `CGO_ENABLED=0` and reports the race step as skipped. Cross builds use no cgo:

```sh
CGO_ENABLED=0 GOOS=linux GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=darwin GOARCH=arm64 go build ./...
CGO_ENABLED=0 GOOS=windows GOARCH=amd64 go build ./...
CGO_ENABLED=0 GOOS=js GOARCH=wasm go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go build ./...
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The last target checks a big-endian build. These cross builds do not execute the tests on those targets. To check just the examples and document:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

These bodies are copied from `go/example_test.go` between `// docs:start` and `// docs:end`; use them inside a function, with the imports shown above and `errors` and `fmt` from the standard library. Values print to 10 significant digits. Each numeric example uses its function's first good row in `tests/fixtures/values.tsv`; these rows exercise the zero-input limits. The error example uses the first error row, `InvalidInput:ntu` for counterflow.

```go
value, err := hthx.CrossflowCmaxMixedEffectiveness(0.0, 0.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("crossflow Cmax mixed effectiveness: %.10g\n", value)
```

```go
_, err := hthx.CounterflowEffectiveness(-1.0, 0.5)
fmt.Printf("invalid input: %t\n", errors.Is(err, hthx.ErrInvalidInput))
var detail *hthx.InvalidInputError
if errors.As(err, &detail) {
	fmt.Printf("argument: %s; reason: %s\n", detail.Name, detail.Reason)
}
fmt.Printf("error: %v\n", err)
```

<!-- expected output of go/example_test.go -->
```text
crossflow Cmax mixed effectiveness: 0
invalid input: true
argument: ntu; reason: must be finite and at least 0
error: invalid input ntu: must be finite and at least 0
```

## cgo package

Import `github.com/ricemath/ricemath-ht-hx-rust/go/cgo` as `hthxcgo` to obtain the Rust results through the C library. Build the static library from the repository root first:

```sh
cargo build --release -p ricemath-ht-hx-capi
```

The package needs cgo and a C compiler. It links `target/release/libricemath_ht_hx_capi.a` with `dl`, `pthread`, and `m`; these link flags target hosts with those system libraries. Its 22 calculations cover the C API's effectiveness relations, inverses, LMTD, shell correction, arrangement dispatch, and rating. Functions use `float64`; append `F32` for `float32`. Pass `hthx.Arrangement` and receive `hthx.Rating[float64]` or `hthx.Rating[float32]`. Errors support `errors.As` with the same `hthx` types and Rust input names. Every call owns its error record and can run concurrently.

Choose pure Go `hthx` by default for its full API, simple builds, and cross compilation. Choose `hthxcgo` when matching the Rust implementation's exact floating-point results matters. Functions without C exports are listed in the cgo package documentation and remain in pure Go. With `CGO_ENABLED=0`, the cgo package contains only its documentation and exports no calculations.

Run the four comparison benchmarks from `go/`:

```sh
go test -run '^$' -bench . -benchtime 1x ./cgo/
```

The benchmarks read the first successful fixture row for each relation before starting the timer. The table below records one run on an Intel Xeon E5-2650 v4 CPU. A single iteration is a smoke measurement that includes cold-call overhead; it does not establish steady-state performance.

| Benchmark | ns/op |
|---|---:|
| CounterflowEffectivenessGo | 2363 |
| CounterflowEffectivenessCgo | 31927 |
| CrossflowCmaxMixedEffectivenessGo | 2090 |
| CrossflowCmaxMixedEffectivenessCgo | 9125 |
