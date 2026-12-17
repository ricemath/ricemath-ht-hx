# Install hthx for Go

## Requirements

- Go 1.24 or newer. This is the `go` line of `go.mod`.
- No C compiler. The package is pure Go and uses only the standard library.

## Install

Run this command in your module:

```text
go get ricemath.com/ht-hx@latest
```

To use a fixed version, run this command:

```text
go get ricemath.com/ht-hx@v0.1.2
```

Import the package in your code:

```go
import "ricemath.com/ht-hx"
```

The package name is `hthx`.

## Check the install

Make a file `main.go` with this program:

```go
package main

import (
	"fmt"

	hthx "ricemath.com/ht-hx"
)

func main() {
	fmt.Println(hthx.Version)
}
```

Run `go run .`. The program prints the version.

## Direct downloads

With `GOPROXY=direct`, use Go 1.25 or later. The ricemath.com go-import page names the `go/` folder of the repository. Go reads that name from version 1.25.

## Offline builds

Run `go mod vendor` while you have a network. Then build with `go build -mod=vendor`.

## Work from a clone

Run these commands:

```text
git clone https://github.com/ricemath/ricemath-ht-hx
cd ricemath-ht-hx/go
go test ./...
```

Some tests read files of the repository outside `go/`. These tests run only in a clone.

## For maintainers

The folder `cgo/` holds the package `hthxcgo`. It calls the Rust library through the C interface. It builds with the build tag `ricemath_capi`. It needs cgo and a C compiler. Build the C library first. Then run `go test -tags ricemath_capi ./cgo/...` in `go/`.
