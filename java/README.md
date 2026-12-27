# ricemath-gum for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

The Java binding calls the C library (`capi/`, header `capi/include/ricemath_gum.h`) through the
Java foreign function API. It needs Java 22 or later (the tests ran on Java 25). The class
`com.ricemath.gum.Gum` holds one static method for each function of the C header. A function of
the C header with the suffix `_f32` is the overload of the same method that takes `float`.

## Dependency

Until the package is on Maven Central, build it from the source. Use a copy of this repository (Java 22 or later):

```text
cargo build --release -p ricemath-gum-capi
mkdir -p out/classes
javac --release 22 -d out/classes $(find java/src/main/java -name '*.java')
jar --create --file out/ricemath-gum.jar -C out/classes .
```

Put `out/ricemath-gum.jar` on the class path of your program. Set the system property `ricemath.gum.lib` to the path of the C library, for example `-Dricemath.gum.lib=target/release/libricemath_gum_capi.so`.
The environment variable `RICEMATH_GUM_LIB` also works.

When the package is on Maven Central, this command installs it:
Maven (Java 22 or later):

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-gum</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-gum:0.1.2'
```

The jar from Maven Central will include the C library for Linux x86_64 and aarch64, macOS x86_64 and aarch64,
and Windows x86_64. No separate C library installation is needed on these platforms.
Windows aarch64 is not bundled. The Java binding has no Java dependencies.

## Use

```java
import com.ricemath.gum.Gum;

double u = Gum.combinedStandardUncertainty(new double[] {3.0, 4.0}, new double[] {1.0, 1.0});
// u is 5.0: the square root of (3 * 1)^2 + (4 * 1)^2
```

Run a program with `--enable-native-access=ALL-UNNAMED`.

## Find the C library

The loader tries these places in order:

1. the system property `ricemath.gum.lib` (a path to the shared library);
2. the environment variable `RICEMATH_GUM_LIB` (a path);
3. a copy packed in the jar at `native/<os>-<arch>/<file>`;
4. the system library path (`ricemath_gum_capi`).

The loader maps `amd64` to `x86_64` and `arm64` to `aarch64`. It extracts the matching
resource to a private temporary directory, loads it, and unloads and removes it at JVM shutdown.
If no place works, the first call throws an error that names the platform and
`ricemath.gum.lib`, and lists each place that was tried. Build the
library with `cargo build --release -p ricemath-gum-capi`; the file is
`target/release/libricemath_gum_capi.so` (`.dylib` on macOS, `.dll` on Windows).

## Errors

A call that the library rejects throws `GumException` (unchecked). `kind()` gives an `ErrorKind`
(`INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR`).
`position()`, `field()`, `reason()`, `expected()`, `found()`, `index()`, `expectedValue()` and
`foundValue()` give the error detail of the C library; a field the library does not give is `null`
(or an empty text, or -1 for the position).

## Threads

The calls keep no shared state: every call has its own memory arena and its own error detail.
Several threads may call at the same time. `ThreadsTest` does this with 4 threads.

## Functions

Each function below is a static method of `Gum`, for `double` and for `float`. The unit is yours: an uncertainty has the unit of its quantity.

### `combinedStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

```java
double combinedStandardUncertainty(double[] c, double[] u)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

Each method has a `double` form and a `float` form.

**Result:** The combined standard uncertainty, in the unit of the result.

**Errors:** an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. The method throws a `GumException`.

### `combinedStandardUncertaintyCorrelated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

```java
double combinedStandardUncertaintyCorrelated(double[] c, double[] u, double[] r)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

Each method has a `double` form and a `float` form.

**Result:** The combined standard uncertainty, in the unit of the result.

**Errors:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. The method throws a `GumException`.

### `combinedStandardUncertaintyCovariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

```java
double combinedStandardUncertaintyCovariance(double[] c, double[] v)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

Each method has a `double` form and a `float` form.

**Result:** The combined standard uncertainty, in the unit of the result.

**Errors:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. The method throws a `GumException`.

### `sensitivityCoefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

```java
double sensitivityCoefficients(TaylorModel model, double[] x, double[] c)
```

**Inputs:**
- `model`: your model, a `TaylorModel` object.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `c`: an output list, as long as `x`. The function writes the coefficients here.

Each method has a `double` form and a `float` form.

**Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

**Errors:** an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. The method throws a `GumException`.

### `mixedDerivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

```java
double mixedDerivatives(TaylorModel model, double[] x, int i, int j)
```

**Inputs:**
- `model`: your model, a `TaylorModel` object.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `i`: the index of the first input, from 0 to the length of `x` minus 1.
- `j`: the index of the second input, from 0 to the length of `x` minus 1.

Each method has a `double` form and a `float` form.

**Result:** The value of the model and its derivatives up to order three along the two chosen inputs.

**Errors:** an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. The method throws a `GumException`.

### `secondOrderStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

```java
double secondOrderStandardUncertainty(TaylorModel model, double[] x, double[] u)
```

**Inputs:**
- `model`: your model, a `TaylorModel` object.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative. The list must be as long as `x`.

Each method has a `double` form and a `float` form.

**Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

**Errors:** an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. The method throws a `GumException`.

### `effectiveDegreesOfFreedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

```java
double effectiveDegreesOfFreedom(double[] c, double[] u, double[] nu)
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

Each method has a `double` form and a `float` form.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

**Errors:** an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. The method throws a `GumException`.

### `typeBDegreesOfFreedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

```java
double typeBDegreesOfFreedom(double relativeUncertainty)
```

**Inputs:**
- `relativeUncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

Each method has a `double` form and a `float` form.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

**Errors:** the input is not finite or is negative, or the result is too large to store. The method throws a `GumException`.

### `normalCdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

```java
double normalCdf(double z)
```

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

Each method has a `double` form and a `float` form.

**Result:** The cumulative probability, from 0 to 1.

**Errors:** `z` is NaN. The method throws a `GumException`.

### `normalQuantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

```java
double normalQuantile(double p)
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

Each method has a `double` form and a `float` form.

**Result:** The value, in standard deviations, with no unit.

**Errors:** `p` is not finite, or is 0 or 1 or outside that range. The method throws a `GumException`.

### `studentTCdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

```java
double studentTCdf(double t, double nu)
```

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

Each method has a `double` form and a `float` form.

**Result:** The cumulative probability, from 0 to 1.

**Errors:** `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. The method throws a `GumException`.

### `studentTQuantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

```java
double studentTQuantile(double p, double nu)
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The t value, with no unit.

**Errors:** `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. The method throws a `GumException`.

### `coverageFactor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

```java
double coverageFactor(double p, double nu)
```

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

Each method has a `double` form and a `float` form.

**Result:** The coverage factor k, with no unit.

**Errors:** `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. The method throws a `GumException`.

### `expandedUncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

```java
double expandedUncertainty(double uC, double p, double nu)
```

**Inputs:**
- `uC`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

Each method has a `double` form and a `float` form.

**Result:** The expanded uncertainty, in the unit of the result.

**Errors:** `uC` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. The method throws a `GumException`.

### `coverageProbability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

```java
double coverageProbability(double k, double nu)
```

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

Each method has a `double` form and a `float` form.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

**Errors:** `k` is negative or NaN, or `nu` is NaN or not positive. The method throws a `GumException`.

### `uncertaintyBudget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

```java
double uncertaintyBudget(TaylorModel model, double[] x, double[] u, double[] nu, double[] r, double p, double[] c)
```

**Inputs:**
- `model`: your model, a `TaylorModel` object.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.
- `r`: the correlation matrix, or none. If you give it, every `nu` must be infinity.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `c`: an output list, as long as `x`, for the sensitivity coefficients.

Each method has a `double` form and a `float` form.

**Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.

**Errors:** any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. The method throws a `GumException`.

### `uniformOpen`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

```java
double uniformOpen(long bits)
```

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

Each method has a `double` form and a `float` form.

**Result:** A number strictly between 0 and 1, with no unit.

**Errors:** it never fails.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

```java
double sample(Distribution distribution, RandomSource rng)
```

**Inputs:**
- `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom). The numbers are in the unit of the quantity.
- `rng`: your random source.

Each method has a `double` form and a `float` form.

**Result:** One random value, in the unit of the quantity.

**Errors:** a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. The method throws a `GumException`.

### `mcSummary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

```java
McSummaryValues mcSummary(double[] values, double p)
```

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

Each method has a `double` form and a `float` form.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

**Errors:** a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. The method throws a `GumException`.

### `monteCarloFixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

```java
McSummaryValues monteCarloFixed(Model model, Distribution[] inputs, RandomSource rng, double p, double[] values)
```

**Inputs:**
- `model`: your model, a `Model` object.
- `inputs`: one distribution for each input. The list must have at least one value. The inputs are independent.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `values`: a list for the model values. Its length is the number of trials.

Each method has a `double` form and a `float` form.

**Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.

**Errors:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. The method throws a `GumException`.

### `monteCarloAdaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

```java
McResult monteCarloAdaptive(Model model, Distribution[] inputs, RandomSource rng, double p, int significantDigits, double[] values)
```

**Inputs:**
- `model`: your model, a `Model` object.
- `inputs`: one distribution for each input. The list must have at least one value.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `significantDigits`: how many digits must be stable, from 1 to 15.
- `values`: a list for the model values. Its length is the most trials the run can make.

Each method has a `double` form and a `float` form.

**Result:** The summary, the number of trials, the number of batches and the numerical tolerance.

**Errors:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significantDigits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. The method throws a `GumException`.

### `conformityProbability`

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

```java
double conformityProbability(double y, double u, double nu, Double lower, Double upper)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. The method throws a `GumException`.

### `nonconformanceProbability`

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

```java
double nonconformanceProbability(double y, double u, double nu, Double lower, Double upper)
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** The same as for `conformityProbability`: `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. The method throws a `GumException`.

### `acceptanceLimits`

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

```java
double[] acceptanceLimits(double lower, double upper, double u, double minProbability)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `minProbability`: with no unit, strictly between 0 and 1.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** The two acceptance limits, `(A_L, A_U)`. It is a `double[]` (or `float[]`) with the values in this order: `lower`, `upper`.

**Errors:** `lower` is NaN or not below `upper`, `u` is not valid, `minProbability` is outside 0 to 1, or no measured value reaches the probability. The method throws a `GumException`.

### `guardBandSimple`

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

```java
double guardBandSimple(double expandedUncertainty, double multiplier)
```

**Inputs:**
- `expandedUncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

Each method has a `double` form and a `float` form.

**Result:** The width `w = multiplier * expandedUncertainty`.

**Errors:** `expandedUncertainty` is negative or not finite, or `multiplier` is not finite. The method throws a `GumException`.

### `acceptanceLimitsGuarded`

**In plain words:** Moves each tolerance limit inward by a guard band width.

```java
double[] acceptanceLimitsGuarded(double lower, double upper, double w)
```

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** The pair `(lower + w, upper - w)`. It is a `double[]` (or `float[]`) with the values in this order: `lower`, `upper`.

**Errors:** `lower` is NaN or not below `upper`, `w` is not finite, or `w` is so large that no interval is left. The method throws a `GumException`.

### `conformityDecision`

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

```java
ConformityDecision conformityDecision(double y, double u, Double lower, Double upper, Rule rule, double parameter)
```

**Inputs:**
- `y`, `u`, `lower`, `upper`: as in `conformityProbability`, with the normal distribution.
- `rule`: `Gum.Rule.SIMPLE_ACCEPTANCE`, `Gum.Rule.GUARD_BAND` or `Gum.Rule.MIN_PROBABILITY`.
- `parameter`: the width `w` for the guard band, or the probability `p` for the minimum probability. The simple rule does not use it.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** A `ConformityDecision` record with `accept` (true for accept, false for reject) and `probability`.

**Errors:** An input of `conformityProbability` is not valid, `w` is not finite, or `p` is outside 0 to 1. The method throws a `GumException`.

### `measurementCapabilityIndex`

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

```java
double measurementCapabilityIndex(double lower, double upper, double u)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** `(upper - lower) / (4 u)`, with no unit.

**Errors:** A limit is not finite, `lower` is not below `upper`, or `u` is not valid. The method throws a `GumException`.

### `testUncertaintyRatio`

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

```java
double testUncertaintyRatio(double lower, double upper, double expandedUncertainty)
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `expandedUncertainty`: finite and greater than 0.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** `(upper - lower) / (2 U)`, with no unit.

**Errors:** A limit is not finite, `lower` is not below `upper`, or `expandedUncertainty` is not valid. The method throws a `GumException`.

### `consumerRisk`

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

```java
double consumerRisk(double y0, double u0, Double lower, Double upper, Double aLower, Double aUpper, double uM)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `aLower`, `aUpper`: the acceptance limits, `aLower` not above `aUpper`.
- `uM`: the standard uncertainty of the measurement. It must be greater than 0.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** An input is not valid, or `uM` is so small against `u0` that more than two million panels are needed. The method throws a `GumException`.

### `producerRisk`

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

```java
double producerRisk(double y0, double u0, Double lower, Double upper, Double aLower, Double aUpper, double uM)
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `aLower`, `aUpper`: the acceptance limits, `aLower` not above `aUpper`.
- `uM`: the standard uncertainty of the measurement. It must be greater than 0.

Each method has a `double` form and a `float` form. A limit of type `Double` or `Float` that is `null` is absent.

**Result:** The probability, from 0 to 1.

**Errors:** The same as for `consumerRisk`: An input is not valid, or `uM` is so small against `u0` that more than two million panels are needed. The method throws a `GumException`.

### `enNumber`

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

```java
double enNumber(double x, double expandedUX, double xRef, double expandedURef)
```

**Inputs:**
- `x`, `xRef`: the result and the reference, in one unit. Finite.
- `expandedUX`, `expandedURef`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The En number, with no unit.

**Errors:** an input is not finite, an uncertainty is negative, or both uncertainties are 0. The method throws a `GumException`.

### `zetaScore`

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

```java
double zetaScore(double x, double uX, double xRef, double uRef)
```

**Inputs:**
- `x`, `xRef`: the result and the reference, in one unit.
- `uX`, `uRef`: their standard uncertainties, in the same unit. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The zeta score, with no unit.

**Errors:** an input is not finite, an uncertainty is negative, or both are 0. The method throws a `GumException`.

### `zScore`

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

```java
double zScore(double x, double assigned, double sigmaPt)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigmaPt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The z score, with no unit.

**Errors:** an input is not finite or `sigmaPt` is not greater than 0. The method throws a `GumException`.

### `zPrimeScore`

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

```java
double zPrimeScore(double x, double assigned, double sigmaPt, double uAssigned)
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigmaPt`: greater than 0, in the same unit.
- `uAssigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The z' score, with no unit.

**Errors:** an input is not finite, `sigmaPt` is not greater than 0, or `uAssigned` is negative. The method throws a `GumException`.

### `scoreClass`

**In plain words:** Tells you if a score is satisfactory, questionable or unsatisfactory.

```java
ScoreClass scoreClass(double score, Kind kind)
```

**Inputs:**
- `score`: the score, with no unit.
- `kind`: `Gum.Kind.EN`, `Gum.Kind.ZETA`, `Gum.Kind.Z` or `Gum.Kind.Z_PRIME`.

Each method has a `double` form and a `float` form.

**Result:** `Gum.ScoreClass.SATISFACTORY`, `Gum.ScoreClass.QUESTIONABLE` or `Gum.ScoreClass.UNSATISFACTORY`.

**Errors:** the score is not finite. The method throws a `GumException`.

### `degreeOfEquivalence`

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

```java
double[] degreeOfEquivalence(double x, double uX, double xRef, double uRef, double covariance)
```

**Inputs:**
- `x`, `xRef`: in one unit.
- `uX`, `uRef`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

Each method has a `double` form and a `float` form.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a `double[]` (or `float[]`) with the values in this order: `d`, `u_d`, `expanded`.

**Errors:** an input is not finite, an uncertainty is negative, or the variance of the difference is negative. The method throws a `GumException`.

### `pairwiseDegreeOfEquivalence`

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

```java
double[] pairwiseDegreeOfEquivalence(double xI, double uI, double xJ, double uJ)
```

**Inputs:**
- `xI`, `xJ`: in one unit.
- `uI`, `uJ`: standard uncertainties. Each must be finite and not negative.

Each method has a `double` form and a `float` form.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a `double[]` (or `float[]`) with the values in this order: `d`, `u_d`, `expanded`.

**Errors:** an input is not finite or an uncertainty is negative. The method throws a `GumException`.

### `degreeOfEquivalenceToWeightedMean`

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

```java
double[] degreeOfEquivalenceToWeightedMean(double[] values, double[] uncertainties, long i)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

Each method has a `double` form and a `float` form.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2). It is a `double[]` (or `float[]`) with the values in this order: `d`, `u_d`, `expanded`.

**Errors:** a list is too short or has the wrong length, a value is not valid, or `i` is out of range. The method throws a `GumException`.

### `consistencyChiSquare`

**In plain words:** Tells you if several results agree within their uncertainties.

```java
double[] consistencyChiSquare(double[] values, double[] uncertainties)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability. It is a `double[]` (or `float[]`) with the values in this order: `chi_square`, `dof`, `p`.

**Errors:** a list is too short or has the wrong length, or a value is not valid. The method throws a `GumException`.

### `consensusDersimonianLaird`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

```java
double[] consensusDersimonianLaird(double[] values, double[] uncertainties)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). It is a `double[]` (or `float[]`) with the values in this order: `mean`, `u_mean`, `tau2`.

**Errors:** a list is too short or has the wrong length, or a value is not valid. The method throws a `GumException`.

### `consensusMandelPaule`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

```java
double[] consensusMandelPaule(double[] values, double[] uncertainties)
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

Each method has a `double` form and a `float` form.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit). It is a `double[]` (or `float[]`) with the values in this order: `mean`, `u_mean`, `tau2`.

**Errors:** a list is too short or has the wrong length, a value is not valid, or no bracket of the root is found. The method throws a `GumException`.

## C API coverage

Each function of the C header has a Java method. `CoverageTest` compares the header with
`Gum` and fails if a function has no method. `errorKind(code)` returns the numeric C error
kind and `errorKindName(code)` returns its C name, including `"ok"` for a successful status.

## Conformity and comparison

`Gum.conformityProbability`, `Gum.conformityDecision`, `Gum.enNumber`, `Gum.zetaScore`, `Gum.degreeOfEquivalence`,
`Gum.consensusDersimonianLaird` and the other functions of the C library page are static methods, for `double` and `float`.
An absent limit is `null`. The rule is `Gum.Rule`, the score kind is `Gum.Kind`, the class is `Gum.ScoreClass`.
A function with several results returns an array. Example: `Gum.enNumber(1.0, 2.0, 0.0, 2.0)` is 0.35355339.
A rejected input throws `GumException`.

Example for the groups of limits, capability, scores and consensus (the values come from the examples of the function list):

```java
import com.ricemath.gum.Gum;

double w = Gum.guardBandSimple(0.5, 1.0);
double[] a = Gum.acceptanceLimitsGuarded(-2.0, 2.0, 0.5);
System.out.println(w + " " + a[0] + " " + a[1]);
System.out.println(Gum.measurementCapabilityIndex(-2.0, 2.0, 0.5));
System.out.println(Gum.testUncertaintyRatio(-2.0, 2.0, 0.5));
System.out.println(Gum.zScore(12.0, 10.0, 0.5));
System.out.println(Gum.scoreClass(2.5, Gum.Kind.ZETA));
double[] c = Gum.consensusDersimonianLaird(new double[] {10, 12, 11}, new double[] {0.5, 0.5, 0.5});
System.out.printf("%.4f %.4f %.4f%n", c[0], c[1], c[2]);
```

Output:

```text
0.5 -1.5 1.5
2.0
4.0
4.0
QUESTIONABLE
11.0000 0.5774 0.7500
```

## Technical notes

### Tests and the gate

`tools/gate.sh` runs `tools/java_check.sh`. It compiles the Java code with `javac -Xlint:all
-Werror` (a warning is an error) and runs four tests from the repository root:

| Test | What it proves |
| --- | --- |
| `CoverageTest` | each function of the C header has a Java method |
| `ReplayTest` | the rows of `tests/fixtures/values.tsv` and `values_f32.tsv` give the same values as the other bindings |
| `ErrorsTest` | the named errors: kind, input name, message, and the codes of `ErrorKind` |
| `ThreadsTest` | 4 threads get exact results and their own errors |

The fixtures are made by `tools/oracle`, not typed by hand. The foreign function calls are
"restricted" methods of Java; the check turns that one lint off and the tests run with
`--enable-native-access`.

The gate also checks Maven metadata against `Cargo.toml`, builds a jar with the `jar` tool,
and runs all four tests using that jar with no library override or library search path.
It checks an unsupported platform error and verifies that extraction files are removed at shutdown.
The gate downloads nothing and needs no Maven plugins.

`.github/workflows/maven.yml` builds the native libraries on the same five runners as
`c-release.yml`, packages them with Maven, and replays the assembled jar on each runner.
A manual run builds and tests only. A matching `v<version>` tag can publish from the
`maven-central` environment after every replay passes. It requires the environment secrets
`MAVEN_CENTRAL_USERNAME`, `MAVEN_CENTRAL_PASSWORD` (Central user token credentials),
`MAVEN_GPG_PRIVATE_KEY` (an armored signing key) and `MAVEN_GPG_PASSPHRASE`.
An existing version on Maven Central is skipped. No credentials are needed for manual runs.
