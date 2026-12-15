# Contributing to hthx for Go

## The Go code is a port

The Go code is a port of the Rust crate of this repository. The behaviour comes from the Rust crate and from the files in `spec/`. A change starts there. Then the Go code follows.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh`. It checks everything. Its last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in `.golangci.yml`. The formatting tools must print no file names.

## Fixtures

The files in `testdata/fixtures` are copies of the files in `tests/fixtures` of the repository. The gate checks that they are the same. Do not edit them by hand.

## No other module

Use only the Go standard library. The `go.mod` has no `require` line. There is no `go.sum` file.

## Report problems

Report problems at https://github.com/ricemath/ricemath-ht-hx/issues.
