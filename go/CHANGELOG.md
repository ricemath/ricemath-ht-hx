# Changelog

All notable changes to this module are in this file. The form follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

Each release is the git tag `go/v<version>`, for example `go/v0.1.1`.

## [0.1.1]

- First Go release.
- It holds the functions of the Rust crate: effectiveness, NTU, series units, temperature profiles, LMTD, correction factors, mean temperature difference, `Rate`, `Ntu` and `SizeUa`.
- It holds the types `Arrangement` and `Rating`, and the errors `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`.
- It uses only the Go standard library.
