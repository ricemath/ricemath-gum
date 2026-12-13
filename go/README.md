# gum, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/gum.svg)](https://pkg.go.dev/ricemath.com/gum)

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

Package `gum` is the Go library of `ricemath-gum`.

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.
It follows the GUM, the Guide to the Expression of Uncertainty in Measurement, and its Monte Carlo supplement.

## Install

Go has no release of this module yet, so `go get` does not work today. Build it from a checkout:

```sh
git clone https://github.com/ricemath/ricemath-gum.git
cd ricemath-gum/go
go test ./...
```

To use the checkout in your own module, point your module at the `go` folder of the checkout:

```sh
go mod edit -require=ricemath.com/gum@v0.0.0 -replace=ricemath.com/gum=/path/to/ricemath-gum/go
```

- **Supported Go version:** Go 1.24 or newer. The library needs no cgo and no other module.
- **Platforms:** the library is pure Go. It builds for linux/amd64, linux/arm64, darwin/arm64, windows/amd64, js/wasm and big-endian linux/s390x.
- **Import line:** `import gum "ricemath.com/gum"`

## Quick start

A program that gets a result:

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

```text
uc = 1.904806127e-05, err = <nil>
```

A program that shows an error:

```go
package main

import (
	"errors"
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	_, err := gum.CombinedStandardUncertainty([]float64{}, []float64{})
	var bad *gum.InvalidInputError
	fmt.Println(errors.Is(err, gum.ErrInvalidInput), errors.Is(err, gum.ErrNoValue))
	if errors.As(err, &bad) {
		fmt.Printf("name = %s, text = %v\n", bad.Name, err)
	}
}
```

```text
true false
name = c, text = invalid input c: must hold at least one value
```

## Functions

Each function is generic over `Float`, which holds `float32` and `float64`. A function that can fail returns an `error` as its last result.

| Function | In plain words |
|---|---|
| [`CombinedStandardUncertainty`](#combinedstandarduncertainty) | Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. |
| [`CombinedStandardUncertaintyCorrelated`](#combinedstandarduncertaintycorrelated) | Tells you how uncertain a result is when some inputs are linked to each other. |
| [`CombinedStandardUncertaintyCovariance`](#combinedstandarduncertaintycovariance) | Tells you how uncertain a result is when you know the covariance table of the inputs. |
| [`OutputCovariance`](#outputcovariance) | Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together. |
| [`OutputCorrelation`](#outputcorrelation) | Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked. |
| [`SensitivityCoefficients`](#sensitivitycoefficients) | Tells you how much the result changes when you change one input a little. |
| [`MixedDerivatives`](#mixedderivatives) | Tells you how the result changes when you change two inputs together. |
| [`SecondOrderStandardUncertainty`](#secondorderstandarduncertainty) | Tells you how uncertain a result is when the model bends a lot. |
| [`EffectiveDegreesOfFreedom`](#effectivedegreesoffreedom) | Tells you how much data supports the final uncertainty. |
| [`TypeBDegreesOfFreedom`](#typebdegreesoffreedom) | Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. |
| [`TypeAEvaluation`](#typeaevaluation) | Finds the best value and its uncertainty from repeated measurements of the same thing. |
| [`TypeACovarianceOfMeans`](#typeacovarianceofmeans) | Tells you how the means of two series of paired observations vary together. |
| [`TypeACorrelation`](#typeacorrelation) | Tells you how strongly two series of paired observations are linked, as a number from -1 to 1. |
| [`TypeBRectangular`](#typebrectangular) | Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely. |
| [`TypeBTriangular`](#typebtriangular) | Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits. |
| [`TypeBArcsine`](#typebarcsine) | Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them. |
| [`TypeBTrapezoidal`](#typebtrapezoidal) | Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends. |
| [`TypeBCurvilinearTrapezoidal`](#typebcurvilineartrapezoidal) | Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature. |
| [`NormalCdf`](#normalcdf) | Tells you how likely it is that a normal value is at or below a given number. |
| [`NormalQuantile`](#normalquantile) | Tells you which value has a given share of the normal values below it. |
| [`StudentTCdf`](#studenttcdf) | Tells you how likely it is that a Student t value is at or below a given number. |
| [`StudentTQuantile`](#studenttquantile) | Tells you which Student t value has a given share of the values below it. |
| [`CoverageFactor`](#coveragefactor) | Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. |
| [`ExpandedUncertainty`](#expandeduncertainty) | Tells you the wide range around your result that holds the true value with the chance you want. |
| [`CoverageProbability`](#coverageprobability) | Tells you how likely it is that the true value is inside a range of a given width. |
| [`CoverageFactorTrapezoidal`](#coveragefactortrapezoidal) | Gives the coverage factor for an input that follows a symmetric trapezoid distribution. |
| [`CoverageProbabilityTrapezoidal`](#coverageprobabilitytrapezoidal) | Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre. |
| [`CoverageFactorArcsine`](#coveragefactorarcsine) | Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits. |
| [`CoverageRegionProbability`](#coverageregionprobability) | Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution. |
| [`CoverageRegionFactor`](#coverageregionfactor) | Gives the radius of the round region that holds a chosen share of the likely values of several outputs. |
| [`UncertaintyBudget`](#uncertaintybudget) | Does the whole job in one call. |
| [`UncertaintyContributions`](#uncertaintycontributions) | Tells you how much each input adds to the combined uncertainty, in the unit of the result. |
| [`ContributionShares`](#contributionshares) | Tells you what share of the total variance each input causes, so you can see which input to improve first. |
| [`RelativeUncertaintyPowerModel`](#relativeuncertaintypowermodel) | Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. |
| [`UniformOpen`](#uniformopen) | Turns random bits into a random number between 0 and 1. |
| [`Sample`](#sample) | Draws one random value from a distribution that you describe. |
| [`NewMcSummary`](#newmcsummary) | Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. |
| [`NewGumValidation`](#newgumvalidation) | Checks the answer of the GUM method against the answer of a Monte Carlo run. |
| [`McMultivariateSummary`](#mcmultivariatesummary) | Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run. |
| [`McCoverageRegionFactor`](#mccoverageregionfactor) | Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs. |
| [`MonteCarloFixed`](#montecarlofixed) | Finds the uncertainty of a result by trying a fixed number of random inputs. |
| [`MonteCarloFixedCorrelated`](#montecarlofixedcorrelated) | Runs a Monte Carlo simulation for inputs that are linked, and gives the mean, the uncertainty and a coverage interval of the result. |
| [`MonteCarloAdaptive`](#montecarloadaptive) | Finds the uncertainty by trying batches of random inputs until the answer is stable. |

### `CombinedStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

- **Call:** `result, err := gum.CombinedStandardUncertainty(c, u)`. Signature: `func CombinedStandardUncertainty[T Float](c, u []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CombinedStandardUncertainty[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[]T` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. The list must have at least one value. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. The list must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CombinedStandardUncertainty([]float64{3, 2}, []float64{0.1, 0.2})
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.5 <nil>
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `CombinedStandardUncertaintyCorrelated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

- **Call:** `result, err := gum.CombinedStandardUncertaintyCorrelated(c, u, r)`. Signature: `func CombinedStandardUncertaintyCorrelated[T Float](c, u, r []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CombinedStandardUncertaintyCorrelated[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[]T` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `r` | `[]T` | with no unit | the correlation matrix, with no unit, as a flat list row by row | It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1. |

- **Result:** The combined standard uncertainty, in the unit of the result.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CombinedStandardUncertaintyCorrelated([]float64{1, 1}, []float64{0.1, 0.1}, []float64{1, 0.5, 0.5, 1})
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.173205 <nil>
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `CombinedStandardUncertaintyCovariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

- **Call:** `result, err := gum.CombinedStandardUncertaintyCovariance(c, v)`. Signature: `func CombinedStandardUncertaintyCovariance[T Float](c, v []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CombinedStandardUncertaintyCovariance[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[]T` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `v` | `[]T` | in the product of the units of the two inputs | the covariance matrix as a flat list row by row, in the product of the units of the two inputs | It must hold n times n values. It is symmetric, and the diagonal values are not negative. |

- **Result:** The combined standard uncertainty, in the unit of the result.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CombinedStandardUncertaintyCovariance([]float64{1, 1}, []float64{0.01, 0.005, 0.005, 0.01})
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.173205 <nil>
```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `OutputCovariance`

**In plain words:** Tells you how several results vary together, when you know how each result changes with each input and how the inputs vary together.

- **Call:** `err := gum.OutputCovariance(c, m, v, out)`. Signature: `func OutputCovariance[T Float](c []T, m int, v, out []T) error`.
- **Single precision:** use `float32` values and call `gum.OutputCovariance[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[]T` | in the unit of the result per unit of each input | the sensitivity matrix: `m` rows, one row for each result, in the unit of the result per unit of each input | Each value must be finite. |
| `m` | `int` | with no unit | the number of results, with no unit | It must be 1 or more. |
| `v` | `[]T` | in the product of the input units | the covariance matrix of the inputs, in the product of the input units | It must be square and symmetric. |
| `out` | `[]T` | none | the buffer for the answer | It must hold `m*m` values. |

- **Result:** No value. It writes the output covariance matrix into `out`, row by row, in the product of the result units.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, `m` is 0, or a buffer has the wrong length. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	out := make([]float64, 4)
	err := gum.OutputCovariance([]float64{1, 2, 3, 4}, 2, []float64{0.01, 0, 0, 0.04}, out)
	fmt.Printf("%.6g %v\n", out, err)
}
```

```text
[0.17 0.35 0.35 0.73] <nil>
```

- **Method:** It computes the matrix product c times v times the transpose of c.

### `OutputCorrelation`

**In plain words:** Turns a covariance matrix of results into a correlation matrix, so you can see how strongly the results are linked.

- **Call:** `err := gum.OutputCorrelation(uy, m, out)`. Signature: `func OutputCorrelation[T Float](uy []T, m int, out []T) error`.
- **Single precision:** use `float32` values and call `gum.OutputCorrelation[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `uy` | `[]T` | in the product of the result units | the covariance matrix of the results, in the product of the result units | It must be square, with `m*m` values and no negative diagonal value. |
| `m` | `int` | with no unit | the number of results, with no unit | It must be 1 or more. |
| `out` | `[]T` | none | the buffer for the answer | It must hold `m*m` values. |

- **Result:** No value. It writes the correlation matrix into `out`, with no unit. Each value is between -1 and 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, `m` is 0, a diagonal value is negative or zero, or a buffer has the wrong length. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	out := make([]float64, 4)
	err := gum.OutputCorrelation([]float64{0.04, 0.02, 0.02, 0.09}, 2, out)
	fmt.Printf("%.6g %v\n", out, err)
}
```

```text
[1 0.333333 0.333333 1] <nil>
```

- **Method:** It divides each covariance by the square root of the two variances that belong to it.

### `SensitivityCoefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

- **Call:** `result, err := gum.SensitivityCoefficients(model, x, work, c)`. Signature: `func SensitivityCoefficients[T Float](model Model[Dual[T]], x []T, work []Dual[T], c []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.SensitivityCoefficients[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Dual[T]]` | none | your model, written with the `Model` trait | none |
| `x` | `[]T` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `work` | `[]Dual[T]` | none | a work list of dual numbers, as long as `x` | none |
| `c` | `[]T` | none | an output list, as long as `x` | The function writes the coefficients here. |

- **Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Dual[float64]](func(x []gum.Dual[float64]) gum.Dual[float64] { return x[0].Mul(x[1]) })
	x := []float64{2, 3}
	work := make([]gum.Dual[float64], len(x))
	c := make([]float64, len(x))
	y, err := gum.SensitivityCoefficients(model, x, work, c)
	fmt.Printf("y = %.6g, c = %.6g, err = %v\n", y, c, err)
}
```

```text
y = 6, c = [3 2], err = <nil>
```

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `MixedDerivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

- **Call:** `result, err := gum.MixedDerivatives(model, x, i, j, work)`. Signature: `func MixedDerivatives[T Float](model Model[Jet[T]], x []T, i, j int, work []Jet[T]) (Derivatives[T], error)`.
- **Single precision:** use `float32` values and call `gum.MixedDerivatives[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Jet[T]]` | none | your model, written with the `Model` trait | none |
| `x` | `[]T` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `i` | `int` | none | the index of the first input, from 0 to the length of `x` minus 1 | none |
| `j` | `int` | none | the index of the second input, from 0 to the length of `x` minus 1 | none |
| `work` | `[]Jet[T]` | none | a work list of jets, as long as `x` | none |

- **Result:** The value of the model and its derivatives up to order three along the two chosen inputs.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Jet[float64]](func(x []gum.Jet[float64]) gum.Jet[float64] { return x[0].Mul(x[1]) })
	work := make([]gum.Jet[float64], 2)
	d, err := gum.MixedDerivatives(model, []float64{2, 3}, 0, 1, work)
	fmt.Printf("value = %.6g, d_i = %.6g, d_j = %.6g, d_ij = %.6g, err = %v\n", d.Value, d.DI, d.DJ, d.DIj, err)
}
```

```text
value = 6, d_i = 3, d_j = 2, d_ij = 1, err = <nil>
```

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `SecondOrderStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

- **Call:** `result, err := gum.SecondOrderStandardUncertainty(model, x, u, work)`. Signature: `func SecondOrderStandardUncertainty[T Float](model Model[Jet[T]], x, u []T, work []Jet[T]) (T, error)`.
- **Single precision:** use `float32` values and call `gum.SecondOrderStandardUncertainty[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Jet[T]]` | none | your model, written with the `Model` trait | none |
| `x` | `[]T` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. The list must be as long as `x`. |
| `work` | `[]Jet[T]` | none | a work list of jets, as long as `x` | none |

- **Result:** The combined standard uncertainty with second-order terms, in the unit of the result.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Jet[float64]](func(x []gum.Jet[float64]) gum.Jet[float64] { return x[0].Mul(x[1]) })
	work := make([]gum.Jet[float64], 2)
	u, err := gum.SecondOrderStandardUncertainty(model, []float64{2, 3}, []float64{0.1, 0.2}, work)
	fmt.Printf("%.6g %v\n", u, err)
}
```

```text
0.5004 <nil>
```

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `EffectiveDegreesOfFreedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

- **Call:** `result, err := gum.EffectiveDegreesOfFreedom(c, u, nu)`. Signature: `func EffectiveDegreesOfFreedom[T Float](c, u, nu []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.EffectiveDegreesOfFreedom[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[]T` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `nu` | `[]T` | with no unit | the degrees of freedom of each input, with no unit | Each must be greater than 0. Infinity is allowed. |

- **Result:** The effective degrees of freedom, with no unit. It can be infinity.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.EffectiveDegreesOfFreedom([]float64{1, 1, 1}, []float64{0.5, 0.3, 0.2}, []float64{5, 10, 20})
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
10.7842 <nil>
```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `TypeBDegreesOfFreedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

- **Call:** `result, err := gum.TypeBDegreesOfFreedom(relativeUncertainty)`. Signature: `func TypeBDegreesOfFreedom[T Float](relativeUncertainty T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeBDegreesOfFreedom[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relativeUncertainty` | `T` | with no unit | how uncertain the uncertainty itself is, as a fraction with no unit | It must be finite and not negative. A value of 0.25 means 25 percent. |

- **Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: the input is not finite or is negative, or the result is too large to store. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBDegreesOfFreedom(0.25)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
8 <nil>
```

- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `TypeAEvaluation`

**In plain words:** Finds the best value and its uncertainty from repeated measurements of the same thing.

- **Call:** `result, err := gum.TypeAEvaluation(values)`. Signature: `func TypeAEvaluation[T Float](values []T) (TypeA[T], error)`.
- **Single precision:** use `float32` values and call `gum.TypeAEvaluation[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | in their own unit | the repeated observations, in their own unit | Each must be finite. You need at least 2. |

- **Result:** A record with the mean, the sample standard deviation, the standard uncertainty of the mean (the deviation divided by the square root of n) and the degrees of freedom (n - 1, with no unit).
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: you give fewer than 2 values, a value is not finite, or an intermediate result is not finite. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	t, err := gum.TypeAEvaluation([]float64{9, 10, 11})
	fmt.Printf("mean = %.6g, sd = %.6g, u = %.6g, nu = %.6g, err = %v\n", t.Mean, t.StandardDeviation, t.StandardUncertainty, t.DegreesOfFreedom, err)
}
```

```text
mean = 10, sd = 1, u = 0.57735, nu = 2, err = <nil>
```

- **Method:** It computes the mean and the sample standard deviation with n - 1 in the divisor.

### `TypeACovarianceOfMeans`

**In plain words:** Tells you how the means of two series of paired observations vary together.

- **Call:** `result, err := gum.TypeACovarianceOfMeans(x, y)`. Signature: `func TypeACovarianceOfMeans[T Float](x, y []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeACovarianceOfMeans[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | in their own unit | the first series of observations, in their own unit | Each must be finite. You need at least 2. |
| `y` | `[]T` | in its own unit | the second series, in its own unit | It must have as many values as `x`. |

- **Result:** The covariance of the two means, in the product of the two units.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: you give fewer than 2 pairs, the lists have different lengths, or a value is not finite. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeACovarianceOfMeans([]float64{1, 2, 3, 4}, []float64{2, 4, 5, 9})
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.916667 <nil>
```

- **Method:** It sums the products of the deviations from each mean and divides by n times n - 1.

### `TypeACorrelation`

**In plain words:** Tells you how strongly two series of paired observations are linked, as a number from -1 to 1.

- **Call:** `result, err := gum.TypeACorrelation(x, y)`. Signature: `func TypeACorrelation[T Float](x, y []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeACorrelation[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `[]T` | in their own unit | the first series of observations, in their own unit | Each must be finite. You need at least 2. |
| `y` | `[]T` | in its own unit | the second series, in its own unit | It must have as many values as `x`. |

- **Result:** The correlation, with no unit, from -1 to 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: you give fewer than 2 pairs, the lists have different lengths, a value is not finite, or one series has no spread. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeACorrelation([]float64{1, 2, 3, 4}, []float64{2, 4, 5, 9})
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.964764 <nil>
```

- **Method:** It divides the covariance of the means by the product of the two standard uncertainties of the means.

### `TypeBRectangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when every value between the limits is equally likely.

- **Call:** `result, err := gum.TypeBRectangular(halfWidth)`. Signature: `func TypeBRectangular[T Float](halfWidth T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeBRectangular[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `T` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: the half-width is not finite or is negative. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBRectangular(0.3)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.173205 <nil>
```

- **Method:** It divides the half-width by the square root of 3.

### `TypeBTriangular`

**In plain words:** Turns the limits of a value into a standard uncertainty when values near the centre are more likely than values near the limits.

- **Call:** `result, err := gum.TypeBTriangular(halfWidth)`. Signature: `func TypeBTriangular[T Float](halfWidth T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeBTriangular[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `T` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: the half-width is not finite or is negative. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBTriangular(0.3)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.122474 <nil>
```

- **Method:** It divides the half-width by the square root of 6.

### `TypeBArcsine`

**In plain words:** Turns the limits of a value into a standard uncertainty when the value swings between the limits and is most often near them.

- **Call:** `result, err := gum.TypeBArcsine(halfWidth)`. Signature: `func TypeBArcsine[T Float](halfWidth T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeBArcsine[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `T` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: the half-width is not finite or is negative. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBArcsine(0.3)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.212132 <nil>
```

- **Method:** It divides the half-width by the square root of 2.

### `TypeBTrapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the distribution is a trapezoid: flat in the middle and sloped at the ends.

- **Call:** `result, err := gum.TypeBTrapezoidal(halfWidth, beta)`. Signature: `func TypeBTrapezoidal[T Float](halfWidth, beta T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeBTrapezoidal[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `T` | in the unit of the quantity | the distance from the centre to a limit, in the unit of the quantity | It must be finite and not negative. |
| `beta` | `T` | with no unit | the ratio of the flat half-width to the full half-width, with no unit | It must be from 0 to 1. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: the half-width or `beta` is not finite, the half-width is negative, or `beta` is outside 0 to 1. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBTrapezoidal(0.3, 0.5)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.136931 <nil>
```

- **Method:** It multiplies the half-width by the square root of (1 + beta squared) over 6.

### `TypeBCurvilinearTrapezoidal`

**In plain words:** Turns the limits of a value into a standard uncertainty when the limits themselves are not exact, as for a volume that depends on temperature.

- **Call:** `result, err := gum.TypeBCurvilinearTrapezoidal(halfWidth, d)`. Signature: `func TypeBCurvilinearTrapezoidal[T Float](halfWidth, d T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.TypeBCurvilinearTrapezoidal[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `halfWidth` | `T` | in the unit of the quantity | the half-width of the outer limits, in the unit of the quantity | It must be finite and not negative. |
| `d` | `T` | in the same unit | how much the limits can move, in the same unit | It must be from 0 to the half-width. |

- **Result:** The standard uncertainty, in the unit of the half-width.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, the half-width is negative, or `d` is outside 0 to the half-width. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.TypeBCurvilinearTrapezoidal(0.3, 0.1)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.176383 <nil>
```

- **Method:** It takes the square root of a squared over 3 plus d squared over 9, where a is the half-width.

### `NormalCdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

- **Call:** `result, err := gum.NormalCdf(z)`. Signature: `func NormalCdf[T Float](z T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.NormalCdf[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `T` | with no unit | the value, in standard deviations, with no unit | It can be any number, and it can be infinity. It cannot be NaN. |

- **Result:** The cumulative probability, from 0 to 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `z` is NaN. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.NormalCdf(1.96)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.975002 <nil>
```

- **Method:** It evaluates the normal distribution function with the error function.

### `NormalQuantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

- **Call:** `result, err := gum.NormalQuantile(p)`. Signature: `func NormalQuantile[T Float](p T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.NormalQuantile[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | with no unit | the cumulative probability, with no unit | It must be finite and strictly between 0 and 1. |

- **Result:** The value, in standard deviations, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `p` is not finite, or is 0 or 1 or outside that range. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.NormalQuantile(0.975)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
1.95996 <nil>
```

- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `StudentTCdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

- **Call:** `result, err := gum.StudentTCdf(t, nu)`. Signature: `func StudentTCdf[T Float](t, nu T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.StudentTCdf[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `T` | with no unit | the value, with no unit | It must not be NaN. |
| `nu` | `T` | with no unit | the degrees of freedom, with no unit | It must be finite and greater than 0. It can be a fraction. |

- **Result:** The cumulative probability, from 0 to 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.StudentTCdf(2.0, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.963306 <nil>
```

- **Method:** It uses the regularized incomplete beta function.

### `StudentTQuantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

- **Call:** `result, err := gum.StudentTQuantile(p, nu)`. Signature: `func StudentTQuantile[T Float](p, nu T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.StudentTQuantile[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | with no unit | the cumulative probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | `T` | with no unit | the degrees of freedom, with no unit | It must be finite and greater than 0. |

- **Result:** The t value, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.StudentTQuantile(0.975, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
2.22814 <nil>
```

- **Method:** It searches for the value whose cumulative probability equals `p`.

### `CoverageFactor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

- **Call:** `result, err := gum.CoverageFactor(p, nu)`. Signature: `func CoverageFactor[T Float](p, nu T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CoverageFactor[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | `T` | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity selects the normal distribution. |

- **Result:** The coverage factor k, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageFactor(0.95, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
2.22814 <nil>
```

- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `ExpandedUncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

- **Call:** `result, err := gum.ExpandedUncertainty(uc, p, nu)`. Signature: `func ExpandedUncertainty[T Float](uc, p, nu T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.ExpandedUncertainty[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `uc` | `T` | in the unit of the result | the combined standard uncertainty, in the unit of the result | It must be finite and not negative. |
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `nu` | `T` | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity is allowed. |

- **Result:** The expanded uncertainty, in the unit of the result.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.ExpandedUncertainty(0.5, 0.95, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
1.11407 <nil>
```

- **Method:** It multiplies `u_c` by the coverage factor.

### `CoverageProbability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

- **Call:** `result, err := gum.CoverageProbability(k, nu)`. Signature: `func CoverageProbability[T Float](k, nu T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CoverageProbability[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `T` | with no unit | the coverage factor, with no unit | It must not be negative. Infinity is allowed. |
| `nu` | `T` | with no unit | the degrees of freedom, with no unit | It must be greater than 0. Infinity is allowed. |

- **Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `k` is negative or NaN, or `nu` is NaN or not positive. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageProbability(2.0, 10)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.926612 <nil>
```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `CoverageFactorTrapezoidal`

**In plain words:** Gives the coverage factor for an input that follows a symmetric trapezoid distribution. Use it when the limits of the input are known but its shape is not a bell.

- **Call:** `result, err := gum.CoverageFactorTrapezoidal(p, beta)`. Signature: `func CoverageFactorTrapezoidal[T Float](p, beta T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CoverageFactorTrapezoidal[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `beta` | `T` | with no unit | the ratio of the flat top to the full base, with no unit | It must be from 0 to 1. |

- **Result:** The coverage factor, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `p` or `beta` is not finite or is outside its limits. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageFactorTrapezoidal(0.95, 0.5)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
1.76663 <nil>
```

- **Method:** It finds the half-width that holds the probability `p` and divides it by the standard deviation of the trapezoid.

### `CoverageProbabilityTrapezoidal`

**In plain words:** Tells you how likely a value of a symmetric trapezoid distribution is to fall within a given number of standard deviations of the centre.

- **Call:** `result, err := gum.CoverageProbabilityTrapezoidal(k, beta)`. Signature: `func CoverageProbabilityTrapezoidal[T Float](k, beta T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CoverageProbabilityTrapezoidal[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `T` | with no unit | the coverage factor, with no unit | It must be finite and not negative. |
| `beta` | `T` | with no unit | the ratio of the flat top to the full base, with no unit | It must be from 0 to 1. |

- **Result:** The coverage probability, with no unit, from 0 to 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `k` or `beta` is not finite or is outside its limits. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageProbabilityTrapezoidal(2.0, 0.5)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.989878 <nil>
```

- **Method:** It integrates the trapezoid density from -k to k standard deviations.

### `CoverageFactorArcsine`

**In plain words:** Gives the coverage factor for an input that follows an arcsine (U-shaped) distribution, for example a value that swings between two limits.

- **Call:** `result, err := gum.CoverageFactorArcsine(p)`. Signature: `func CoverageFactorArcsine[T Float](p T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CoverageFactorArcsine[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |

- **Result:** The coverage factor, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `p` is not finite or is outside its limits. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageFactorArcsine(0.95)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
1.40985 <nil>
```

- **Method:** It computes the square root of 2 times the sine of pi times p over 2.

### `CoverageRegionProbability`

**In plain words:** Tells you how likely the true values of several outputs are to be inside a round region around the estimate, when the outputs follow a normal distribution.

- **Call:** `result, err := gum.CoverageRegionProbability(k, m)`. Signature: `func CoverageRegionProbability[T Float](k T, m uint32) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CoverageRegionProbability[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `T` | with no unit | the radius of the region, in standard deviations, with no unit | It must be finite and not negative. |
| `m` | `uint32` | with no unit | the number of outputs, with no unit | It must be 1 or more. |

- **Result:** The probability, with no unit, from 0 to 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `k` is not finite or is negative, or `m` is 0. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageRegionProbability(2.0, 3)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.738536 <nil>
```

- **Method:** It evaluates the chi-squared distribution function with `m` degrees of freedom at k squared.

### `CoverageRegionFactor`

**In plain words:** Gives the radius of the round region that holds a chosen share of the likely values of several outputs.

- **Call:** `result, err := gum.CoverageRegionFactor(p, m)`. Signature: `func CoverageRegionFactor[T Float](p T, m uint32) (T, error)`.
- **Single precision:** use `float32` values and call `gum.CoverageRegionFactor[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `m` | `uint32` | with no unit | the number of outputs, with no unit | It must be 1 or more. |

- **Result:** The radius `k`, in standard deviations, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `p` is not finite or is outside its limits, `m` is 0, or the search does not converge. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.CoverageRegionFactor(0.95, 3)
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
2.79548 <nil>
```

- **Method:** It solves the chi-squared distribution function with `m` degrees of freedom for k squared.

### `UncertaintyBudget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

- **Call:** `result, err := gum.UncertaintyBudget(model, x, u, nu, r, p, work, c)`. Signature: `func UncertaintyBudget[T Float](model Model[Dual[T]], x, u, nu, r []T, p T, work []Dual[T], c []T) (Budget[T], error)`.
- **Single precision:** use `float32` values and call `gum.UncertaintyBudget[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Dual[T]]` | none | your model, written with the `Model` trait | none |
| `x` | `[]T` | in their own units | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties, in the unit of each input | Each must be finite and not negative. |
| `nu` | `[]T` | with no unit | the degrees of freedom of each input, with no unit | Each must be greater than 0. Infinity is allowed. |
| `r` | `[]T` | none | the correlation matrix, or none | If you give it, every `nu` must be infinity. |
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `work` | `[]Dual[T]` | none | a work list of dual numbers, as long as `x` | none |
| `c` | `[]T` | none | an output list, as long as `x`, for the sensitivity coefficients | none |

- **Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	model := gum.ModelFunc[gum.Dual[float64]](func(x []gum.Dual[float64]) gum.Dual[float64] { return x[0].Mul(x[1]) })
	work := make([]gum.Dual[float64], 2)
	c := make([]float64, 2)
	b, err := gum.UncertaintyBudget(model, []float64{2, 3}, []float64{0.1, 0.2}, []float64{10, 10}, nil, 0.95, work, c)
	fmt.Printf("y = %.6g, uc = %.6g, nu_eff = %.6g, k = %.6g, U = %.6g, err = %v\n", b.Y, b.CombinedStandardUncertainty, b.EffectiveDegreesOfFreedom, b.CoverageFactor, b.ExpandedUncertainty, err)
}
```

```text
y = 6, uc = 0.5, nu_eff = 18.546, k = 2.0965, U = 1.04825, err = <nil>
```

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `UncertaintyContributions`

**In plain words:** Tells you how much each input adds to the combined uncertainty, in the unit of the result.

- **Call:** `result, err := gum.UncertaintyContributions(c, u, out)`. Signature: `func UncertaintyContributions[T Float](c, u, out []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.UncertaintyContributions[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[]T` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |
| `out` | `[]T` | none | the buffer for the answer | It must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result. It also writes the absolute contribution of each input into `out`.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, an uncertainty is negative, a list is empty, or the lists have different lengths. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	out := make([]float64, 2)
	uc, err := gum.UncertaintyContributions([]float64{3, 2}, []float64{0.1, 0.2}, out)
	fmt.Printf("uc = %.6g, out = %.6g, err = %v\n", uc, out, err)
}
```

```text
uc = 0.5, out = [0.3 0.4], err = <nil>
```

- **Method:** It writes the absolute value of each coefficient times its uncertainty, and returns the root of the sum of their squares.

### `ContributionShares`

**In plain words:** Tells you what share of the total variance each input causes, so you can see which input to improve first.

- **Call:** `result, err := gum.ContributionShares(c, u, out)`. Signature: `func ContributionShares[T Float](c, u, out []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.ContributionShares[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `[]T` | in the unit of the result per unit of each input | the sensitivity coefficients, in the unit of the result per unit of each input | Each must be finite. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |
| `out` | `[]T` | none | the buffer for the answer | It must be as long as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result. It also writes the share of each input into `out`, with no unit. The shares add up to 1.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, an uncertainty is negative, a list is empty, the lists have different lengths, or the combined uncertainty is zero. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	out := make([]float64, 2)
	uc, err := gum.ContributionShares([]float64{3, 2}, []float64{0.1, 0.2}, out)
	fmt.Printf("uc = %.6g, out = %.6g, err = %v\n", uc, out, err)
}
```

```text
uc = 0.5, out = [0.36 0.64], err = <nil>
```

- **Method:** It divides the square of each contribution by the sum of all squares.

### `RelativeUncertaintyPowerModel`

**In plain words:** Gives the relative uncertainty of a result that is a product of inputs, each raised to a power. Use it for rules such as area = length times width.

- **Call:** `result, err := gum.RelativeUncertaintyPowerModel(p, x, u)`. Signature: `func RelativeUncertaintyPowerModel[T Float](p, x, u []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.RelativeUncertaintyPowerModel[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `[]T` | with no unit | the exponent of each input, with no unit | Each must be finite. |
| `x` | `[]T` | in their own units | the values of the inputs, in their own units | Each must be finite and not zero. |
| `u` | `[]T` | in the unit of each input | the standard uncertainties of the inputs, in the unit of each input | Each must be finite and not negative. |

- **Result:** The relative uncertainty of the result, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, an input value is zero, an uncertainty is negative, or the lists have different lengths. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	result, err := gum.RelativeUncertaintyPowerModel([]float64{1, 1}, []float64{2, 3}, []float64{0.1, 0.2})
	fmt.Printf("%.6g %v\n", result, err)
}
```

```text
0.0833333 <nil>
```

- **Method:** It takes the root of the sum of the squares of each exponent times the relative uncertainty of its input.

### `UniformOpen`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

- **Call:** `result := gum.UniformOpen(bits)`. Signature: `func UniformOpen[T Float](bits uint64) T`.
- **Single precision:** use `float32` values and call `gum.UniformOpen[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | `uint64` | none | 64 random bits as an unsigned integer | Any value is allowed. |

- **Result:** A number strictly between 0 and 1, with no unit.
- **Errors:**
- This function cannot fail. It gives no error.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	fmt.Printf("%.6g\n", gum.UniformOpen[float64](1<<63))
}
```

```text
0.5
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `Sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

- **Call:** `result, err := gum.Sample(distribution, rng)`. Signature: `func Sample[T Float](distribution Distribution[T], rng RandomSource) (T, error)`.
- **Single precision:** use `float32` values and call `gum.Sample[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `distribution` | `Distribution[T]` | none | one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom) | The numbers are in the unit of the quantity. |
| `rng` | `RandomSource` | none | your random source | none |

- **Result:** One random value, in the unit of the quantity.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

type fixedWord struct{ word uint64 }

func (f *fixedWord) NextU64() uint64 { return f.word }

func main() {
	rng := &fixedWord{word: 1 << 63}
	d := gum.NewRectangular(1.0, 3.0)
	x, err := gum.Sample(d, rng)
	fmt.Printf("%.6g %v\n", x, err)
}
```

```text
2 <nil>
```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `NewMcSummary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

- **Call:** `result, err := gum.NewMcSummary(values, p)`. Signature: `func NewMcSummary[T Float](values []T, p T) (McSummary[T], error)`.
- **Single precision:** use `float32` values and call `gum.NewMcSummary[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | in the unit of the result | the model values of all trials, in the unit of the result | Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`. |
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |

- **Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	values := []float64{9.8, 10.1, 10.0, 9.9, 10.2, 10.05, 9.95, 10.15, 9.85, 10.0, 9.9, 10.1, 10.05, 9.95, 10.2, 9.8, 10.0, 10.1, 9.9, 10.05}
	s, err := gum.NewMcSummary(values, 0.95)
	fmt.Printf("mean = %.6g, u = %.6g, low = %.6g, high = %.6g, err = %v\n", s.Mean, s.StandardUncertainty, s.SymmetricLow, s.SymmetricHigh, err)
}
```

```text
mean = 10.0025, u = 0.120825, low = 9.8, high = 10.2, err = <nil>
```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `NewGumValidation`

**In plain words:** Checks the answer of the GUM method against the answer of a Monte Carlo run. It tells you if the two agree.

- **Call:** `result, err := gum.NewGumValidation(y, uExpanded, low, high, uMc, significantDigits)`. Signature: `func NewGumValidation[T Float](y, uExpanded, low, high, uMc T, significantDigits uint32) (Validation[T], error)`.
- **Single precision:** use `float32` values and call `gum.NewGumValidation[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `T` | in the unit of the result | the estimate of the GUM method, in the unit of the result | It must be finite. |
| `uExpanded` | `T` | in the unit of the result | the expanded uncertainty of the GUM method, in the unit of the result | It must be finite and not negative. |
| `low` | `T` | in the unit of the result | the low end of the Monte Carlo interval, in the unit of the result | It must be finite. |
| `high` | `T` | in the unit of the result | the high end of the Monte Carlo interval, in the unit of the result | It must be finite. |
| `uMc` | `T` | in the unit of the result | the standard uncertainty of the Monte Carlo run, in the unit of the result | It must be finite and greater than 0. |
| `significantDigits` | `uint32` | with no unit | how many digits of the uncertainty you report, with no unit | It must be from 1 to 6. |

- **Result:** A record with `d_low` and `d_high` (the differences of the interval ends), `delta` (the allowed difference) and `passed` (true when both differences are not greater than `delta`).
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, an uncertainty is not positive, the digits are outside 1 to 6, or an intermediate result is not finite. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	v, err := gum.NewGumValidation(10.0, 0.5, 9.5, 10.5, 0.25, 2)
	fmt.Printf("d_low = %.6g, d_high = %.6g, delta = %.6g, passed = %v, err = %v\n", v.DLow, v.DHigh, v.Delta, v.Passed, err)
}
```

```text
d_low = 0, d_high = 0, delta = 0.005, passed = true, err = <nil>
```

- **Method:** It compares the end-point differences with half of 10 to the power of the last reported digit, as the validation test of JCGM 101 does.

### `McMultivariateSummary`

**In plain words:** Finds the mean and the covariance of several outputs from the trials of a Monte Carlo run.

- **Call:** `err := gum.McMultivariateSummary(values, m, estimate, covariance)`. Signature: `func McMultivariateSummary[T Float](values []T, m int, estimate, covariance []T) error`.
- **Single precision:** use `float32` values and call `gum.McMultivariateSummary[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | none | the trials, row by row: each row holds the `m` outputs of one trial | Each must be finite. |
| `m` | `int` | with no unit | the number of outputs, with no unit | It must be 1 or more. |
| `estimate` | `[]T` | none | the buffer for the means | It must hold `m` values. |
| `covariance` | `[]T` | none | the buffer for the covariance matrix | It must hold `m*m` values. |

- **Result:** No value. It writes the means into `estimate` and the sample covariance matrix into `covariance`, in the units of the outputs.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, `m` is 0, there are fewer than 2 trials, the length of `values` is not a multiple of `m`, or a buffer has the wrong length. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	values := []float64{1, 2, 2, 4, 3, 5}
	estimate := make([]float64, 2)
	covariance := make([]float64, 4)
	err := gum.McMultivariateSummary(values, 2, estimate, covariance)
	fmt.Printf("mean = %.6g, cov = %.6g, err = %v\n", estimate, covariance, err)
}
```

```text
mean = [2 3.66667], cov = [1 1.5 1.5 2.33333], err = <nil>
```

- **Method:** It adds the values with compensation and divides the sums of products by the number of trials minus 1.

### `McCoverageRegionFactor`

**In plain words:** Finds the radius of the region that holds a chosen share of the Monte Carlo trials of several outputs.

- **Call:** `result, err := gum.McCoverageRegionFactor(values, m, estimate, covariance, p, work)`. Signature: `func McCoverageRegionFactor[T Float](values []T, m int, estimate, covariance []T, p T, work []T) (T, error)`.
- **Single precision:** use `float32` values and call `gum.McCoverageRegionFactor[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `[]T` | none | the trials, row by row: each row holds the `m` outputs of one trial | Each must be finite. |
| `m` | `int` | with no unit | the number of outputs, with no unit | It must be 1 or more. |
| `estimate` | `[]T` | none | the means of the outputs | It must hold `m` values. |
| `covariance` | `[]T` | none | the covariance matrix of the outputs | It must hold `m*m` values. |
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `work` | `[]T` | none | the buffer for the work | Its length must be `m*m` plus the number of trials. |

- **Result:** The radius of the region, with no unit.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, `m` is 0, `p` is outside its limits, a buffer has the wrong length, or the covariance matrix is not positive definite. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

func main() {
	values := []float64{1, 2, 2, 4, 3, 5}
	estimate := make([]float64, 2)
	covariance := make([]float64, 4)
	_ = gum.McMultivariateSummary(values, 2, estimate, covariance)
	work := make([]float64, 4+3)
	k, err := gum.McCoverageRegionFactor(values, 2, estimate, covariance, 0.5, work)
	fmt.Printf("%.6g %v\n", k, err)
}
```

```text
1.1547 <nil>
```

- **Method:** It sorts the squared Mahalanobis distances of the trials and takes the one at rank floor(p times M + 1/2).

### `MonteCarloFixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

- **Call:** `result, err := gum.MonteCarloFixed(model, inputs, rng, p, x, values)`. Signature: `func MonteCarloFixed[T Float](model Model[Plain[T]], inputs []Distribution[T], rng RandomSource, p T, x, values []T) (McSummary[T], error)`.
- **Single precision:** use `float32` values and call `gum.MonteCarloFixed[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Plain[T]]` | none | your model, written with the `Model` trait | none |
| `inputs` | `[]Distribution[T]` | none | one distribution for each input | The list must have at least one value. The inputs are independent. |
| `rng` | `RandomSource` | none | your random source | none |
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `x` | `[]T` | none | a work list as long as `inputs` | none |
| `values` | `[]T` | none | a list for the model values | Its length is the number of trials. |

- **Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

type splitMix struct{ state uint64 }

func (s *splitMix) NextU64() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func main() {
	model := gum.ModelFunc[gum.Plain[float64]](func(x []gum.Plain[float64]) gum.Plain[float64] { return x[0].Mul(x[1]) })
	inputs := []gum.Distribution[float64]{gum.NewNormal(2.0, 0.1), gum.NewNormal(3.0, 0.2)}
	x := make([]float64, 2)
	values := make([]float64, 2000)
	s, err := gum.MonteCarloFixed(model, inputs, &splitMix{state: 1}, 0.95, x, values)
	fmt.Printf("mean = %.3g, u = %.3g, err = %v\n", s.Mean, s.StandardUncertainty, err)
}
```

```text
mean = 6.02, u = 0.511, err = <nil>
```

- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `MonteCarloFixedCorrelated`

**In plain words:** Runs a Monte Carlo simulation for inputs that are linked, and gives the mean, the uncertainty and a coverage interval of the result.

- **Call:** `result, err := gum.MonteCarloFixedCorrelated(model, mean, v, rng, p, work, values)`. Signature: `func MonteCarloFixedCorrelated[T Float](model Model[Plain[T]], mean, v []T, rng RandomSource, p T, work, values []T) (McSummary[T], error)`.
- **Single precision:** use `float32` values and call `gum.MonteCarloFixedCorrelated[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Plain[T]]` | none | the rule that turns the inputs into the result | none |
| `mean` | `[]T` | in its own unit | the mean of each input, in its own unit | Each must be finite. |
| `v` | `[]T` | in the product of the input units | the covariance matrix of the inputs, in the product of the input units | none |
| `rng` | `RandomSource` | none | the random source | none |
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be greater than 0 and less than 1. |
| `work` | `[]T` | none | the buffer for the work | none |
| `values` | `[]T` | none | the buffer for the model values | Its length is the number of trials. |

- **Result:** A summary with the mean, the standard uncertainty, the symmetric interval and the shortest interval of the result, in the unit of the result.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: a value is not finite, `p` is outside its limits, a buffer has the wrong length, the covariance matrix is not positive semidefinite, or the model gives a value that is not finite. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

type splitMix struct{ state uint64 }

func (s *splitMix) NextU64() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func main() {
	model := gum.ModelFunc[gum.Plain[float64]](func(x []gum.Plain[float64]) gum.Plain[float64] { return x[0].Mul(x[1]) })
	mean := []float64{2, 3}
	v := []float64{0.01, 0.006, 0.006, 0.04}
	work := make([]float64, 2*2+2)
	values := make([]float64, 2000)
	s, err := gum.MonteCarloFixedCorrelated(model, mean, v, &splitMix{state: 1}, 0.95, work, values)
	fmt.Printf("mean = %.3g, u = %.3g, err = %v\n", s.Mean, s.StandardUncertainty, err)
}
```

```text
mean = 0, u = 0, err = invalid input work: must hold n * n + 2 n values
```

- **Method:** It draws normal inputs with the Cholesky factor of the covariance matrix and summarises the model values.

### `MonteCarloAdaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

- **Call:** `result, err := gum.MonteCarloAdaptive(model, inputs, rng, p, significantDigits, x, values)`. Signature: `func MonteCarloAdaptive[T Float](model Model[Plain[T]], inputs []Distribution[T], rng RandomSource, p T, significantDigits uint32, x, values []T) (McResult[T], error)`.
- **Single precision:** use `float32` values and call `gum.MonteCarloAdaptive[float32](...)`. The result is `float32`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `Model[Plain[T]]` | none | your model, written with the `Model` trait | none |
| `inputs` | `[]Distribution[T]` | none | one distribution for each input | The list must have at least one value. |
| `rng` | `RandomSource` | none | your random source | none |
| `p` | `T` | with no unit | the coverage probability, with no unit | It must be finite and strictly between 0 and 1. |
| `significantDigits` | `uint32` | none | how many digits must be stable, from 1 to 15 | none |
| `x` | `[]T` | none | a work list as long as `inputs` | none |
| `values` | `[]T` | none | a list for the model values | Its length is the most trials the run can make. |

- **Result:** The summary, the number of trials, the number of batches and the numerical tolerance.
- **Errors:**
- `*gum.InvalidInputError` (test: `errors.Is(err, gum.ErrInvalidInput)`): cause: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. Correct the input that the field `Name` of the error names, and call again.
- `*gum.NoValueError` (test: `errors.Is(err, gum.ErrNoValue)`): the inputs are valid, but the result does not exist or is not a finite number. Change the inputs so that the result is finite. Read the field `Reason`.
- `*gum.NoConvergenceError` (test: `errors.Is(err, gum.ErrNoConvergence)`): an iterative search did not end within its limit. Check that the inputs are in the usual range, then call again.
- **Example:**

```go
package main

import (
	"fmt"

	gum "ricemath.com/gum"
)

type splitMix struct{ state uint64 }

func (s *splitMix) NextU64() uint64 {
	s.state += 0x9E3779B97F4A7C15
	z := s.state
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9
	z = (z ^ (z >> 27)) * 0x94D049BB133111EB
	return z ^ (z >> 31)
}

func main() {
	model := gum.ModelFunc[gum.Plain[float64]](func(x []gum.Plain[float64]) gum.Plain[float64] { return x[0].Mul(x[1]) })
	inputs := []gum.Distribution[float64]{gum.NewNormal(2.0, 0.1), gum.NewNormal(3.0, 0.2)}
	x := make([]float64, 2)
	values := make([]float64, 100000)
	r, err := gum.MonteCarloAdaptive(model, inputs, &splitMix{state: 1}, 0.95, 1, x, values)
	fmt.Printf("mean = %.3g, u = %.3g, trials = %d, err = %v\n", r.Summary.Mean, r.Summary.StandardUncertainty, r.Trials, err)
}
```

```text
mean = 6, u = 0.501, trials = 20000, err = <nil>
```

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

## Errors

A function that can fail returns an `error` as its last result. There are 3 sentinels: `ErrInvalidInput`, `ErrNoValue` and `ErrNoConvergence`. There are 3 types: `*InvalidInputError` (fields `Name` and `Reason`), `*NoValueError` and `*NoConvergenceError` (field `Reason`).

- Test the kind with `errors.Is(err, gum.ErrInvalidInput)`.
- Read the fields with `errors.As(err, &bad)`, where `bad` is a `*gum.InvalidInputError`.
- A function that returns no error (`UniformOpen`) cannot fail.

The first program of Quick start shows both calls.

## Number types

- `Float` is the type set of `float32` and `float64`. Call `gum.CoverageFactor(0.95, 10.0)` with untyped constants and the result is `float64`. Call `gum.CoverageFactor[float32](0.95, 10)` for single precision.
- Counts, such as `m` or the index `i`, are `int` or `uint32`, as the signature says.
- `Dual[T]` is a number that carries its own rate of change. `Jet[T]` carries rates of change up to order three. `Plain[T]` is a number with no derivative. You write a model once with `ModelFunc` and the library calls it with the right type.
- Results that hold many fields are structs: `Budget`, `TypeA`, `McSummary`, `McResult`, `Validation` and `Derivatives`.
- `Distribution` is made with `NewNormal`, `NewRectangular`, `NewTriangular`, `NewArcsine` or `NewStudentT`. `RandomSource` is an interface with one method, `NextU64() uint64`. The library has no random generator: you give one.
- The unit is yours. An uncertainty has the unit of its quantity. A correlation and a probability have no unit. A covariance has the product of the units.

## Accuracy

The Go functions take the steps of the Rust code of this library. The Go `math` functions are not the libm algorithms. So a Go result can differ from the Rust result in the last bits. The Go tests compare every function, in `float64` and `float32`, with reference results that a separate program made with high-precision arithmetic. Every result is inside the tolerance of its reference row. The tests do not record one single largest error.

## Release notes

Newest first. Only what a user of Go can see. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

- **Unreleased, in the repository:** the Go module has all 43 functions of the Rust crate. Build it from a checkout, as Install shows. There is no tag yet.
- **0.1.1 (planned first Go tag, `go/v0.1.1`):** the version of the module is the version of the Rust crate. Version 0 makes no promise that calls stay the same.
- **Rust crate 0.1.1 and 0.1.0 (2026-12-08):** the results that the Go functions follow. The functions and results of the two are the same.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

- The version of the module is the version of the Rust crate. A release is a git tag of the form `go/vX.Y.Z`, for example `go/v0.1.1`. Version v0 makes no stability promise.
- The optional package `ricemath.com/gum/cgo` calls the C library of this repository. It needs cgo, a C compiler and a build of the C library (`cargo build --release -p ricemath-gum-capi`). It is not needed for the pure Go functions.
- Documents for the maintainers: [docs/go.md](https://github.com/ricemath/ricemath-gum/blob/main/docs/go.md) holds the table of Rust and Go names and the checks that keep the documents equal to the code.
- The tests `TestDocsGoExamplesRun` and `TestReadmeHoldsTheExample` run every program of this page and compare its output with the block after it.
