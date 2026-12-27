# ricemath-gum for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

The Kotlin package is a thin layer over the Java package of this library. It adds named and default arguments and KDoc to each function. It does no calculation: each call goes to the Java package, and from there to the C library. A program on a desktop or a server JVM with Java 22 or later can use it. It does not run on Android.

## Install

The package is not on a package index. Build it from the source folder. You need `cargo`, `javac` and `kotlinc` (the Kotlin compiler with its `lib` folder), and Java 22 or later.

```text
cargo build --release -p ricemath-gum-capi
mkdir -p out/java out/kotlin
javac --release 22 -d out/java $(find java/src/main/java -name '*.java')
kotlinc -jvm-target 22 -cp out/java -d out/kotlin kotlin/src/main/kotlin
```

Put `out/java`, `out/kotlin` and `kotlin-stdlib.jar` on the class path of your program. Run the program with `--enable-native-access=ALL-UNNAMED` and set the system property `ricemath.gum.lib` to the path of the C library, for example `-Dricemath.gum.lib=target/release/libricemath_gum_capi.so`. The environment variable `RICEMATH_GUM_LIB` also works.

## Example

```kotlin
import com.ricemath.gum.kotlin.Gum

fun main() {
    val u = Gum.combinedStandardUncertainty(
        c = doubleArrayOf(3.0, 2.0),
        u = doubleArrayOf(0.1, 0.2),
    )
    println("combined standard uncertainty: $u")
    val k = Gum.coverageFactor(p = 0.95, nu = 10.0)
    println("coverage factor: $k")
}
```

Output:

```text
combined standard uncertainty: 0.5
coverage factor: 2.228138851986275
```

## Errors

A call that the library rejects throws `GumException`. The function `kind()` gives an `ErrorKind`: `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC` or `UNKNOWN_ERROR`. For `INVALID_INPUT`, `field()` names the input and `reason()` says what is wrong. A detail that the library does not give is `null`, an empty text, or -1 for the position.

```kotlin
try {
    Gum.combinedStandardUncertainty(c = doubleArrayOf(1.0), u = doubleArrayOf(-1.0))
} catch (e: GumException) {
    println("${e.kind()} ${e.field()}")
}
```

## Read a result with a standard deviation

A Monte Carlo call gives a `McSummaryValues`. Its fields are `mean`, `standardUncertainty` (the standard deviation of the result, in the unit of the result), `symmetricLow` and `symmetricHigh` (the probabilistically symmetric interval for the coverage probability `p`), and `shortestLow` and `shortestHigh` (the shortest interval for `p`). The adaptive call gives a `McResult`: the field `summary` holds these values. It also holds `trials`, `batches` and `numericalTolerance`. The note is `numericalTolerance`: it is the size of the numerical error that the run reached, in the unit of the result. A value of the summary that differs by less than this size is not a real difference.

## Functions

The table has one line for each function. The `Float` form of a function and its `Double` form share the line. The unit is yours: an uncertainty has the unit of its quantity.

<!-- kotlin-functions:begin -->
| Function | Inputs, with units | Result, with unit |
| --- | --- | --- |
| `version` | none | The value that the Java method returns. |
| `errorKind` | `code` | The value that the Java method returns. |
| `errorKindName` | `code` | The value that the Java method returns. |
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
| `uniformOpenF32` | `bits` | The value that the Java method returns. |
| `mcSummary` | `values`: the model values of all trials, in the unit of the result.; `p`: the coverage probability, with no unit. | The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range. |
| `sample` | `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom).; `rng`: your random source. | One random value, in the unit of the quantity. |
| `monteCarloFixed` | `model`: your model, written with the `Model` trait.; `inputs`: one distribution for each input.; `rng`: your random source.; `p`: the coverage probability, with no unit.; `x`: a work list as long as `inputs`.; `values`: a list for the model values. | A summary with the mean, the standard uncertainty and the ranges, in the unit of the result. |
| `monteCarloAdaptive` | `model`: your model, written with the `Model` trait.; `inputs`: one distribution for each input.; `rng`: your random source.; `p`: the coverage probability, with no unit.; `significant_digits`: how many digits must be stable, from 1 to 15.; `x`: a work list as long as `inputs`.; `values`: a list for the model values. | The summary, the number of trials, the number of batches and the numerical tolerance. |
| `sensitivityCoefficients` | `model`: your model, written with the `Model` trait.; `x`: the input values, in their own units.; `work`: a work list of dual numbers, as long as `x`.; `c`: an output list, as long as `x`. | The value of the model at `x`, in the unit of the result. |
| `mixedDerivatives` | `model`: your model, written with the `Model` trait.; `x`: the input values, in their own units.; `i`: the index of the first input, from 0 to the length of `x` minus 1.; `j`: the index of the second input, from 0 to the length of `x` minus 1.; `work`: a work list of jets, as long as `x`. | The value of the model and its derivatives up to order three along the two chosen inputs. |
| `coverageFactorTrapezoidal` | `p`; `beta` | The value that the Java method returns. |
| `coverageProbabilityTrapezoidal` | `k`; `beta` | The value that the Java method returns. |
| `coverageFactorArcsine` | `p` | The value that the Java method returns. |
| `typeBRectangular` | `halfWidth` | The value that the Java method returns. |
| `typeBTriangular` | `halfWidth` | The value that the Java method returns. |
| `typeBArcsine` | `halfWidth` | The value that the Java method returns. |
| `typeBTrapezoidal` | `halfWidth`; `beta` | The value that the Java method returns. |
| `typeBCurvilinearTrapezoidal` | `halfWidth`; `d` | The value that the Java method returns. |
| `relativeUncertaintyPowerModel` | `p`; `x`; `u` | The value that the Java method returns. |
| `typeACovarianceOfMeans` | `x`; `y` | The value that the Java method returns. |
| `typeACorrelation` | `x`; `y` | The value that the Java method returns. |
| `coverageRegionProbability` | `k`; `m` | The value that the Java method returns. |
| `coverageRegionFactor` | `p`; `m` | The value that the Java method returns. |
| `uncertaintyContributions` | `c`; `u`; `contributions` | The value that the Java method returns. |
| `contributionShares` | `c`; `u`; `contributions` | The value that the Java method returns. |
| `outputCovariance` | `c`; `m`; `v`; `covariance` | The value that the Java method returns. |
| `outputCorrelation` | `uY`; `m`; `correlation` | The value that the Java method returns. |
| `typeAEvaluation` | `values` | The value that the Java method returns. |
| `gumValidation` | `y`; `uExpanded`; `low`; `high`; `uMc`; `significantDigits` | The value that the Java method returns. |
| `mcMultivariateSummary` | `values`; `m`; `estimate`; `covariance` | The value that the Java method returns. |
| `mcCoverageRegionFactor` | `values`; `m`; `estimate`; `covariance`; `p`; `work` | The value that the Java method returns. |
| `secondOrderStandardUncertainty` | `model`: your model, written with the `Model` trait.; `x`: the input values, in their own units.; `u`: the standard uncertainties, in the unit of each input.; `work`: a work list of jets, as long as `x`. | The combined standard uncertainty with second-order terms, in the unit of the result. |
| `uncertaintyBudget` | `model`: your model, written with the `Model` trait.; `x`: the input values, in their own units.; `u`: the standard uncertainties, in the unit of each input.; `nu`: the degrees of freedom of each input, with no unit.; `r`: the correlation matrix, or none.; `p`: the coverage probability, with no unit.; `work`: a work list of dual numbers, as long as `x`.; `c`: an output list, as long as `x`, for the sensitivity coefficients. | A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty. |
| `monteCarloFixedCorrelated` | `model`; `mean`; `v`; `rng`; `p`; `work`; `values` | The value that the Java method returns. |
| `conformityProbability` | `y`: the measured value.; `u`: the standard uncertainty, in the unit of `y`.; `nu`: the degrees of freedom, with no unit.; `lower`, `upper`: the tolerance limits, in the unit of `y`. | The probability, from 0 to 1. |
| `nonconformanceProbability` | The same as [conformity_probability](#conformity_probability). | The probability, from 0 to 1. |
| `acceptanceLimits` | `lower`, `upper`: the tolerance limits.; `u`: the standard uncertainty, in the unit of the limits.; `min_probability`: with no unit, strictly between 0 and 1. | The two acceptance limits, `(A_L, A_U)`. |
| `guardBandSimple` | `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.; `multiplier`: finite, with no unit. | The width `w = multiplier * expanded_uncertainty`. |
| `acceptanceLimitsGuarded` | `lower`, `upper`: the tolerance limits.; `w`: the guard band width, finite, in the unit of the limits. | The pair `(lower + w, upper - w)`. |
| `conformityDecision` | `y`; `u`; `lower`; `upper`; `rule`; `parameter` | The value that the Java method returns. |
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

```kotlin
Gum.combinedStandardUncertainty(c: DoubleArray, u: DoubleArray): Double
Gum.combinedStandardUncertainty(c: FloatArray, u: FloatArray): Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

**Result:** The combined standard uncertainty, in the unit of the result.

### combined_standard_uncertainty_correlated

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

```kotlin
Gum.combinedStandardUncertaintyCorrelated(c: DoubleArray, u: DoubleArray, r: DoubleArray): Double
Gum.combinedStandardUncertaintyCorrelated(c: FloatArray, u: FloatArray, r: FloatArray): Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

**Result:** The combined standard uncertainty, in the unit of the result.

### combined_standard_uncertainty_covariance

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

```kotlin
Gum.combinedStandardUncertaintyCovariance(c: DoubleArray, v: DoubleArray): Double
Gum.combinedStandardUncertaintyCovariance(c: FloatArray, v: FloatArray): Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

**Result:** The combined standard uncertainty, in the unit of the result.

### sensitivity_coefficients

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

```kotlin
Gum.sensitivityCoefficients(model: TaylorModel, x: DoubleArray, c: DoubleArray): Double
Gum.sensitivityCoefficients(model: TaylorModelF32, x: FloatArray, c: FloatArray): Float
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `work`: a work list of dual numbers, as long as `x`.
- `c`: an output list, as long as `x`. The function writes the coefficients here.

**Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

### mixed_derivatives

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

```kotlin
Gum.mixedDerivatives(model: TaylorModel, x: DoubleArray, i: Int, j: Int): Double
Gum.mixedDerivatives(model: TaylorModelF32, x: FloatArray, i: Int, j: Int): Float
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `i`: the index of the first input, from 0 to the length of `x` minus 1.
- `j`: the index of the second input, from 0 to the length of `x` minus 1.
- `work`: a work list of jets, as long as `x`.

**Result:** The value of the model and its derivatives up to order three along the two chosen inputs.

### second_order_standard_uncertainty

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

```kotlin
Gum.secondOrderStandardUncertainty(model: TaylorModel, x: DoubleArray, u: DoubleArray): Double
Gum.secondOrderStandardUncertainty(model: TaylorModelF32, x: FloatArray, u: FloatArray): Float
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative. The list must be as long as `x`.
- `work`: a work list of jets, as long as `x`.

**Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

### effective_degrees_of_freedom

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

```kotlin
Gum.effectiveDegreesOfFreedom(c: DoubleArray, u: DoubleArray, nu: DoubleArray): Double
Gum.effectiveDegreesOfFreedom(c: FloatArray, u: FloatArray, nu: FloatArray): Float
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

### type_b_degrees_of_freedom

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

```kotlin
Gum.typeBDegreesOfFreedom(relativeUncertainty: Double): Double
Gum.typeBDegreesOfFreedom(relativeUncertainty: Float): Float
```

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

### normal_cdf

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

```kotlin
Gum.normalCdf(z: Double): Double
Gum.normalCdf(z: Float): Float
```

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

**Result:** The cumulative probability, from 0 to 1.

### normal_quantile

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

```kotlin
Gum.normalQuantile(p: Double): Double
Gum.normalQuantile(p: Float): Float
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The value, in standard deviations, with no unit.

### student_t_cdf

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

```kotlin
Gum.studentTCdf(t: Double, nu: Double): Double
Gum.studentTCdf(t: Float, nu: Float): Float
```

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

**Result:** The cumulative probability, from 0 to 1.

### student_t_quantile

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

```kotlin
Gum.studentTQuantile(p: Double, nu: Double): Double
Gum.studentTQuantile(p: Float, nu: Float): Float
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

**Result:** The t value, with no unit.

### coverage_factor

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

```kotlin
Gum.coverageFactor(p: Double, nu: Double): Double
Gum.coverageFactor(p: Float, nu: Float): Float
```

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

**Result:** The coverage factor k, with no unit.

### expanded_uncertainty

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

```kotlin
Gum.expandedUncertainty(uC: Double, p: Double, nu: Double): Double
Gum.expandedUncertainty(uC: Float, p: Float, nu: Float): Float
```

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The expanded uncertainty, in the unit of the result.

### coverage_probability

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

```kotlin
Gum.coverageProbability(k: Double, nu: Double): Double
Gum.coverageProbability(k: Float, nu: Float): Float
```

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

### uncertainty_budget

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

```kotlin
Gum.uncertaintyBudget(model: TaylorModel, x: DoubleArray, u: DoubleArray, nu: DoubleArray, r: DoubleArray, p: Double, c: DoubleArray): Double
Gum.uncertaintyBudget(model: TaylorModelF32, x: FloatArray, u: FloatArray, nu: FloatArray, r: FloatArray, p: Float, c: FloatArray): Float
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.
- `r`: the correlation matrix, or none. If you give it, every `nu` must be infinity.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `work`: a work list of dual numbers, as long as `x`.
- `c`: an output list, as long as `x`, for the sensitivity coefficients.

**Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.

### uniform_open

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

```kotlin
Gum.uniformOpen(bits: Long): Double
```

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

**Result:** A number strictly between 0 and 1, with no unit.

### sample

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

```kotlin
Gum.sample(distribution: Distribution, rng: RandomSource): Double
Gum.sample(distribution: DistributionF32, rng: RandomSource): Float
```

**Inputs:**
- `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom). The numbers are in the unit of the quantity.
- `rng`: your random source.

**Result:** One random value, in the unit of the quantity.

### mc_summary

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

```kotlin
Gum.mcSummary(values: DoubleArray, p: Double): McSummaryValues
Gum.mcSummary(values: FloatArray, p: Float): McSummaryValuesF32
```

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

### monte_carlo_fixed

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

```kotlin
Gum.monteCarloFixed(model: Model, inputs: Array<Distribution>, rng: RandomSource, p: Double, values: DoubleArray): McSummaryValues
Gum.monteCarloFixed(model: ModelF32, inputs: Array<DistributionF32>, rng: RandomSource, p: Float, values: FloatArray): McSummaryValuesF32
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `inputs`: one distribution for each input. The list must have at least one value. The inputs are independent.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the number of trials.

**Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.

### monte_carlo_adaptive

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

```kotlin
Gum.monteCarloAdaptive(model: Model, inputs: Array<Distribution>, rng: RandomSource, p: Double, significantDigits: Int, values: DoubleArray): McResult
Gum.monteCarloAdaptive(model: ModelF32, inputs: Array<DistributionF32>, rng: RandomSource, p: Float, significantDigits: Int, values: FloatArray): McResultF32
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `inputs`: one distribution for each input. The list must have at least one value.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `significant_digits`: how many digits must be stable, from 1 to 15.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the most trials the run can make.

**Result:** The summary, the number of trials, the number of batches and the numerical tolerance.

### conformity_probability

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

```kotlin
Gum.conformityProbability(y: Double, u: Double, nu: Double, lower: Double?, upper: Double?): Double
Gum.conformityProbability(y: Float, u: Float, nu: Float, lower: Float?, upper: Float?): Float
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

**Result:** The probability, from 0 to 1.

### nonconformance_probability

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

```kotlin
Gum.nonconformanceProbability(y: Double, u: Double, nu: Double, lower: Double?, upper: Double?): Double
Gum.nonconformanceProbability(y: Float, u: Float, nu: Float, lower: Float?, upper: Float?): Float
```

**Inputs:**
- The same as [conformity_probability](#conformity_probability).

**Result:** The probability, from 0 to 1.

### acceptance_limits

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

```kotlin
Gum.acceptanceLimits(lower: Double, upper: Double, u: Double, minProbability: Double): DoubleArray
Gum.acceptanceLimits(lower: Float, upper: Float, u: Float, minProbability: Float): FloatArray
```

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `min_probability`: with no unit, strictly between 0 and 1.

**Result:** The two acceptance limits, `(A_L, A_U)`.

### guard_band_simple

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

```kotlin
Gum.guardBandSimple(expandedUncertainty: Double, multiplier: Double): Double
Gum.guardBandSimple(expandedUncertainty: Float, multiplier: Float): Float
```

**Inputs:**
- `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

**Result:** The width `w = multiplier * expanded_uncertainty`.

### acceptance_limits_guarded

**In plain words:** Moves each tolerance limit inward by a guard band width.

```kotlin
Gum.acceptanceLimitsGuarded(lower: Double, upper: Double, w: Double): DoubleArray
Gum.acceptanceLimitsGuarded(lower: Float, upper: Float, w: Float): FloatArray
```

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

**Result:** The pair `(lower + w, upper - w)`.

### decision

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

```kotlin
Gum.conformityDecision(y: Double, u: Double, lower: Double?, upper: Double?, rule: JavaGum.Rule, parameter: Double): JavaGum.ConformityDecision
Gum.conformityDecision(y: Float, u: Float, lower: Float?, upper: Float?, rule: JavaGum.Rule, parameter: Float): JavaGum.ConformityDecisionF32
```

**Inputs:**
- `y`, `u`, `lower`, `upper`: as in [conformity_probability](#conformity_probability), with the normal distribution.
- `rule`: `SimpleAcceptance`, `GuardBand(w)` or `MinProbability(p)`.

**Result:** A `DecisionResult` with `decision` (`Accept` or `Reject`) and `probability`.

### measurement_capability_index

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

```kotlin
Gum.measurementCapabilityIndex(lower: Double, upper: Double, u: Double): Double
Gum.measurementCapabilityIndex(lower: Float, upper: Float, u: Float): Float
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

**Result:** `(upper - lower) / (4 u)`, with no unit.

### test_uncertainty_ratio

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

```kotlin
Gum.testUncertaintyRatio(lower: Double, upper: Double, expandedUncertainty: Double): Double
Gum.testUncertaintyRatio(lower: Float, upper: Float, expandedUncertainty: Float): Float
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `expanded_uncertainty`: finite and greater than 0.

**Result:** `(upper - lower) / (2 U)`, with no unit.

### consumer_risk

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

```kotlin
Gum.consumerRisk(y0: Double, u0: Double, lower: Double?, upper: Double?, aLower: Double?, aUpper: Double?, uM: Double): Double
Gum.consumerRisk(y0: Float, u0: Float, lower: Float?, upper: Float?, aLower: Float?, aUpper: Float?, uM: Float): Float
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

**Result:** The probability, from 0 to 1.

### producer_risk

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

```kotlin
Gum.producerRisk(y0: Double, u0: Double, lower: Double?, upper: Double?, aLower: Double?, aUpper: Double?, uM: Double): Double
Gum.producerRisk(y0: Float, u0: Float, lower: Float?, upper: Float?, aLower: Float?, aUpper: Float?, uM: Float): Float
```

**Inputs:**
- The same as [consumer_risk](#consumer_risk).

**Result:** The probability, from 0 to 1.

### en_number

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

```kotlin
Gum.enNumber(x: Double, expandedUX: Double, xRef: Double, expandedURef: Double): Double
Gum.enNumber(x: Float, expandedUX: Float, xRef: Float, expandedURef: Float): Float
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit. Finite.
- `expanded_u_x`, `expanded_u_ref`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

**Result:** The En number, with no unit.

### zeta_score

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

```kotlin
Gum.zetaScore(x: Double, uX: Double, xRef: Double, uRef: Double): Double
Gum.zetaScore(x: Float, uX: Float, xRef: Float, uRef: Float): Float
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit.
- `u_x`, `u_ref`: their standard uncertainties, in the same unit. Each must be finite and not negative.

**Result:** The zeta score, with no unit.

### z_score

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

```kotlin
Gum.zScore(x: Double, assigned: Double, sigmaPt: Double): Double
Gum.zScore(x: Float, assigned: Float, sigmaPt: Float): Float
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

**Result:** The z score, with no unit.

### z_prime_score

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

```kotlin
Gum.zPrimeScore(x: Double, assigned: Double, sigmaPt: Double, uAssigned: Double): Double
Gum.zPrimeScore(x: Float, assigned: Float, sigmaPt: Float, uAssigned: Float): Float
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: greater than 0, in the same unit.
- `u_assigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

**Result:** The z' score, with no unit.

### score_class

**In plain words:** It was meant to tell you if a score is satisfactory, questionable or unsatisfactory. Compare the score with your own limits.

```kotlin
Gum.scoreClass(score: Double, kind: JavaGum.Kind): JavaGum.ScoreClass
Gum.scoreClass(score: Float, kind: JavaGum.Kind): JavaGum.ScoreClass
```

**Result:** An error: `Error::NoValue` with the reason "withdrawn: no clear free source, see docs/WITHDRAWN.md".

### degree_of_equivalence

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

```kotlin
Gum.degreeOfEquivalence(x: Double, uX: Double, xRef: Double, uRef: Double, covariance: Double): DoubleArray
Gum.degreeOfEquivalence(x: Float, uX: Float, xRef: Float, uRef: Float, covariance: Float): FloatArray
```

**Inputs:**
- `x`, `x_ref`: in one unit.
- `u_x`, `u_ref`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

### pairwise_degree_of_equivalence

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

```kotlin
Gum.pairwiseDegreeOfEquivalence(xI: Double, uI: Double, xJ: Double, uJ: Double): DoubleArray
Gum.pairwiseDegreeOfEquivalence(xI: Float, uI: Float, xJ: Float, uJ: Float): FloatArray
```

**Inputs:**
- `x_i`, `x_j`: in one unit.
- `u_i`, `u_j`: standard uncertainties. Each must be finite and not negative.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

### degree_of_equivalence_to_weighted_mean

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

```kotlin
Gum.degreeOfEquivalenceToWeightedMean(values: DoubleArray, uncertainties: DoubleArray, i: Long): DoubleArray
Gum.degreeOfEquivalenceToWeightedMean(values: FloatArray, uncertainties: FloatArray, i: Long): FloatArray
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

### consistency_chi_square

**In plain words:** Tells you if several results agree within their uncertainties.

```kotlin
Gum.consistencyChiSquare(values: DoubleArray, uncertainties: DoubleArray): DoubleArray
Gum.consistencyChiSquare(values: FloatArray, uncertainties: FloatArray): FloatArray
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability.

### consensus_dersimonian_laird

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

```kotlin
Gum.consensusDersimonianLaird(values: DoubleArray, uncertainties: DoubleArray): DoubleArray
Gum.consensusDersimonianLaird(values: FloatArray, uncertainties: FloatArray): FloatArray
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

### consensus_mandel_paule

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

```kotlin
Gum.consensusMandelPaule(values: DoubleArray, uncertainties: DoubleArray): DoubleArray
Gum.consensusMandelPaule(values: FloatArray, uncertainties: FloatArray): FloatArray
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

<!-- kotlin-functions:end -->

## Release notes

No release yet. The package is built from the source folder.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
