# Go library

`go/` is a pure Go port of every public function of the Rust crate. It has no
cgo and no third-party module. It keeps the steps of the Rust code. The
library has its own README in `go/`.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Go library, part 1 | done |
| 2 | Go library, part 2 | done |
| 3 | Go library, part 3 | done |
| 4 | Go library, part 4 | done |
| 5 | Go library, part 5 | done |
| 6 | Go library, part 6 | done |
| 7 | Monte Carlo, Welch and budget; every function is ported | done |
| 8 | this document, the example, the README line | done |
| 9 | cgo package | done |

## Use

The module path is `ricemath.com/gum` and the package
is `gum`. It needs Go 1.24 or newer and the standard library only. Install it
from the module proxy:

```sh
go get ricemath.com/gum@latest
```

See [go/README.md](../go/README.md) for the example and the list of files.

## API

Each Rust function has one Go function. The functions are generic over the
type set `Float`, which holds `float32` and `float64`. The package is
unit-neutral: uncertainty has the unit of its quantity, a sensitivity has the
output unit per input unit, a correlation has no unit, and a covariance has
the product of the units.

| Rust function | Go function |
| --- | --- |
| `combined_standard_uncertainty` | `CombinedStandardUncertainty` |
| `combined_standard_uncertainty_correlated` | `CombinedStandardUncertaintyCorrelated` |
| `combined_standard_uncertainty_covariance` | `CombinedStandardUncertaintyCovariance` |
| `output_covariance` | `OutputCovariance` |
| `output_correlation` | `OutputCorrelation` |
| `sensitivity_coefficients` | `SensitivityCoefficients` |
| `mixed_derivatives` | `MixedDerivatives` |
| `second_order_standard_uncertainty` | `SecondOrderStandardUncertainty` |
| `normal_cdf` | `NormalCdf` |
| `normal_quantile` | `NormalQuantile` |
| `student_t_cdf` | `StudentTCdf` |
| `student_t_quantile` | `StudentTQuantile` |
| `coverage_factor` | `CoverageFactor` |
| `expanded_uncertainty` | `ExpandedUncertainty` |
| `coverage_probability` | `CoverageProbability` |
| `coverage_factor_trapezoidal` | `CoverageFactorTrapezoidal` |
| `coverage_probability_trapezoidal` | `CoverageProbabilityTrapezoidal` |
| `coverage_factor_arcsine` | `CoverageFactorArcsine` |
| `coverage_region_probability` | `CoverageRegionProbability` |
| `coverage_region_factor` | `CoverageRegionFactor` |
| `uniform_open` | `UniformOpen` |
| `sample` | `Sample` |
| `type_a_evaluation` | `TypeAEvaluation` |
| `type_a_covariance_of_means` | `TypeACovarianceOfMeans` |
| `type_a_correlation` | `TypeACorrelation` |
| `mc_summary` | `NewMcSummary` |
| `gum_validation` | `NewGumValidation` |
| `mc_multivariate_summary` | `McMultivariateSummary` |
| `mc_coverage_region_factor` | `McCoverageRegionFactor` |
| `monte_carlo_fixed` | `MonteCarloFixed` |
| `monte_carlo_fixed_correlated` | `MonteCarloFixedCorrelated` |
| `monte_carlo_adaptive` | `MonteCarloAdaptive` |
| `effective_degrees_of_freedom` | `EffectiveDegreesOfFreedom` |
| `type_b_degrees_of_freedom` | `TypeBDegreesOfFreedom` |
| `type_b_rectangular` | `TypeBRectangular` |
| `type_b_triangular` | `TypeBTriangular` |
| `type_b_arcsine` | `TypeBArcsine` |
| `type_b_trapezoidal` | `TypeBTrapezoidal` |
| `type_b_curvilinear_trapezoidal` | `TypeBCurvilinearTrapezoidal` |
| `uncertainty_budget` | `UncertaintyBudget` |
| `uncertainty_contributions` | `UncertaintyContributions` |
| `contribution_shares` | `ContributionShares` |
| `relative_uncertainty_power_model` | `RelativeUncertaintyPowerModel` |

Types: `Float` is `Float`; `Dual`, `Jet`, `Derivatives`, `McResult`,
`TypeA`, `McSummary`, `Budget`, `Distribution` and `RandomSource` keep their
names. `GumValidation` is `Validation`, as the package name is not repeated.
`Scalar` and `Model` are `Scalar` and `Model`; `Plain` is the plain value and
`ModelFunc` makes a model from a function. Error variants are in the next
section.

## Conformity and comparison

Go has all the functions of the conformity and comparison notes: `ConformityProbability`, `NonconformanceProbability`, `AcceptanceLimits`, `GuardBandSimple`, `AcceptanceLimitsGuarded`, `ConformityDecision`, `MeasurementCapabilityIndex`, `TestUncertaintyRatio`, `ConsumerRisk`, `ProducerRisk`, `EnNumber`, `ZetaScore`, `ZScore`, `ZPrimeScore`, `ClassifyScore`, `DegreeOfEquivalence`, `PairwiseDegreeOfEquivalence`, `DegreeOfEquivalenceToWeightedMean`, `ConsistencyChiSquare`, `ConsensusDerSimonianLaird` and `ConsensusMandelPaule`.
They are ports of the Rust code. Each returns a value and an `error`. A result with several values is a struct (`DecisionResult`, `Equivalence`, `Consensus`). Functions are generic over `float32` and `float64`.
Plain call: En number of the value 1 with expanded uncertainty 2 and the reference 0 with expanded uncertainty 2 is 0.35355339. The tests replay the common reference files and check one invalid input (a negative uncertainty gives `invalid_input` with the argument name).

## Errors

Every function that can fail returns an `error` as its second result. There
are 3 sentinels and 3 types, one for each variant of the Rust `Error`:

| Rust variant | Sentinel | Type | Text |
| --- | --- | --- | --- |
| `InvalidInput` | `ErrInvalidInput` | `*InvalidInputError` | `invalid input {name}: {reason}` |
| `NoValue` | `ErrNoValue` | `*NoValueError` | `no value: {reason}` |
| `NoConvergence` | `ErrNoConvergence` | `*NoConvergenceError` | `no convergence: {reason}` |

Test the kind with `errors.Is` and read the fields with `errors.As`. The
texts are the texts of the Rust `Display`.

## Results and bits

The Go functions take the steps of the Rust code. But the transcendental
functions of Go's `math` are not the libm algorithms, and Go computes the
`float32` ones in `float64`. So a Go result can differ from the Rust result in
the last bits: Go results are within the fixture tolerances and are not
bit-identical to the Rust results. The Go tests hold every result within the
tolerance of each fixture row, the same bounds as the Rust tests.

Products that feed a sum are written `T(x*y) + z`, so no architecture fuses
them into an FMA.

## Tests

The Go tests replay the fixture files in `tests/fixtures/`. The Go steps of
`tools/gate.sh` run, in `go/`:

```sh
gofumpt -l .
goimports -l .
go vet ./...
staticcheck ./...
golangci-lint run ./...
go test -race ./...
```

`golangci-lint` reads `go/.golangci.yml`. The gate also builds for linux/arm64,
darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x. The tests
`TestDocsGoHoldsTheExample` and `TestDocsGoNamesEveryFunction` keep this
document equal to the example and to the functions.

## Example

`go/example_test.go` holds the examples, and `go test` checks their output.
Combined standard uncertainty:

```go
c := []float64{-0.002173083131720221}
u := []float64{0.008765454478991595}
uc, err := gum.CombinedStandardUncertainty(c, u)
fmt.Printf("uc = %.10g, err = %v\n", uc, err)
```

Errors:

```go
_, err := gum.CombinedStandardUncertainty([]float64{}, []float64{})
var bad *gum.InvalidInputError
fmt.Println(errors.Is(err, gum.ErrInvalidInput), errors.Is(err, gum.ErrNoValue))
if errors.As(err, &bad) {
	fmt.Printf("name = %s, text = %v\n", bad.Name, err)
}
```

Output of both parts:

<!-- expected output of go/example_test.go -->
```text
uc = 1.904806127e-05, err = <nil>
true false
name = c, text = invalid input c: must hold at least one value
```

## cgo package

The optional package `gumcgo` has import path
`ricemath.com/gum/cgo`. Build the Rust static library
from the repository root before building a Go program that imports it:

```sh
cargo build --release -p ricemath-gum-capi
```

Enable cgo and provide a C compiler. The package links
`target/release/libricemath_gum_capi.a` and calls the Rust implementation through
the C library. It exposes all 17 numerical C functions in both precisions:
float64 uses the names of `gum`, and float32 adds `F32`. Use the distribution,
model, random source, summary and result types from `gum`. Errors support
`errors.Is` and `errors.As` with the same Go error types and core input names.
Each call owns its error detail record and callback handle. Callback panics
are re-raised after C returns. Work buffers retain the C API's mutations and
must be disjoint from other arguments. Monte Carlo accepts at most 64 inputs.
The package comment lists the functions that remain exclusive to pure Go.
With `CGO_ENABLED=0`, only the package comment is built.

One run on Intel(R) Xeon(R) CPU E5-2699 v4 @ 2.20GHz, using the first good
fixture row for each function, measured the following. Fixture decoding is
outside timing; Monte Carlo reuses its work buffers and resets its seed.

```sh
cd go && go test -run '^$' -bench . -benchtime 1x ./cgo/
```

| Benchmark | ns/op |
| --- | ---: |
| MonteCarloFixedGo | 57224913 |
| MonteCarloFixedCgo | 35473489 |
| CombinedStandardUncertaintyGo | 2654 |
| CombinedStandardUncertaintyCgo | 6697 |

These single-iteration measurements include startup costs and are not stable
performance estimates. Choose pure Go `gum` by default for its complete API,
standard-library-only build and cross compilation. Choose `gumcgo` when the
functions exposed by C must return the exact Rust results; callbacks cross the
Go/C boundary for each random word and model evaluation.
