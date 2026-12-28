# ricemath-gum for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

The Swift package is a thin layer over the C library of this project. It gives each function of the library a Swift name, makes an error a thrown `GumError`, and has a `Double` form and a `Float` form of each function. It does no calculation: each call goes to the C library. This release is for Swift 6 on Linux. The parts for iPhone and Mac are not in this release.

## Install

The package is not on a package index. Build the C library with `cargo`, then use the `swift/` folder as a path dependency. You need `cargo` and Swift 6 or later.

```text
cargo build --release -p ricemath-gum-capi
```

In the `Package.swift` of your program, add the path dependency and the product:

```text
dependencies: [.package(path: "../ricemath-gum/swift")],
targets: [.executableTarget(name: "MyProgram", dependencies: [.product(name: "RiceMathGum", package: "swift")])]
```

Tell the linker where the C library is, for example `swift build -Xlinker -L../ricemath-gum/target/release -Xlinker -rpath -Xlinker ../ricemath-gum/target/release`.

## Example

```swift
import RiceMathGum

do {
    let u = try Gum.combinedStandardUncertainty(c: [3.0, 2.0], u: [0.1, 0.2])
    print("combined standard uncertainty: \(u)")
    let k = try Gum.coverageFactor(p: 0.95, nu: 10.0)
    print("coverage factor: \(k)")
} catch let error as GumError {
    print("error: \(error.kind) \(error.field)")
}
```

Output:

```text
combined standard uncertainty: 0.5
coverage factor: 2.228138851986275
```

## Errors

A call that the library rejects throws `GumError`. Its property `kind` is a `GumErrorKind`: `invalidInput`, `noValue`, `noConvergence`, `nullPointer`, `panic` or `unknownError`. For `invalidInput`, `field` names the input that is wrong, `reason` says what is wrong, and `position` is the place of the input in the argument list, counted from 0. A detail that the library does not give is an empty text, or -1 for the position.

```swift
do {
    _ = try Gum.combinedStandardUncertainty(c: [1.0], u: [-1.0])
} catch let error as GumError {
    print("\(error.kind) \(error.field)")
}
```

## Read a result with a standard deviation

A Monte Carlo summary call, `mcSummary`, gives a `McSummaryValues`. Its properties are `mean`, `standardUncertainty` (the standard deviation of the result, in the unit of the result), `symmetricLow` and `symmetricHigh` (the probabilistically symmetric interval for the coverage probability `p`), and `shortestLow` and `shortestHigh` (the shortest interval for `p`). The call sorts the array that you give it, in place. The `Float` form gives a `McSummaryValuesFloat` with the same properties. The calls that run a whole Monte Carlo trial give a `numericalTolerance` as a note; they need a callback and are not in this release.

## Functions

The table has one line for each function. The `Float` form of a function and its `Double` form share the line. The unit is yours: an uncertainty has the unit of its quantity. A limit that is `nan` means that the limit is absent, where the library says so.

<!-- swift-functions:begin -->
| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `version` | none | The version text of the C library. |
| `normalCdf` | `z`: the value, in standard deviations, with no unit. | The cumulative probability, from 0 to 1. |
| `normalQuantile` | `p`: the cumulative probability, with no unit. | The value, in standard deviations, with no unit. |
| `studentTCdf` | `t`: the value, with no unit.; `nu`: the degrees of freedom, with no unit. | The cumulative probability, from 0 to 1. |
| `studentTQuantile` | `p`: the cumulative probability, with no unit.; `nu`: the degrees of freedom, with no unit. | The t value, with no unit. |
| `coverageFactor` | `p`: the coverage probability, with no unit.; `nu`: the degrees of freedom, with no unit. | The coverage factor k, with no unit. |
| `expandedUncertainty` | `u_c`: the combined standard uncertainty, in the unit of the result.; `p`: the coverage probability, with no unit.; `nu`: the degrees of freedom, with no unit. | The expanded uncertainty, in the unit of the result. |
| `coverageProbability` | `k`: the coverage factor, with no unit.; `nu`: the degrees of freedom, with no unit. | The coverage probability, from 0 to 1. |
| `typeBDegreesOfFreedom` | `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. | The degrees of freedom, with no unit. |
| `combinedStandardUncertainty` | `c`: the sensitivity coefficients, in the unit of the result per unit of each input.; `u`: the standard uncertainties of the inputs, in the unit of each input. | The combined standard uncertainty, in the unit of the result. |
| `combinedStandardUncertaintyCorrelated` | `c`: the sensitivity coefficients, in the unit of the result per unit of each input.; `u`: the standard uncertainties, in the unit of each input.; `r`: the correlation matrix, with no unit, as a flat list row by row. | The combined standard uncertainty, in the unit of the result. |
| `combinedStandardUncertaintyCovariance` | `c`: the sensitivity coefficients, in the unit of the result per unit of each input.; `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. | The combined standard uncertainty, in the unit of the result. |
| `effectiveDegreesOfFreedom` | `c`: the sensitivity coefficients, in the unit of the result per unit of each input.; `u`: the standard uncertainties, in the unit of each input.; `nu`: the degrees of freedom of each input, with no unit. | The effective degrees of freedom, with no unit. |
| `uniformOpen` | `bits`: 64 random bits as an unsigned integer. | A number strictly between 0 and 1, with no unit. |
| `mcSummary` | `values`: the model values of all trials, in the unit of the result.; `p`: the coverage probability, with no unit. | The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range. |
| `coverageFactorTrapezoidal` | `p`; `beta` | The value that the C function gives. |
| `coverageProbabilityTrapezoidal` | `k`; `beta` | The value that the C function gives. |
| `coverageFactorArcsine` | `p` | The value that the C function gives. |
| `typeBRectangular` | `half_width` | The value that the C function gives. |
| `typeBTriangular` | `half_width` | The value that the C function gives. |
| `typeBArcsine` | `half_width` | The value that the C function gives. |
| `typeBTrapezoidal` | `half_width`; `beta` | The value that the C function gives. |
| `typeBCurvilinearTrapezoidal` | `half_width`; `d` | The value that the C function gives. |
| `relativeUncertaintyPowerModel` | `p`; `x`; `u` | The value that the C function gives. |
| `typeACovarianceOfMeans` | `x`; `y` | The value that the C function gives. |
| `typeACorrelation` | `x`; `y` | The value that the C function gives. |
| `coverageRegionProbability` | `k`; `m` | The value that the C function gives. |
| `coverageRegionFactor` | `p`; `m` | The value that the C function gives. |
| `uncertaintyContributions` | `c`; `u`; `contributions` | The value that the C function gives. |
| `contributionShares` | `c`; `u`; `contributions` | The value that the C function gives. |
| `outputCovariance` | `c`; `m`; `v`; `covariance` | The value that the C function gives. |
| `outputCorrelation` | `u_y`; `m`; `correlation` | The value that the C function gives. |
| `typeAEvaluation` | `values` | The value that the C function gives. |
| `gumValidation` | `y`; `u_expanded`; `low`; `high`; `u_mc`; `significant_digits` | The value that the C function gives. |
| `mcMultivariateSummary` | `values`; `m`; `estimate`; `covariance` | The value that the C function gives. |
| `mcCoverageRegionFactor` | `values`; `m`; `estimate`; `covariance`; `p`; `work` | The value that the C function gives. |
| `conformityProbability` | `y`: the measured value.; `u`: the standard uncertainty, in the unit of `y`.; `nu`: the degrees of freedom, with no unit.; `lower`, `upper`: the tolerance limits, in the unit of `y`. | The probability, from 0 to 1. |
| `nonconformanceProbability` | The same as [conformity_probability](#conformity_probability). | The probability, from 0 to 1. |
| `acceptanceLimits` | `lower`, `upper`: the tolerance limits.; `u`: the standard uncertainty, in the unit of the limits.; `min_probability`: with no unit, strictly between 0 and 1. | The two acceptance limits, `(A_L, A_U)`. |
| `guardBandSimple` | `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.; `multiplier`: finite, with no unit. | The width `w = multiplier * expanded_uncertainty`. |
| `acceptanceLimitsGuarded` | `lower`, `upper`: the tolerance limits.; `w`: the guard band width, finite, in the unit of the limits. | The pair `(lower + w, upper - w)`. |
| `conformityDecision` | `y`; `u`; `lower`; `upper`; `rule`; `parameter` | The value that the C function gives. |
| `measurementCapabilityIndex` | `lower`, `upper`: finite tolerance limits, `lower` below `upper`.; `u`: the standard uncertainty. | `(upper - lower) / (4 u)`, with no unit. |
| `testUncertaintyRatio` | `lower`, `upper`: finite tolerance limits, `lower` below `upper`.; `expanded_uncertainty`: finite and greater than 0. | `(upper - lower) / (2 U)`, with no unit. |
| `consumerRisk` | `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior).; `lower`, `upper`: the tolerance limits.; `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.; `u_m`: the standard uncertainty of the measurement. | The probability, from 0 to 1. |
| `producerRisk` | The same as [consumer_risk](#consumer_risk). | The probability, from 0 to 1. |
| `enNumber` | `x`, `x_ref`: the result and the reference, in one unit.; `expanded_u_x`, `expanded_u_ref`: their expanded uncertainties, in the same unit. | The En number, with no unit. |
| `zetaScore` | `x`, `x_ref`: the result and the reference, in one unit.; `u_x`, `u_ref`: their standard uncertainties, in the same unit. | The zeta score, with no unit. |
| `zScore` | `x`, `assigned`: the result and the assigned value, in one unit.; `sigma_pt`: the standard deviation for proficiency assessment, in the same unit. | The z score, with no unit. |
| `zPrimeScore` | `x`, `assigned`: the result and the assigned value, in one unit.; `sigma_pt`: greater than 0, in the same unit.; `u_assigned`: the standard uncertainty of the assigned value. | The z' score, with no unit. |
| `scoreClass` | `score`; `kind` | An error: `Error::NoValue` with the reason "withdrawn: no clear free source, see docs/WITHDRAWN.md". |
| `degreeOfEquivalence` | `x`, `x_ref`: in one unit.; `u_x`, `u_ref`: standard uncertainties.; `covariance`: in the square of that unit. | The difference, its standard uncertainty and its expanded uncertainty (k = 2). |
| `pairwiseDegreeOfEquivalence` | `x_i`, `x_j`: in one unit.; `u_i`, `u_j`: standard uncertainties. | The difference, its standard uncertainty and its expanded uncertainty (k = 2). |
| `degreeOfEquivalenceToWeightedMean` | `values`: at least two results, in one unit.; `uncertainties`: standard uncertainties, one for each result.; `i`: the zero-based index of the result. | The difference, its standard uncertainty and its expanded uncertainty (k = 2). |
| `consistencyChiSquare` | `values`: at least two results, in one unit.; `uncertainties`: standard uncertainties, one for each result. | The chi-square value, the degrees of freedom (n - 1) and the upper tail probability. |
| `consensusDersimonianLaird` | `values`: at least two results, in one unit.; `uncertainties`: standard uncertainties, one for each result. | The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). |
| `consensusMandelPaule` | `values`: at least two results, in one unit.; `uncertainties`: standard uncertainties, one for each result. | The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). |

Each function has a `Double` form and a `Float` form.

### combined_standard_uncertainty

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

```swift
Gum.combinedStandardUncertainty(c: [Double], u: [Double]) throws -> Double
Gum.combinedStandardUncertainty(c: [Float], u: [Float]) throws -> Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result.

### combined_standard_uncertainty_correlated

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

```swift
Gum.combinedStandardUncertaintyCorrelated(c: [Double], u: [Double], r: [Double]) throws -> Double
Gum.combinedStandardUncertaintyCorrelated(c: [Float], u: [Float], r: [Float]) throws -> Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

**Result:** The combined standard uncertainty, in the unit of the result.

### combined_standard_uncertainty_covariance

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

```swift
Gum.combinedStandardUncertaintyCovariance(c: [Double], v: [Double]) throws -> Double
Gum.combinedStandardUncertaintyCovariance(c: [Float], v: [Float]) throws -> Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

**Result:** The combined standard uncertainty, in the unit of the result.

### effective_degrees_of_freedom

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

```swift
Gum.effectiveDegreesOfFreedom(c: [Double], u: [Double], nu: [Double]) throws -> Double
Gum.effectiveDegreesOfFreedom(c: [Float], u: [Float], nu: [Float]) throws -> Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

### type_b_degrees_of_freedom

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

```swift
Gum.typeBDegreesOfFreedom(relativeUncertainty: Double) throws -> Double
Gum.typeBDegreesOfFreedom(relativeUncertainty: Float) throws -> Float
```

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

### normal_cdf

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

```swift
Gum.normalCdf(z: Double) throws -> Double
Gum.normalCdf(z: Float) throws -> Float
```

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

**Result:** The cumulative probability, from 0 to 1.

### normal_quantile

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

```swift
Gum.normalQuantile(p: Double) throws -> Double
Gum.normalQuantile(p: Float) throws -> Float
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The value, in standard deviations, with no unit.

### student_t_cdf

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

```swift
Gum.studentTCdf(t: Double, nu: Double) throws -> Double
Gum.studentTCdf(t: Float, nu: Float) throws -> Float
```

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

**Result:** The cumulative probability, from 0 to 1.

### student_t_quantile

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

```swift
Gum.studentTQuantile(p: Double, nu: Double) throws -> Double
Gum.studentTQuantile(p: Float, nu: Float) throws -> Float
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

**Result:** The t value, with no unit.

### coverage_factor

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

```swift
Gum.coverageFactor(p: Double, nu: Double) throws -> Double
Gum.coverageFactor(p: Float, nu: Float) throws -> Float
```

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

**Result:** The coverage factor k, with no unit.

### expanded_uncertainty

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

```swift
Gum.expandedUncertainty(uC: Double, p: Double, nu: Double) throws -> Double
Gum.expandedUncertainty(uC: Float, p: Float, nu: Float) throws -> Float
```

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The expanded uncertainty, in the unit of the result.

### coverage_probability

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

```swift
Gum.coverageProbability(k: Double, nu: Double) throws -> Double
Gum.coverageProbability(k: Float, nu: Float) throws -> Float
```

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

### uniform_open

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

```swift
Gum.uniformOpen(bits: UInt64) throws -> Double
Gum.uniformOpenFloat(bits: UInt64) throws -> Float
```

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

**Result:** A number strictly between 0 and 1, with no unit.

### mc_summary

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

```swift
Gum.mcSummary(values: inout [Double], p: Double) throws -> McSummaryValues
Gum.mcSummary(values: inout [Float], p: Float) throws -> McSummaryValuesFloat
```

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

### conformity_probability

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

```swift
Gum.conformityProbability(y: Double, u: Double, nu: Double, lower: Double, upper: Double) throws -> Double
Gum.conformityProbability(y: Float, u: Float, nu: Float, lower: Float, upper: Float) throws -> Float
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

**Result:** The probability, from 0 to 1.

### nonconformance_probability

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

```swift
Gum.nonconformanceProbability(y: Double, u: Double, nu: Double, lower: Double, upper: Double) throws -> Double
Gum.nonconformanceProbability(y: Float, u: Float, nu: Float, lower: Float, upper: Float) throws -> Float
```

**Inputs:**
- The same as [conformity_probability](#conformity_probability).

**Result:** The probability, from 0 to 1.

### acceptance_limits

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

```swift
Gum.acceptanceLimits(lower: Double, upper: Double, u: Double, minProbability: Double) throws -> [Double]
Gum.acceptanceLimits(lower: Float, upper: Float, u: Float, minProbability: Float) throws -> [Float]
```

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `min_probability`: with no unit, strictly between 0 and 1.

**Result:** The two acceptance limits, `(A_L, A_U)`.

### guard_band_simple

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

```swift
Gum.guardBandSimple(expandedUncertainty: Double, multiplier: Double) throws -> Double
Gum.guardBandSimple(expandedUncertainty: Float, multiplier: Float) throws -> Float
```

**Inputs:**
- `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

**Result:** The width `w = multiplier * expanded_uncertainty`.

### acceptance_limits_guarded

**In plain words:** Moves each tolerance limit inward by a guard band width.

```swift
Gum.acceptanceLimitsGuarded(lower: Double, upper: Double, w: Double) throws -> [Double]
Gum.acceptanceLimitsGuarded(lower: Float, upper: Float, w: Float) throws -> [Float]
```

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

**Result:** The pair `(lower + w, upper - w)`.

### measurement_capability_index

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

```swift
Gum.measurementCapabilityIndex(lower: Double, upper: Double, u: Double) throws -> Double
Gum.measurementCapabilityIndex(lower: Float, upper: Float, u: Float) throws -> Float
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

**Result:** `(upper - lower) / (4 u)`, with no unit.

### test_uncertainty_ratio

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

```swift
Gum.testUncertaintyRatio(lower: Double, upper: Double, expandedUncertainty: Double) throws -> Double
Gum.testUncertaintyRatio(lower: Float, upper: Float, expandedUncertainty: Float) throws -> Float
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `expanded_uncertainty`: finite and greater than 0.

**Result:** `(upper - lower) / (2 U)`, with no unit.

### consumer_risk

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

```swift
Gum.consumerRisk(y0: Double, u0: Double, lower: Double, upper: Double, aLower: Double, aUpper: Double, uM: Double) throws -> Double
Gum.consumerRisk(y0: Float, u0: Float, lower: Float, upper: Float, aLower: Float, aUpper: Float, uM: Float) throws -> Float
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

**Result:** The probability, from 0 to 1.

### producer_risk

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

```swift
Gum.producerRisk(y0: Double, u0: Double, lower: Double, upper: Double, aLower: Double, aUpper: Double, uM: Double) throws -> Double
Gum.producerRisk(y0: Float, u0: Float, lower: Float, upper: Float, aLower: Float, aUpper: Float, uM: Float) throws -> Float
```

**Inputs:**
- The same as [consumer_risk](#consumer_risk).

**Result:** The probability, from 0 to 1.

### en_number

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

```swift
Gum.enNumber(x: Double, expandedUX: Double, xRef: Double, expandedURef: Double) throws -> Double
Gum.enNumber(x: Float, expandedUX: Float, xRef: Float, expandedURef: Float) throws -> Float
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit. Finite.
- `expanded_u_x`, `expanded_u_ref`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

**Result:** The En number, with no unit.

### zeta_score

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

```swift
Gum.zetaScore(x: Double, uX: Double, xRef: Double, uRef: Double) throws -> Double
Gum.zetaScore(x: Float, uX: Float, xRef: Float, uRef: Float) throws -> Float
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit.
- `u_x`, `u_ref`: their standard uncertainties, in the same unit. Each must be finite and not negative.

**Result:** The zeta score, with no unit.

### z_score

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

```swift
Gum.zScore(x: Double, assigned: Double, sigmaPt: Double) throws -> Double
Gum.zScore(x: Float, assigned: Float, sigmaPt: Float) throws -> Float
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

**Result:** The z score, with no unit.

### z_prime_score

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

```swift
Gum.zPrimeScore(x: Double, assigned: Double, sigmaPt: Double, uAssigned: Double) throws -> Double
Gum.zPrimeScore(x: Float, assigned: Float, sigmaPt: Float, uAssigned: Float) throws -> Float
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: greater than 0, in the same unit.
- `u_assigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

**Result:** The z' score, with no unit.

### score_class

**In plain words:** It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. Compare the score with your own limits.

```swift
Gum.scoreClass(score: Double, kind: ScoreKind) throws -> ScoreClass
Gum.scoreClass(score: Float, kind: ScoreKind) throws -> ScoreClass
```

**Result:** An error: `Error::NoValue` with the reason "withdrawn: no clear free source, see docs/WITHDRAWN.md".

### degree_of_equivalence

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

```swift
Gum.degreeOfEquivalence(x: Double, uX: Double, xRef: Double, uRef: Double, covariance: Double) throws -> [Double]
Gum.degreeOfEquivalence(x: Float, uX: Float, xRef: Float, uRef: Float, covariance: Float) throws -> [Float]
```

**Inputs:**
- `x`, `x_ref`: in one unit.
- `u_x`, `u_ref`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

### pairwise_degree_of_equivalence

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

```swift
Gum.pairwiseDegreeOfEquivalence(xI: Double, uI: Double, xJ: Double, uJ: Double) throws -> [Double]
Gum.pairwiseDegreeOfEquivalence(xI: Float, uI: Float, xJ: Float, uJ: Float) throws -> [Float]
```

**Inputs:**
- `x_i`, `x_j`: in one unit.
- `u_i`, `u_j`: standard uncertainties. Each must be finite and not negative.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

### degree_of_equivalence_to_weighted_mean

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

```swift
Gum.degreeOfEquivalenceToWeightedMean(values: [Double], uncertainties: [Double], i: Int) throws -> [Double]
Gum.degreeOfEquivalenceToWeightedMean(values: [Float], uncertainties: [Float], i: Int) throws -> [Float]
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

### consistency_chi_square

**In plain words:** Tells you if several results agree within their uncertainties.

```swift
Gum.consistencyChiSquare(values: [Double], uncertainties: [Double]) throws -> [Double]
Gum.consistencyChiSquare(values: [Float], uncertainties: [Float]) throws -> [Float]
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability.

### consensus_dersimonian_laird

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

```swift
Gum.consensusDersimonianLaird(values: [Double], uncertainties: [Double]) throws -> [Double]
Gum.consensusDersimonianLaird(values: [Float], uncertainties: [Float]) throws -> [Float]
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

### consensus_mandel_paule

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

```swift
Gum.consensusMandelPaule(values: [Double], uncertainties: [Double]) throws -> [Double]
Gum.consensusMandelPaule(values: [Float], uncertainties: [Float]) throws -> [Float]
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

Not in this language: sensitivity_coefficients, mixed_derivatives, second_order_standard_uncertainty, uncertainty_budget, sample, monte_carlo_fixed, monte_carlo_adaptive, decision.

<!-- swift-functions:end -->

## Release notes

No release yet. The package is built from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
