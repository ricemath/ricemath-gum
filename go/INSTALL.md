# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler. The module is pure Go.

## Install the module

Run this command in your module:

```sh
go get ricemath.com/gum@latest
```

To use a fixed version, run:

```sh
go get ricemath.com/gum@v0.1.1
```

Import the package:

```go
import "ricemath.com/gum"
```

## Check

Write this program in `main.go`. Then run `go run .`.

```go
package main

import (
	"fmt"

	"ricemath.com/gum"
)

func main() {
	uc, err := gum.CombinedStandardUncertainty([]float64{1}, []float64{0.5})
	fmt.Println(uc, err)
}
```

The output is `0.5 <nil>`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-gum
cd ricemath-gum/go
go test ./...
```

Some tests read files of the repository outside `go/`. They run only in a clone.

## For maintainers

The folder `cgo/` holds the optional package `gumcgo`. It needs the build tag `ricemath_capi`, a C compiler and the Rust static library. See [docs/go.md](https://github.com/ricemath/ricemath-gum/blob/HEAD/docs/go.md).
