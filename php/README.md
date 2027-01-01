# ricemath-gum for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

The PHP package calls the C library of this project (`capi/`, header `capi/include/ricemath_gum.h`)
with the FFI extension of PHP. The class `RiceMath\Gum\Gum` holds one static method for each
function of the C header. A C function with the suffix `_f32` is the method with the suffix `F32`:
it works in `float`. The package needs PHP 8.2 or later with `ext-ffi`. It has no other package.

## Install

The package is not on Packagist. Copy the `php/` folder of this repository into your project and
build the C library with cargo:

```text
cargo build --release -p ricemath-gum-capi
```

Then use a Composer path repository in the `composer.json` of your project (change the path to
the folder that you copied):

```json
{
  "repositories": [{ "type": "path", "url": "../ricemath-gum/php" }],
  "require": { "ricemath/gum": "*@dev" }
}
```

Run `composer update` to link the package. Put the C library where the loader finds it (see
"Find the C library").

## Use

```php
<?php
declare(strict_types=1);

require __DIR__ . '/vendor/autoload.php';

use RiceMath\Gum\Gum;
use RiceMath\Gum\GumException;

$u = Gum::combinedStandardUncertainty([3.0, 4.0], [1.0, 1.0]);
echo "u = $u\n";
printf("k = %.4f\n", Gum::coverageFactor(0.95, 10.0));
try {
    Gum::combinedStandardUncertainty([1.0], [-1.0]);
} catch (GumException $e) {
    echo $e->kind->name, ' ', $e->field, "\n";
}
```

Output:

```text
u = 5
k = 2.2281
InvalidInput u
```

The first call finds the combined standard uncertainty of two inputs: the square root of
(3 * 1)^2 + (4 * 1)^2 is 5. The second call gives the coverage factor for a coverage probability
of 0.95 and 10 degrees of freedom. The third call has a negative standard uncertainty, so it fails.

## Turn on the FFI extension

PHP runs FFI only when the setting `ffi.enable` allows it. The default value is `preload`: FFI
works in a command line program, but a web server (PHP-FPM or Apache) may use FFI only from a
preloaded script. You have two choices:

1. Set `ffi.enable=1` in `php.ini`. Then each script can use FFI. This is simple, but it lets
   each script of the server load any shared library.
2. Keep `ffi.enable=preload`. Set `opcache.preload` to a script of yours that loads the classes
   of this package (for example with `require_once` for each file in `php/src/`), and call the
   functions from your own code. Preloading needs OPcache and a restart of the server after each
   change.

Use `php -d ffi.enable=1 your_script.php` to test a script on the command line.

## Find the C library

The loader tries these places in order:

1. the environment variable `RICEMATH_GUM_LIB` (a path to the shared library);
2. the folder `lib/` of the package (`php/lib/libricemath_gum_capi.so`; the name is
   `libricemath_gum_capi.dylib` on macOS and `ricemath_gum_capi.dll` on Windows);
3. the system search of the operating system, with the plain library name.

When none of them works, the loader throws a `GumException` that names each place that it tried.

## Errors

A function that fails throws a `RiceMath\Gum\GumException`. Read these fields:

- `kind`: a value of the enum `ErrorKind` (`InvalidInput`, `NoValue`, `NoConvergence`,
  `NullPointer`, `Panic`, `UnknownError`, `Loader`).
- `position`: the zero-based position of the argument in the C function (a list counts as two: the list and its length), or `null`.
- `field`: the name of the input that was not valid, or an empty text.
- `reason`: a short text that tells why.
- `expected`, `found`, `index`, `expectedValue`, `foundValue`: more facts of the C error detail.
  Each is `null` when the library did not set it.

## Read a result with a standard uncertainty

A Monte Carlo call (`monteCarloFixed`, `monteCarloAdaptive`, `mcSummary`) returns an object that
holds the `mean` and the `standardUncertainty` of the result, in the unit of the quantity, and the
ends of two coverage intervals. The object `McResult` also holds `trials`, `batches` and
`numericalTolerance`: the note that tells how exact the numbers are. All other calls return plain
numbers, lists, or small arrays. A function that gives two numbers (a value and its uncertainty)
returns them in a list in the order that its section gives.

<!-- functions:begin -->
## Functions

Each function is a static method of `RiceMath\Gum\Gum`. The method with the
suffix `F32` is the same function in `float`. An uncertain value is a number
with its
standard uncertainty: you give both as two inputs.

| Function | Inputs | Result |
| --- | --- | --- |
| `normalCdf` | `z` (the value, in standard deviations, with no unit) | The cumulative probability, from 0 to 1 |
| `normalQuantile` | `p` (the cumulative probability, with no unit) | The value, in standard deviations, with no unit |
| `studentTCdf` | `t` (the value, with no unit); `nu` (the degrees of freedom, with no unit) | The cumulative probability, from 0 to 1 |
| `studentTQuantile` | `p` (the cumulative probability, with no unit); `nu` (the degrees of freedom, with no unit) | The t value, with no unit |
| `coverageFactor` | `p` (the coverage probability, with no unit); `nu` (the degrees of freedom, with no unit) | The coverage factor k, with no unit |
| `expandedUncertainty` | `u_c` (the combined standard uncertainty, in the unit of the result); `p` (the coverage probability, with no unit); `nu` (the degrees of freedom, with no unit) | The expanded uncertainty, in the unit of the result |
| `coverageProbability` | `k` (the coverage factor, with no unit); `nu` (the degrees of freedom, with no unit) | The coverage probability, from 0 to 1 |
| `typeBDegreesOfFreedom` | `relative_uncertainty` (how uncertain the uncertainty itself is, as a fraction with no unit) | The degrees of freedom, with no unit |
| `combinedStandardUncertainty` | `c` (the sensitivity coefficients, in the unit of the result per unit of each input); `u` (the standard uncertainties of the inputs, in the unit of each input) | The combined standard uncertainty, in the unit of the result |
| `combinedStandardUncertaintyCorrelated` | `c` (the sensitivity coefficients, in the unit of the result per unit of each input); `u` (the standard uncertainties, in the unit of each input); `r` (the correlation matrix, with no unit, as a flat list row by row) | The combined standard uncertainty, in the unit of the result |
| `combinedStandardUncertaintyCovariance` | `c` (the sensitivity coefficients, in the unit of the result per unit of each input); `v` (the covariance matrix as a flat list row by row, in the product of the units of the two inputs) | The combined standard uncertainty, in the unit of the result |
| `effectiveDegreesOfFreedom` | `c` (the sensitivity coefficients, in the unit of the result per unit of each input); `u` (the standard uncertainties, in the unit of each input); `nu` (the degrees of freedom of each input, with no unit) | The effective degrees of freedom, with no unit |
| `uniformOpen` | `bits` (64 random bits as an unsigned integer) | A number strictly between 0 and 1, with no unit |
| `mcSummary` | `values` (the model values of all trials, in the unit of the result); `p` (the coverage probability, with no unit) | The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range |
| `sample` | `distribution` (one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom)); `rng` (your random source) | One random value, in the unit of the quantity |
| `monteCarloFixed` | `model` (your model, written with the `Model` trait); `inputs` (one distribution for each input); `rng` (your random source); `p` (the coverage probability, with no unit); `x` (a work list as long as `inputs`); `values` (a list for the model values) | A summary with the mean, the standard uncertainty and the ranges, in the unit of the result |
| `monteCarloAdaptive` | `model` (your model, written with the `Model` trait); `inputs` (one distribution for each input); `rng` (your random source); `p` (the coverage probability, with no unit); `significant_digits` (how many digits must be stable, from 1 to 15); `x` (a work list as long as `inputs`); `values` (a list for the model values) | The summary, the number of trials, the number of batches and the numerical tolerance |
| `sensitivityCoefficients` | `model` (your model, written with the `Model` trait); `x` (the input values, in their own units); `work` (a work list of dual numbers, as long as `x`); `c` (an output list, as long as `x`) | The value of the model at `x`, in the unit of the result |
| `mixedDerivatives` | `model` (your model, written with the `Model` trait); `x` (the input values, in their own units); `i` (the index of the first input, from 0 to the length of `x` minus 1); `j` (the index of the second input, from 0 to the length of `x` minus 1); `work` (a work list of jets, as long as `x`) | The value of the model and its derivatives up to order three along the two chosen inputs |
| `coverageFactorTrapezoidal` | `p` (a number, in the unit of your quantity); `beta` (a number, in the unit of your quantity) | A number |
| `coverageProbabilityTrapezoidal` | `k` (a number, in the unit of your quantity); `beta` (a number, in the unit of your quantity) | A number |
| `coverageFactorArcsine` | `p` (a number, in the unit of your quantity) | A number |
| `typeBRectangular` | `halfWidth` (a number, in the unit of your quantity) | A number |
| `typeBTriangular` | `halfWidth` (a number, in the unit of your quantity) | A number |
| `typeBArcsine` | `halfWidth` (a number, in the unit of your quantity) | A number |
| `typeBTrapezoidal` | `halfWidth` (a number, in the unit of your quantity); `beta` (a number, in the unit of your quantity) | A number |
| `typeBCurvilinearTrapezoidal` | `halfWidth` (a number, in the unit of your quantity); `d` (a number, in the unit of your quantity) | A number |
| `relativeUncertaintyPowerModel` | `p` (a list of numbers, in the unit of your quantity); `x` (a list of numbers, in the unit of your quantity); `u` (a list of numbers, in the unit of your quantity) | A number |
| `typeACovarianceOfMeans` | `x` (a list of numbers, in the unit of your quantity); `y` (a list of numbers, in the unit of your quantity) | A number |
| `typeACorrelation` | `x` (a list of numbers, in the unit of your quantity); `y` (a list of numbers, in the unit of your quantity) | A number |
| `coverageRegionProbability` | `k` (a number, in the unit of your quantity); `m` (a number, in the unit of your quantity) | A number |
| `coverageRegionFactor` | `p` (a number, in the unit of your quantity); `m` (a number, in the unit of your quantity) | A number |
| `uncertaintyContributions` | `c` (a list of numbers, in the unit of your quantity); `u` (a list of numbers, in the unit of your quantity); `contributions` (a list of numbers, in the unit of your quantity) | A number |
| `contributionShares` | `c` (a list of numbers, in the unit of your quantity); `u` (a list of numbers, in the unit of your quantity); `contributions` (a list of numbers, in the unit of your quantity) | A number |
| `outputCovariance` | `c` (a list of numbers, in the unit of your quantity); `m` (a number, in the unit of your quantity); `v` (a list of numbers, in the unit of your quantity); `covariance` (a list of numbers, in the unit of your quantity) | A number |
| `outputCorrelation` | `uY` (a list of numbers, in the unit of your quantity); `m` (a number, in the unit of your quantity); `correlation` (a list of numbers, in the unit of your quantity) | A number |
| `typeAEvaluation` | `values` (a list of numbers, in the unit of your quantity) | A number |
| `gumValidation` | `y` (a number, in the unit of your quantity); `uExpanded` (a number, in the unit of your quantity); `low` (a number, in the unit of your quantity); `high` (a number, in the unit of your quantity); `uMc` (a number, in the unit of your quantity); `significantDigits` (a number, in the unit of your quantity) | A number |
| `mcMultivariateSummary` | `values` (a list of numbers, in the unit of your quantity); `m` (a number, in the unit of your quantity); `estimate` (a list of numbers, in the unit of your quantity); `covariance` (a list of numbers, in the unit of your quantity) | A number |
| `mcCoverageRegionFactor` | `values` (a list of numbers, in the unit of your quantity); `m` (a number, in the unit of your quantity); `estimate` (a list of numbers, in the unit of your quantity); `covariance` (a list of numbers, in the unit of your quantity); `p` (a number, in the unit of your quantity); `work` (a list of numbers, in the unit of your quantity) | A number |
| `secondOrderStandardUncertainty` | `model` (your model, written with the `Model` trait); `x` (the input values, in their own units); `u` (the standard uncertainties, in the unit of each input); `work` (a work list of jets, as long as `x`) | The combined standard uncertainty with second-order terms, in the unit of the result |
| `uncertaintyBudget` | `model` (your model, written with the `Model` trait); `x` (the input values, in their own units); `u` (the standard uncertainties, in the unit of each input); `nu` (the degrees of freedom of each input, with no unit); `r` (the correlation matrix, or none); `p` (the coverage probability, with no unit); `work` (a work list of dual numbers, as long as `x`); `c` (an output list, as long as `x`, for the sensitivity coefficients) | A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty |
| `monteCarloFixedCorrelated` | `model` (a number, in the unit of your quantity); `mean` (a list of numbers, in the unit of your quantity); `v` (a list of numbers, in the unit of your quantity); `rng` (a number, in the unit of your quantity); `p` (a number, in the unit of your quantity); `work` (a list of numbers, in the unit of your quantity); `values` (a list of numbers, in the unit of your quantity) | A number |
| `conformityProbability` | `y` (the measured value); `u` (the standard uncertainty, in the unit of `y`); `nu` (the degrees of freedom, with no unit); `lower`, `upper` (the tolerance limits, in the unit of `y`) | The probability, from 0 to 1 |
| `nonconformanceProbability` | The same as [conformity_probability](#conformity_probability). () | The probability, from 0 to 1 |
| `acceptanceLimits` | `lower`, `upper` (the tolerance limits); `u` (the standard uncertainty, in the unit of the limits); `min_probability` (with no unit, strictly between 0 and 1) | The two acceptance limits, `(A_L, A_U)` |
| `guardBandSimple` | `expanded_uncertainty` (finite and at least 0, in the unit of the measurand); `multiplier` (finite, with no unit) | The width `w = multiplier * expanded_uncertainty` |
| `acceptanceLimitsGuarded` | `lower`, `upper` (the tolerance limits); `w` (the guard band width, finite, in the unit of the limits) | The pair `(lower + w, upper - w)` |
| `conformityDecision` | `y`, `u`, `lower`, `upper` (as in [conformity_probability](#conformity_probability), with the normal distribution); `rule` (`SimpleAcceptance`, `GuardBand(w)` or `MinProbability(p)`) | A `DecisionResult` with `decision` (`Accept` or `Reject`) and `probability` |
| `measurementCapabilityIndex` | `lower`, `upper` (finite tolerance limits, `lower` below `upper`); `u` (the standard uncertainty) | `(upper - lower) / (4 u)`, with no unit |
| `testUncertaintyRatio` | `lower`, `upper` (finite tolerance limits, `lower` below `upper`); `expanded_uncertainty` (finite and greater than 0) | `(upper - lower) / (2 U)`, with no unit |
| `consumerRisk` | `y0`, `u0` (the mean and standard deviation of the true values of the items (the prior)); `lower`, `upper` (the tolerance limits); `a_lower`, `a_upper` (the acceptance limits, `a_lower` not above `a_upper`); `u_m` (the standard uncertainty of the measurement) | The probability, from 0 to 1 |
| `producerRisk` | The same as [consumer_risk](#consumer_risk). () | The probability, from 0 to 1 |
| `enNumber` | `x`, `x_ref` (the result and the reference, in one unit); `expanded_u_x`, `expanded_u_ref` (their expanded uncertainties, in the same unit) | The En number, with no unit |
| `zetaScore` | `x`, `x_ref` (the result and the reference, in one unit); `u_x`, `u_ref` (their standard uncertainties, in the same unit) | The zeta score, with no unit |
| `zScore` | `x`, `assigned` (the result and the assigned value, in one unit); `sigma_pt` (the standard deviation for proficiency assessment, in the same unit) | The z score, with no unit |
| `zPrimeScore` | `x`, `assigned` (the result and the assigned value, in one unit); `sigma_pt` (greater than 0, in the same unit); `u_assigned` (the standard uncertainty of the assigned value) | The z' score, with no unit |
| `degreeOfEquivalence` | `x`, `x_ref` (in one unit); `u_x`, `u_ref` (standard uncertainties); `covariance` (in the square of that unit) | The difference, its standard uncertainty and its expanded uncertainty (k = 2) |
| `pairwiseDegreeOfEquivalence` | `x_i`, `x_j` (in one unit); `u_i`, `u_j` (standard uncertainties) | The difference, its standard uncertainty and its expanded uncertainty (k = 2) |
| `degreeOfEquivalenceToWeightedMean` | `values` (at least two results, in one unit); `uncertainties` (standard uncertainties, one for each result); `i` (the zero-based index of the result) | The difference, its standard uncertainty and its expanded uncertainty (k = 2) |
| `consistencyChiSquare` | `values` (at least two results, in one unit); `uncertainties` (standard uncertainties, one for each result) | The chi-square value, the degrees of freedom (n - 1) and the upper tail probability |
| `consensusDersimonianLaird` | `values` (at least two results, in one unit); `uncertainties` (standard uncertainties, one for each result) | The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit) |
| `consensusMandelPaule` | `values` (at least two results, in one unit); `uncertainties` (standard uncertainties, one for each result) | The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit) |

### `normalCdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

```php
public static function normalCdf(float $z): float;
```

**Inputs:**
- `z`: the value, in standard deviations, with no unit. It can be any number, and it can be infinity. It cannot be NaN.

The method `normalCdfF32` has the same inputs and works in `float`.

**Result:** The cumulative probability, from 0 to 1.

**Errors:** `z` is NaN. The method throws a `GumException`.

### `normalQuantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

```php
public static function normalQuantile(float $p): float;
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.

The method `normalQuantileF32` has the same inputs and works in `float`.

**Result:** The value, in standard deviations, with no unit.

**Errors:** `p` is not finite, or is 0 or 1 or outside that range. The method throws a `GumException`.

### `studentTCdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

```php
public static function studentTCdf(float $t, float $nu): float;
```

**Inputs:**
- `t`: the value, with no unit. It must not be NaN.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0. It can be a fraction.

The method `studentTCdfF32` has the same inputs and works in `float`.

**Result:** The cumulative probability, from 0 to 1.

**Errors:** `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. The method throws a `GumException`.

### `studentTQuantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

```php
public static function studentTQuantile(float $p, float $nu): float;
```

**Inputs:**
- `p`: the cumulative probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be finite and greater than 0.

The method `studentTQuantileF32` has the same inputs and works in `float`.

**Result:** The t value, with no unit.

**Errors:** `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. The method throws a `GumException`.

### `coverageFactor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

```php
public static function coverageFactor(float $p, float $nu): float;
```

**Inputs:**
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity selects the normal distribution.

The method `coverageFactorF32` has the same inputs and works in `float`.

**Result:** The coverage factor k, with no unit.

**Errors:** `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. The method throws a `GumException`.

### `expandedUncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

```php
public static function expandedUncertainty(float $uC, float $p, float $nu): float;
```

**Inputs:**
- `u_c`: the combined standard uncertainty, in the unit of the result. It must be finite and not negative.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

The method `expandedUncertaintyF32` has the same inputs and works in `float`.

**Result:** The expanded uncertainty, in the unit of the result.

**Errors:** `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. The method throws a `GumException`.

### `coverageProbability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

```php
public static function coverageProbability(float $k, float $nu): float;
```

**Inputs:**
- `k`: the coverage factor, with no unit. It must not be negative. Infinity is allowed.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Infinity is allowed.

The method `coverageProbabilityF32` has the same inputs and works in `float`.

**Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1.

**Errors:** `k` is negative or NaN, or `nu` is NaN or not positive. The method throws a `GumException`.

### `typeBDegreesOfFreedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

```php
public static function typeBDegreesOfFreedom(float $relativeUncertainty): float;
```

**Inputs:**
- `relative_uncertainty`: how uncertain the uncertainty itself is, as a fraction with no unit. It must be finite and not negative. A value of 0.25 means 25 percent.

The method `typeBDegreesOfFreedomF32` has the same inputs and works in `float`.

**Result:** The degrees of freedom, with no unit. A value of 0 gives infinity.

**Errors:** the input is not finite or is negative, or the result is too large to store. The method throws a `GumException`.

### `combinedStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

```php
public static function combinedStandardUncertainty(array $c, array $u): float;
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties of the inputs, in the unit of each input. Each must be finite and not negative. The list must be as long as `c`.

The method `combinedStandardUncertaintyF32` has the same inputs and works in `float`.

**Result:** The combined standard uncertainty, in the unit of the result.

**Errors:** an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. The method throws a `GumException`.

### `combinedStandardUncertaintyCorrelated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

```php
public static function combinedStandardUncertaintyCorrelated(array $c, array $u, array $r): float;
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `r`: the correlation matrix, with no unit, as a flat list row by row. It must hold n times n values. Each value is from -1 to 1, the matrix is symmetric, and the diagonal is 1.

The method `combinedStandardUncertaintyCorrelatedF32` has the same inputs and works in `float`.

**Result:** The combined standard uncertainty, in the unit of the result.

**Errors:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. The method throws a `GumException`.

### `combinedStandardUncertaintyCovariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

```php
public static function combinedStandardUncertaintyCovariance(array $c, array $v): float;
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `v`: the covariance matrix as a flat list row by row, in the product of the units of the two inputs. It must hold n times n values. It is symmetric, and the diagonal values are not negative.

The method `combinedStandardUncertaintyCovarianceF32` has the same inputs and works in `float`.

**Result:** The combined standard uncertainty, in the unit of the result.

**Errors:** an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. The method throws a `GumException`.

### `effectiveDegreesOfFreedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

```php
public static function effectiveDegreesOfFreedom(array $c, array $u, array $nu): float;
```

**Inputs:**
- `c`: the sensitivity coefficients, in the unit of the result per unit of each input. Each must be finite.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative.
- `nu`: the degrees of freedom of each input, with no unit. Each must be greater than 0. Infinity is allowed.

The method `effectiveDegreesOfFreedomF32` has the same inputs and works in `float`.

**Result:** The effective degrees of freedom, with no unit. It can be infinity.

**Errors:** an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. The method throws a `GumException`.

### `uniformOpen`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

```php
public static function uniformOpen(int $bits): float;
```

**Inputs:**
- `bits`: 64 random bits as an unsigned integer. Any value is allowed.

The method `uniformOpenF32` has the same inputs and works in `float`.

**Result:** A number strictly between 0 and 1, with no unit.

**Errors:** it never fails. The method throws a `GumException`.

### `mcSummary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

```php
public static function mcSummary(array &$values, float $p): McSummaryValues;
```

**Inputs:**
- `values`: the model values of all trials, in the unit of the result. Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.

The method `mcSummaryF32` has the same inputs and works in `float`.

**Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range.

**Errors:** a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. The method throws a `GumException`.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

```php
public static function sample(Distribution $distribution, callable $rng): float;
```

**Inputs:**
- `distribution`: one of normal (mean and standard deviation), rectangular (lower and upper), triangular (lower, mode and upper), arcsine (lower and upper) or Student t (mean, scale and degrees of freedom). The numbers are in the unit of the quantity.
- `rng`: your random source.

The method `sampleF32` has the same inputs and works in `float`.

**Result:** One random value, in the unit of the quantity.

**Errors:** a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. The method throws a `GumException`.

### `monteCarloFixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

```php
public static function monteCarloFixed(callable $model, array $inputs, callable $rng, float $p, array &$x, array &$values): McSummaryValues;
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `inputs`: one distribution for each input. The list must have at least one value. The inputs are independent.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the number of trials.

The method `monteCarloFixedF32` has the same inputs and works in `float`.

**Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result.

**Errors:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. The method throws a `GumException`.

### `monteCarloAdaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

```php
public static function monteCarloAdaptive(callable $model, array $inputs, callable $rng, float $p, int $significantDigits, array &$x, array &$values): McResult;
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `inputs`: one distribution for each input. The list must have at least one value.
- `rng`: your random source.
- `p`: the coverage probability, with no unit. It must be finite and strictly between 0 and 1.
- `significant_digits`: how many digits must be stable, from 1 to 15.
- `x`: a work list as long as `inputs`.
- `values`: a list for the model values. Its length is the most trials the run can make.

The method `monteCarloAdaptiveF32` has the same inputs and works in `float`.

**Result:** The summary, the number of trials, the number of batches and the numerical tolerance.

**Errors:** `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. The method throws a `GumException`.

### `sensitivityCoefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

```php
public static function sensitivityCoefficients(callable $model, array $x, array &$c): float;
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `work`: a work list of dual numbers, as long as `x`.
- `c`: an output list, as long as `x`. The function writes the coefficients here.

The method `sensitivityCoefficientsF32` has the same inputs and works in `float`.

**Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`.

**Errors:** an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. The method throws a `GumException`.

### `mixedDerivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

```php
public static function mixedDerivatives(callable $model, array $x, int $i, int $j): float;
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `i`: the index of the first input, from 0 to the length of `x` minus 1.
- `j`: the index of the second input, from 0 to the length of `x` minus 1.
- `work`: a work list of jets, as long as `x`.

The method `mixedDerivativesF32` has the same inputs and works in `float`.

**Result:** The value of the model and its derivatives up to order three along the two chosen inputs.

**Errors:** an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. The method throws a `GumException`.

### `coverageFactorTrapezoidal`

**In plain words:** Coverage factor trapezoidal.

```php
public static function coverageFactorTrapezoidal(float $p, float $beta): float;
```

**Inputs:**
- `p`: a number, in the unit of your quantity.
- `beta`: a number, in the unit of your quantity.

The method `coverageFactorTrapezoidalF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `coverageProbabilityTrapezoidal`

**In plain words:** Coverage probability trapezoidal.

```php
public static function coverageProbabilityTrapezoidal(float $k, float $beta): float;
```

**Inputs:**
- `k`: a number, in the unit of your quantity.
- `beta`: a number, in the unit of your quantity.

The method `coverageProbabilityTrapezoidalF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `coverageFactorArcsine`

**In plain words:** Coverage factor arcsine.

```php
public static function coverageFactorArcsine(float $p): float;
```

**Inputs:**
- `p`: a number, in the unit of your quantity.

The method `coverageFactorArcsineF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeBRectangular`

**In plain words:** Type b rectangular.

```php
public static function typeBRectangular(float $halfWidth): float;
```

**Inputs:**
- `halfWidth`: a number, in the unit of your quantity.

The method `typeBRectangularF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeBTriangular`

**In plain words:** Type b triangular.

```php
public static function typeBTriangular(float $halfWidth): float;
```

**Inputs:**
- `halfWidth`: a number, in the unit of your quantity.

The method `typeBTriangularF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeBArcsine`

**In plain words:** Type b arcsine.

```php
public static function typeBArcsine(float $halfWidth): float;
```

**Inputs:**
- `halfWidth`: a number, in the unit of your quantity.

The method `typeBArcsineF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeBTrapezoidal`

**In plain words:** Type b trapezoidal.

```php
public static function typeBTrapezoidal(float $halfWidth, float $beta): float;
```

**Inputs:**
- `halfWidth`: a number, in the unit of your quantity.
- `beta`: a number, in the unit of your quantity.

The method `typeBTrapezoidalF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeBCurvilinearTrapezoidal`

**In plain words:** Type b curvilinear trapezoidal.

```php
public static function typeBCurvilinearTrapezoidal(float $halfWidth, float $d): float;
```

**Inputs:**
- `halfWidth`: a number, in the unit of your quantity.
- `d`: a number, in the unit of your quantity.

The method `typeBCurvilinearTrapezoidalF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `relativeUncertaintyPowerModel`

**In plain words:** Relative uncertainty power model.

```php
public static function relativeUncertaintyPowerModel(array $p, array $x, array $u): float;
```

**Inputs:**
- `p`: a list of numbers, in the unit of your quantity.
- `x`: a list of numbers, in the unit of your quantity.
- `u`: a list of numbers, in the unit of your quantity.

The method `relativeUncertaintyPowerModelF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeACovarianceOfMeans`

**In plain words:** Type a covariance of means.

```php
public static function typeACovarianceOfMeans(array $x, array $y): float;
```

**Inputs:**
- `x`: a list of numbers, in the unit of your quantity.
- `y`: a list of numbers, in the unit of your quantity.

The method `typeACovarianceOfMeansF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeACorrelation`

**In plain words:** Type a correlation.

```php
public static function typeACorrelation(array $x, array $y): float;
```

**Inputs:**
- `x`: a list of numbers, in the unit of your quantity.
- `y`: a list of numbers, in the unit of your quantity.

The method `typeACorrelationF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `coverageRegionProbability`

**In plain words:** Coverage region probability; delegates to the core.

```php
public static function coverageRegionProbability(float $k, int $m): float;
```

**Inputs:**
- `k`: a number, in the unit of your quantity.
- `m`: a number, in the unit of your quantity.

The method `coverageRegionProbabilityF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `coverageRegionFactor`

**In plain words:** Coverage region factor; delegates to the core.

```php
public static function coverageRegionFactor(float $p, int $m): float;
```

**Inputs:**
- `p`: a number, in the unit of your quantity.
- `m`: a number, in the unit of your quantity.

The method `coverageRegionFactorF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `uncertaintyContributions`

**In plain words:** Uncertainty contributions; delegates to the core.

```php
public static function uncertaintyContributions(array $c, array $u, array &$contributions): float;
```

**Inputs:**
- `c`: a list of numbers, in the unit of your quantity.
- `u`: a list of numbers, in the unit of your quantity.
- `contributions`: a list of numbers, in the unit of your quantity.

The method `uncertaintyContributionsF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `contributionShares`

**In plain words:** Contribution shares; delegates to the core.

```php
public static function contributionShares(array $c, array $u, array &$contributions): float;
```

**Inputs:**
- `c`: a list of numbers, in the unit of your quantity.
- `u`: a list of numbers, in the unit of your quantity.
- `contributions`: a list of numbers, in the unit of your quantity.

The method `contributionSharesF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `outputCovariance`

**In plain words:** Output covariance; delegates to the core.

```php
public static function outputCovariance(array $c, int $m, array $v, array &$covariance): int;
```

**Inputs:**
- `c`: a list of numbers, in the unit of your quantity.
- `m`: a number, in the unit of your quantity.
- `v`: a list of numbers, in the unit of your quantity.
- `covariance`: a list of numbers, in the unit of your quantity.

The method `outputCovarianceF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `outputCorrelation`

**In plain words:** Output correlation; delegates to the core.

```php
public static function outputCorrelation(array $uY, int $m, array &$correlation): int;
```

**Inputs:**
- `uY`: a list of numbers, in the unit of your quantity.
- `m`: a number, in the unit of your quantity.
- `correlation`: a list of numbers, in the unit of your quantity.

The method `outputCorrelationF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `typeAEvaluation`

**In plain words:** Type a evaluation; delegates to the core.

```php
public static function typeAEvaluation(array $values): float;
```

**Inputs:**
- `values`: a list of numbers, in the unit of your quantity.

The method `typeAEvaluationF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `gumValidation`

**In plain words:** Gum validation; delegates to the core.

```php
public static function gumValidation(float $y, float $uExpanded, float $low, float $high, float $uMc, int $significantDigits): float;
```

**Inputs:**
- `y`: a number, in the unit of your quantity.
- `uExpanded`: a number, in the unit of your quantity.
- `low`: a number, in the unit of your quantity.
- `high`: a number, in the unit of your quantity.
- `uMc`: a number, in the unit of your quantity.
- `significantDigits`: a number, in the unit of your quantity.

The method `gumValidationF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `mcMultivariateSummary`

**In plain words:** Mc multivariate summary; delegates to the core.

```php
public static function mcMultivariateSummary(array $values, int $m, array &$estimate, array &$covariance): int;
```

**Inputs:**
- `values`: a list of numbers, in the unit of your quantity.
- `m`: a number, in the unit of your quantity.
- `estimate`: a list of numbers, in the unit of your quantity.
- `covariance`: a list of numbers, in the unit of your quantity.

The method `mcMultivariateSummaryF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `mcCoverageRegionFactor`

**In plain words:** Mc coverage region factor; delegates to the core.

```php
public static function mcCoverageRegionFactor(array $values, int $m, array $estimate, array $covariance, float $p, array &$work): float;
```

**Inputs:**
- `values`: a list of numbers, in the unit of your quantity.
- `m`: a number, in the unit of your quantity.
- `estimate`: a list of numbers, in the unit of your quantity.
- `covariance`: a list of numbers, in the unit of your quantity.
- `p`: a number, in the unit of your quantity.
- `work`: a list of numbers, in the unit of your quantity.

The method `mcCoverageRegionFactorF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `secondOrderStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

```php
public static function secondOrderStandardUncertainty(callable $model, array $x, array $u): float;
```

**Inputs:**
- `model`: your model, written with the `Model` trait.
- `x`: the input values, in their own units. Each must be finite. The list must have at least one value.
- `u`: the standard uncertainties, in the unit of each input. Each must be finite and not negative. The list must be as long as `x`.
- `work`: a work list of jets, as long as `x`.

The method `secondOrderStandardUncertaintyF32` has the same inputs and works in `float`.

**Result:** The combined standard uncertainty with second-order terms, in the unit of the result.

**Errors:** an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. The method throws a `GumException`.

### `uncertaintyBudget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

```php
public static function uncertaintyBudget(callable $model, array $x, array $u, array $nu, array $r, float $p, array &$c): float;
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

The method `uncertaintyBudgetF32` has the same inputs and works in `float`.

**Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty.

**Errors:** any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. The method throws a `GumException`.

### `monteCarloFixedCorrelated`

**In plain words:** Monte carlo fixed correlated; delegates to the core.

```php
public static function monteCarloFixedCorrelated(callable $model, array $mean, array $v, callable $rng, float $p, array &$work, array &$values): McSummaryValues;
```

**Inputs:**
- `model`: a number, in the unit of your quantity.
- `mean`: a list of numbers, in the unit of your quantity.
- `v`: a list of numbers, in the unit of your quantity.
- `rng`: a number, in the unit of your quantity.
- `p`: a number, in the unit of your quantity.
- `work`: a list of numbers, in the unit of your quantity.
- `values`: a list of numbers, in the unit of your quantity.

The method `monteCarloFixedCorrelatedF32` has the same inputs and works in `float`.

**Result:** A number, in the unit of your quantity.

**Errors:** an input is not valid. The method throws a `GumException`.

### `conformityProbability`

**In plain words:** Tells you how likely it is that the true value is inside a tolerance, given a measured value and its standard uncertainty.

```php
public static function conformityProbability(float $y, float $u, float $nu, ?float $lower, ?float $upper): float;
```

**Inputs:**
- `y`: the measured value.
- `u`: the standard uncertainty, in the unit of `y`. It must be finite and greater than 0.
- `nu`: the degrees of freedom, with no unit. It must be greater than 0. Use infinity for the normal distribution.
- `lower`, `upper`: the tolerance limits, in the unit of `y`. `lower` must be below `upper`. A limit of minus or plus infinity is one-sided.

The method `conformityProbabilityF32` has the same inputs and works in `float`.

**Result:** The probability, from 0 to 1.

**Errors:** `y` or `u` is not finite, `u` is 0 or negative, `nu` is NaN or not above 0, or `lower` is NaN or not below `upper`. The method throws a `GumException`.

### `nonconformanceProbability`

**In plain words:** Tells you how likely it is that the true value is outside a tolerance.

```php
public static function nonconformanceProbability(float $y, float $u, float $nu, ?float $lower, ?float $upper): float;
```

**Inputs:**
- The same as [conformity_probability](#conformity_probability).

The method `nonconformanceProbabilityF32` has the same inputs and works in `float`.

**Result:** The probability, from 0 to 1.

**Errors:** The same as [conformity_probability](#conformity_probability). The method throws a `GumException`.

### `acceptanceLimits`

**In plain words:** Gives the range of measured values for which the conformity probability is at least a chosen value.

```php
public static function acceptanceLimits(float $lower, float $upper, float $u, float $minProbability): array;
```

**Inputs:**
- `lower`, `upper`: the tolerance limits. A limit of minus or plus infinity is one-sided.
- `u`: the standard uncertainty, in the unit of the limits. It must be finite and greater than 0.
- `min_probability`: with no unit, strictly between 0 and 1.

The method `acceptanceLimitsF32` has the same inputs and works in `float`.

**Result:** The two acceptance limits, `(A_L, A_U)`.

**Errors:** `lower` is NaN or not below `upper`, `u` is not valid, `min_probability` is outside 0 to 1, or no measured value reaches the probability. The method throws a `GumException`.

### `guardBandSimple`

**In plain words:** Gives the width of a guard band as a multiple of the expanded uncertainty.

```php
public static function guardBandSimple(float $expandedUncertainty, float $multiplier): float;
```

**Inputs:**
- `expanded_uncertainty`: finite and at least 0, in the unit of the measurand.
- `multiplier`: finite, with no unit. A negative value relaxes the acceptance.

The method `guardBandSimpleF32` has the same inputs and works in `float`.

**Result:** The width `w = multiplier * expanded_uncertainty`.

**Errors:** `expanded_uncertainty` is negative or not finite, or `multiplier` is not finite. The method throws a `GumException`.

### `acceptanceLimitsGuarded`

**In plain words:** Moves each tolerance limit inward by a guard band width.

```php
public static function acceptanceLimitsGuarded(float $lower, float $upper, float $w): array;
```

**Inputs:**
- `lower`, `upper`: the tolerance limits.
- `w`: the guard band width, finite, in the unit of the limits. Negative widens the interval.

The method `acceptanceLimitsGuardedF32` has the same inputs and works in `float`.

**Result:** The pair `(lower + w, upper - w)`.

**Errors:** `lower` is NaN or not below `upper`, `w` is not finite, or `w` is so large that no interval is left. The method throws a `GumException`.

### `conformityDecision`

**In plain words:** Says accept or reject for a measured value by a chosen rule, and gives the conformity probability.

```php
public static function conformityDecision(float $y, float $u, ?float $lower, ?float $upper, int $rule, float $parameter): array;
```

**Inputs:**
- `y`, `u`, `lower`, `upper`: as in [conformity_probability](#conformity_probability), with the normal distribution.
- `rule`: `SimpleAcceptance`, `GuardBand(w)` or `MinProbability(p)`.

The method `conformityDecisionF32` has the same inputs and works in `float`.

**Result:** A `DecisionResult` with `decision` (`Accept` or `Reject`) and `probability`.

**Errors:** An input of [conformity_probability](#conformity_probability) is not valid, `w` is not finite, or `p` is outside 0 to 1. The method throws a `GumException`.

### `measurementCapabilityIndex`

**In plain words:** Gives the tolerance width divided by four standard uncertainties.

```php
public static function measurementCapabilityIndex(float $lower, float $upper, float $u): float;
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `u`: the standard uncertainty. It must be finite and greater than 0.

The method `measurementCapabilityIndexF32` has the same inputs and works in `float`.

**Result:** `(upper - lower) / (4 u)`, with no unit.

**Errors:** A limit is not finite, `lower` is not below `upper`, or `u` is not valid. The method throws a `GumException`.

### `testUncertaintyRatio`

**In plain words:** Gives the tolerance width divided by two expanded uncertainties.

```php
public static function testUncertaintyRatio(float $lower, float $upper, float $expandedUncertainty): float;
```

**Inputs:**
- `lower`, `upper`: finite tolerance limits, `lower` below `upper`.
- `expanded_uncertainty`: finite and greater than 0.

The method `testUncertaintyRatioF32` has the same inputs and works in `float`.

**Result:** `(upper - lower) / (2 U)`, with no unit.

**Errors:** A limit is not finite, `lower` is not below `upper`, or `expanded_uncertainty` is not valid. The method throws a `GumException`.

### `consumerRisk`

**In plain words:** Gives the chance that an item is out of tolerance and still accepted.

```php
public static function consumerRisk(float $y0, float $u0, ?float $lower, ?float $upper, ?float $aLower, ?float $aUpper, float $uM): float;
```

**Inputs:**
- `y0`, `u0`: the mean and standard deviation of the true values of the items (the prior). `u0` must be greater than 0.
- `lower`, `upper`: the tolerance limits.
- `a_lower`, `a_upper`: the acceptance limits, `a_lower` not above `a_upper`.
- `u_m`: the standard uncertainty of the measurement. It must be greater than 0.

The method `consumerRiskF32` has the same inputs and works in `float`.

**Result:** The probability, from 0 to 1.

**Errors:** An input is not valid, or `u_m` is so small against `u0` that more than two million panels are needed. The method throws a `GumException`.

### `producerRisk`

**In plain words:** Gives the chance that an item is in tolerance and still rejected.

```php
public static function producerRisk(float $y0, float $u0, ?float $lower, ?float $upper, ?float $aLower, ?float $aUpper, float $uM): float;
```

**Inputs:**
- The same as [consumer_risk](#consumer_risk).

The method `producerRiskF32` has the same inputs and works in `float`.

**Result:** The probability, from 0 to 1.

**Errors:** The same as [consumer_risk](#consumer_risk). The method throws a `GumException`.

### `enNumber`

**In plain words:** Tells you how far a laboratory result is from a reference, in units of their combined expanded uncertainty.

```php
public static function enNumber(float $x, float $expandedUX, float $xRef, float $expandedURef): float;
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit. Finite.
- `expanded_u_x`, `expanded_u_ref`: their expanded uncertainties, in the same unit. Each must be finite and not negative.

The method `enNumberF32` has the same inputs and works in `float`.

**Result:** The En number, with no unit.

**Errors:** an input is not finite, an uncertainty is negative, or both uncertainties are 0. The method throws a `GumException`.

### `zetaScore`

**In plain words:** Tells you how far a result is from a reference, in units of their combined standard uncertainty.

```php
public static function zetaScore(float $x, float $uX, float $xRef, float $uRef): float;
```

**Inputs:**
- `x`, `x_ref`: the result and the reference, in one unit.
- `u_x`, `u_ref`: their standard uncertainties, in the same unit. Each must be finite and not negative.

The method `zetaScoreF32` has the same inputs and works in `float`.

**Result:** The zeta score, with no unit.

**Errors:** an input is not finite, an uncertainty is negative, or both are 0. The method throws a `GumException`.

### `zScore`

**In plain words:** Tells you how far a result is from the assigned value, in units of the standard deviation for proficiency assessment.

```php
public static function zScore(float $x, float $assigned, float $sigmaPt): float;
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: the standard deviation for proficiency assessment, in the same unit. It must be greater than 0.

The method `zScoreF32` has the same inputs and works in `float`.

**Result:** The z score, with no unit.

**Errors:** an input is not finite or `sigma_pt` is not greater than 0. The method throws a `GumException`.

### `zPrimeScore`

**In plain words:** Tells you how far a result is from the assigned value, when the assigned value has its own uncertainty.

```php
public static function zPrimeScore(float $x, float $assigned, float $sigmaPt, float $uAssigned): float;
```

**Inputs:**
- `x`, `assigned`: the result and the assigned value, in one unit.
- `sigma_pt`: greater than 0, in the same unit.
- `u_assigned`: the standard uncertainty of the assigned value. Each must be finite and not negative.

The method `zPrimeScoreF32` has the same inputs and works in `float`.

**Result:** The z' score, with no unit.

**Errors:** an input is not finite, `sigma_pt` is not greater than 0, or `u_assigned` is negative. The method throws a `GumException`.

### `degreeOfEquivalence`

**In plain words:** Tells you the difference between a result and a reference, with its uncertainty.

```php
public static function degreeOfEquivalence(float $x, float $uX, float $xRef, float $uRef, float $covariance): array;
```

**Inputs:**
- `x`, `x_ref`: in one unit.
- `u_x`, `u_ref`: standard uncertainties. Each must be finite and not negative.
- `covariance`: in the square of that unit. Finite.

The method `degreeOfEquivalenceF32` has the same inputs and works in `float`.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

**Errors:** an input is not finite, an uncertainty is negative, or the variance of the difference is negative. The method throws a `GumException`.

### `pairwiseDegreeOfEquivalence`

**In plain words:** Tells you the difference between two independent results, with its uncertainty.

```php
public static function pairwiseDegreeOfEquivalence(float $xI, float $uI, float $xJ, float $uJ): array;
```

**Inputs:**
- `x_i`, `x_j`: in one unit.
- `u_i`, `u_j`: standard uncertainties. Each must be finite and not negative.

The method `pairwiseDegreeOfEquivalenceF32` has the same inputs and works in `float`.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

**Errors:** an input is not finite or an uncertainty is negative. The method throws a `GumException`.

### `degreeOfEquivalenceToWeightedMean`

**In plain words:** Tells you how far result number `i` is from the weighted mean of all results.

```php
public static function degreeOfEquivalenceToWeightedMean(array $values, array $uncertainties, int $i): array;
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.
- `i`: the zero-based index of the result.

The method `degreeOfEquivalenceToWeightedMeanF32` has the same inputs and works in `float`.

**Result:** The difference, its standard uncertainty and its expanded uncertainty (k = 2).

**Errors:** a list is too short or has the wrong length, a value is not valid, or `i` is out of range. The method throws a `GumException`.

### `consistencyChiSquare`

**In plain words:** Tells you if several results agree within their uncertainties.

```php
public static function consistencyChiSquare(array $values, array $uncertainties): array;
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

The method `consistencyChiSquareF32` has the same inputs and works in `float`.

**Result:** The chi-square value, the degrees of freedom (n - 1) and the upper tail probability.

**Errors:** a list is too short or has the wrong length, or a value is not valid. The method throws a `GumException`.

### `consensusDersimonianLaird`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty that covers the disagreement.

```php
public static function consensusDersimonianLaird(array $values, array $uncertainties): array;
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

The method `consensusDersimonianLairdF32` has the same inputs and works in `float`.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

**Errors:** a list is too short or has the wrong length, or a value is not valid. The method throws a `GumException`.

### `consensusMandelPaule`

**In plain words:** Gives a consensus value of several results that disagree, with a dark uncertainty found by the Mandel-Paule method.

```php
public static function consensusMandelPaule(array $values, array $uncertainties): array;
```

**Inputs:**
- `values`: at least two results, in one unit. Finite.
- `uncertainties`: standard uncertainties, one for each result. Finite and greater than 0.

The method `consensusMandelPauleF32` has the same inputs and works in `float`.

**Result:** The mean, its standard uncertainty and the dark variance `tau2` (the square of the unit).

**Errors:** a list is too short or has the wrong length, a value is not valid, or no bracket of the root is found. The method throws a `GumException`.

Not in this language: acceptance_limits_guarded_i64, acceptance_limits_guarded_ratio, acceptance_limits_i64, acceptance_limits_ratio, conformity_probability_i64, conformity_probability_ratio, consumer_risk_i64, consumer_risk_ratio, coverage_factor_arcsine_i64, coverage_factor_arcsine_ratio, coverage_factor_i64, coverage_factor_ratio, coverage_factor_trapezoidal_i64, coverage_factor_trapezoidal_ratio, coverage_probability_i64, coverage_probability_ratio, coverage_probability_trapezoidal_i64, coverage_probability_trapezoidal_ratio, coverage_region_factor_i64, coverage_region_factor_ratio, coverage_region_probability_i64, coverage_region_probability_ratio, degree_of_equivalence_i64, degree_of_equivalence_ratio, en_number_i64, en_number_ratio, error_kind, error_kind_name, expanded_uncertainty_i64, expanded_uncertainty_ratio, guard_band_simple_i64, guard_band_simple_ratio, measurement_capability_index_i64, measurement_capability_index_ratio, nonconformance_probability_i64, nonconformance_probability_ratio, normal_cdf_i64, normal_cdf_ratio, normal_quantile_i64, normal_quantile_ratio, pairwise_degree_of_equivalence_i64, pairwise_degree_of_equivalence_ratio, producer_risk_i64, producer_risk_ratio, score_class, student_t_cdf_i64, student_t_cdf_ratio, student_t_quantile_i64, student_t_quantile_ratio, test_uncertainty_ratio_i64, test_uncertainty_ratio_ratio, type_b_arcsine_i64, type_b_arcsine_ratio, type_b_curvilinear_trapezoidal_i64, type_b_curvilinear_trapezoidal_ratio, type_b_degrees_of_freedom_i64, type_b_degrees_of_freedom_ratio, type_b_rectangular_i64, type_b_rectangular_ratio, type_b_trapezoidal_i64, type_b_trapezoidal_ratio, type_b_triangular_i64, type_b_triangular_ratio, version, z_prime_score_i64, z_prime_score_ratio, z_score_i64, z_score_ratio, zeta_score_i64, zeta_score_ratio, scoreclass

<!-- functions:end -->

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
