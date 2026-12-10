# gum

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/gum.svg)](https://pkg.go.dev/ricemath.com/gum)

Package `gum` calculates measurement uncertainty by the GUM and its Monte Carlo supplement. It is a port of the Rust crate `ricemath-gum` of this repository.

## Install

```sh
go get ricemath.com/gum@latest
```

The module needs the Go version of the `go` line of [go.mod](go.mod). It needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	c := []float64{-0.002173083131720221}
	u := []float64{0.008765454478991595}
	uc, err := gum.CombinedStandardUncertainty(c, u)
	fmt.Printf("uc = %.10g, err = %v\n", uc, err)
}
```

Output:

```text
uc = 1.904806127e-05, err = <nil>
```

## Functions

The functions are generic over `Float`, which holds `float32` and `float64`.

| Name | Use |
| --- | --- |
| `CombinedStandardUncertainty` | Combined standard uncertainty of uncorrelated inputs. |
| `CombinedStandardUncertaintyCorrelated` | Combined standard uncertainty with a correlation matrix. |
| `CombinedStandardUncertaintyCovariance` | Combined standard uncertainty with a covariance matrix. |
| `OutputCovariance` | Covariance of two outputs. |
| `OutputCorrelation` | Correlation of two outputs. |
| `SensitivityCoefficients` | Sensitivity coefficients of a model by dual numbers. |
| `MixedDerivatives` | Mixed derivatives of a model. |
| `SecondOrderStandardUncertainty` | Standard uncertainty with second-order terms. |
| `NormalCdf`, `NormalQuantile` | Normal distribution. |
| `StudentTCdf`, `StudentTQuantile` | Student t distribution. |
| `CoverageFactor`, `ExpandedUncertainty`, `CoverageProbability` | Coverage factor, expanded uncertainty and coverage probability. |
| `CoverageFactorTrapezoidal`, `CoverageProbabilityTrapezoidal`, `CoverageFactorArcsine` | Coverage for the trapezoidal and arcsine distributions. |
| `CoverageRegionProbability`, `CoverageRegionFactor` | Coverage region of a multivariate output. |
| `UniformOpen`, `Sample` | Random sampling. |
| `TypeAEvaluation`, `TypeACovarianceOfMeans`, `TypeACorrelation` | Type A evaluation. |
| `TypeBRectangular`, `TypeBTriangular`, `TypeBArcsine`, `TypeBTrapezoidal`, `TypeBCurvilinearTrapezoidal`, `TypeBDegreesOfFreedom` | Type B evaluation. |
| `EffectiveDegreesOfFreedom` | Effective degrees of freedom. |
| `NewMcSummary`, `NewGumValidation`, `McMultivariateSummary`, `McCoverageRegionFactor` | Monte Carlo summary and validation. |
| `MonteCarloFixed`, `MonteCarloFixedCorrelated`, `MonteCarloAdaptive` | Monte Carlo propagation. |
| `UncertaintyBudget`, `UncertaintyContributions`, `ContributionShares` | Uncertainty budget. |
| `RelativeUncertaintyPowerModel` | Relative uncertainty of a power model. |

Types: `Float`, `Dual`, `Jet`, `Derivatives`, `McResult`, `TypeA`, `McSummary`, `Budget`, `Distribution`, `RandomSource`, `Validation`, `Scalar` and `Model`. `ModelFunc` makes a model from a function. The Go names of the functions are listed in the table "API" of [docs/go.md](https://github.com/ricemath/ricemath-gum/blob/HEAD/docs/go.md).

## Errors

A function that can fail returns an `error` as its second result. There are 3 sentinels: `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`. There are 3 types: `*InvalidInputError`, `*NoValueError` and `*NoConvergenceError`. Test the kind with `errors.Is`. Read the fields with `errors.As`.

## Accuracy

The Go functions take the steps of the Rust code. Go's `math` functions are not the libm algorithms. So a Go result can differ from the Rust result in the last bits. The Go tests hold every result within the tolerance of each fixture row.

## Versions

The version of the module is the version of the Rust crate. A release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/gum
- https://github.com/ricemath/ricemath-gum/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
