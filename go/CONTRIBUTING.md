# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and from `spec/` of this repository. A change starts there. Then change the Go code to match.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs these tools in `go/`: `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The file [.golangci.yml](.golangci.yml) holds the lint settings. Do not weaken them.

## Fixtures

The files in `testdata/fixtures` are copies of `tests/fixtures` in the repository root. The gate checks this. Do not edit them by hand.

## Dependencies

The module uses the standard library only. Do not add a `require` line.

## Problems

Report problems at https://github.com/ricemath/ricemath-gum/issues.
