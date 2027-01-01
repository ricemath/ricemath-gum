# @ricemath/gum, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-gum/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-gum/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-gum/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-gum/blob/main/vb/README.md)

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

## Install

```sh
npm install @ricemath/gum
```

- Package: `@ricemath/gum` on npm, release 0.1.1 (2026-12-11).
- Node 22 or later, or a browser with WebAssembly. The package is an ES module only.
- It works on every platform that runs Node or a browser. The same input gives the same bits everywhere.
- TypeScript types come with the package (`gum.d.ts`).

```js
import { load } from '@ricemath/gum';
```

## Quick start

First program, for Node. It gets a result:

```js
import { load } from '@ricemath/gum';

const gum = await load();
console.log(gum.f64.normalCdf(0));
console.log(gum.f64.combinedStandardUncertainty([3, 4], [1, 1]));
console.log(gum.f64.typeBRectangular(1));
```

```text
0.5
5
0.5773502691896258
```

Second program. It shows an error. An input that is not valid throws `GumError`:

```js
import { load, GumError } from '@ricemath/gum';

const gum = await load();
try {
  gum.f64.normalQuantile(-1);
} catch (error) {
  if (error instanceof GumError) console.log(error.status, error.code, error.input);
}
```

```text
257 invalid_input p
```

In a browser, `load()` with no argument loads the file `gum.wasm` that is next to `gum.js`.
Some bundlers move the file.
Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`:

```js
import { load } from '@ricemath/gum';

const bytes = await (await fetch('/assets/gum.wasm')).arrayBuffer();
const gum = await load(bytes);
console.log(gum.f64.normalCdf(0));
```

The examples in the Functions section use the `gum` object from `load()`.

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` and `f32` have the same members. `gum.call(name, args)` calls a module function by its snake_case name and gives an array of numbers.

| Function | What it does |
|---|---|
| [`combinedStandardUncertainty`](#combinedstandarduncertainty) | Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. |
| [`combinedStandardUncertaintyCorrelated`](#combinedstandarduncertaintycorrelated) | Tells you how uncertain a result is when some inputs are linked to each other. |
| [`combinedStandardUncertaintyCovariance`](#combinedstandarduncertaintycovariance) | Tells you how uncertain a result is when you know the covariance table of the inputs. |
| [`sensitivityCoefficients`](#sensitivitycoefficients) | Tells you how much the result changes when you change one input a little. |
| [`mixedDerivatives`](#mixedderivatives) | Tells you how the result changes when you change two inputs together. |
| [`secondOrderStandardUncertainty`](#secondorderstandarduncertainty) | Tells you how uncertain a result is when the model bends a lot. |
| [`effectiveDegreesOfFreedom`](#effectivedegreesoffreedom) | Tells you how much data supports the final uncertainty. |
| [`typeBDegreesOfFreedom`](#typebdegreesoffreedom) | Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. |
| [`normalCdf`](#normalcdf) | Tells you how likely it is that a normal value is at or below a given number. |
| [`normalQuantile`](#normalquantile) | Tells you which value has a given share of the normal values below it. |
| [`studentTCdf`](#studenttcdf) | Tells you how likely it is that a Student t value is at or below a given number. |
| [`studentTQuantile`](#studenttquantile) | Tells you which Student t value has a given share of the values below it. |
| [`coverageFactor`](#coveragefactor) | Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. |
| [`expandedUncertainty`](#expandeduncertainty) | Tells you the wide range around your result that holds the true value with the chance you want. |
| [`coverageProbability`](#coverageprobability) | Tells you how likely it is that the true value is inside a range of a given width. |
| [`uncertaintyBudget`](#uncertaintybudget) | Does the whole job in one call. |
| [`uniformOpen`](#uniformopen) | Turns random bits into a random number between 0 and 1. |
| [`sample`](#sample) | Draws one random value from a distribution that you describe. |
| [`mcSummary`](#mcsummary) | Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. |
| [`monteCarloFixed`](#montecarlofixed) | Finds the uncertainty of a result by trying a fixed number of random inputs. |
| [`monteCarloAdaptive`](#montecarloadaptive) | Finds the uncertainty by trying batches of random inputs until the answer is stable. |
| [`typeAEvaluation`](#typeaevaluation) | Finds the mean of repeated readings and the uncertainty of that mean. |
| [`typeACovarianceOfMeans`](#typeacovarianceofmeans) | Tells you how two sets of repeated readings vary together. |
| [`typeACorrelation`](#typeacorrelation) | Tells you how strongly two sets of repeated readings are linked, as one number from -1 to 1. |
| [`typeBRectangular`](#typebrectangular) | Turns the limits of a device, such as "plus or minus 1", into a standard uncertainty. |
| [`typeBTriangular`](#typebtriangular) | Turns limits into a standard uncertainty when values near the middle are most likely. |
| [`typeBArcsine`](#typebarcsine) | Turns limits into a standard uncertainty when values near the two ends are most likely. |
| [`typeBTrapezoidal`](#typebtrapezoidal) | Turns limits into a standard uncertainty for a trapezoid-shaped spread. |
| [`typeBCurvilinearTrapezoidal`](#typebcurvilineartrapezoidal) | Turns limits into a standard uncertainty when the limits themselves are not exactly known (a curved trapezoid). |
| [`uncertaintyContributions`](#uncertaintycontributions) | Shows how much each input adds to the uncertainty of the result. |
| [`contributionShares`](#contributionshares) | Shows what share of the total variance each input causes. |
| [`relativeUncertaintyPowerModel`](#relativeuncertaintypowermodel) | Finds the relative uncertainty of a result that is a product of inputs, each raised to a power. |
| [`outputCovariance`](#outputcovariance) | Finds how several results vary together when they share the same inputs. |
| [`outputCorrelation`](#outputcorrelation) | Turns the covariance matrix of several results into a correlation matrix. |
| [`coverageFactorTrapezoidal`](#coveragefactortrapezoidal) | Finds the coverage factor for a result with a trapezoid-shaped spread. |
| [`coverageProbabilityTrapezoidal`](#coverageprobabilitytrapezoidal) | Finds the coverage probability for a given coverage factor when the spread is a trapezoid. |
| [`coverageFactorArcsine`](#coveragefactorarcsine) | Finds the coverage factor for a result with an arcsine spread. |
| [`coverageRegionProbability`](#coverageregionprobability) | Finds the coverage probability of a region around several results at once. |
| [`coverageRegionFactor`](#coverageregionfactor) | Finds the coverage factor of a region around several results at once. |
| [`mcMultivariateSummary`](#mcmultivariatesummary) | Turns the Monte Carlo values of several results into an estimate and a covariance matrix. |
| [`mcCoverageRegionFactor`](#mccoverageregionfactor) | Finds the coverage factor of a region around several results from Monte Carlo values. |
| [`monteCarloFixedCorrelated`](#montecarlofixedcorrelated) | Finds the uncertainty by trying a fixed number of random inputs that are linked to each other. |
| [`gumValidation`](#gumvalidation) | Checks if the simple GUM range agrees with the Monte Carlo range for the same result. |

### `combinedStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.
- **Call:** `gum.f64.combinedStandardUncertainty(c, u)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number[] or typed array | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. |

- **Result:** The combined standard uncertainty, in the unit of the result. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.combinedStandardUncertainty([3, 4], [1, 1])));
```

```text
5
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combinedStandardUncertaintyCorrelated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.
- **Call:** `gum.f64.combinedStandardUncertaintyCorrelated(c, u, r)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number[] or typed array | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. |
| `r` | number[] or typed array | none | The correlation matrix, row by row. | Square, symmetric, from -1 to 1. |

- **Result:** The combined standard uncertainty, in the unit of the result. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.combinedStandardUncertaintyCorrelated([3, 4], [1, 1], [1, 0, 0, 1])));
```

```text
5
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combinedStandardUncertaintyCovariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.
- **Call:** `gum.f64.combinedStandardUncertaintyCovariance(c, v)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number[] or typed array | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. |
| `v` | number[] or typed array | products of input units | The covariance matrix, row by row. | Square, symmetric, not negative. |

- **Result:** The combined standard uncertainty, in the unit of the result. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.combinedStandardUncertaintyCovariance([3, 4], [1, 0, 0, 1])));
```

```text
5
```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `sensitivityCoefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.
- **Call:** `gum.f64.sensitivityCoefficients(model, x)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `x` | number[] or typed array | unit of each input | The input values. | Finite. At least one value. |

- **Result:** The value of the model at `x`, in the unit of the result. The function also fills `c`. Type `Sensitivity`, an object with the fields `value`, `c`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.sensitivityCoefficients(1, [2, 3])));
```

```text
{"value":6,"c":[3,2]}
```

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `mixedDerivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.
- **Call:** `gum.f64.mixedDerivatives(model, i, j, x)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `i` | number | index | The first input, counted from 0. | Less than the number of inputs. |
| `j` | number | index | The second input, counted from 0. | Less than the number of inputs. |
| `x` | number[] or typed array | unit of each input | The input values. | Finite. At least one value. |

- **Result:** The value of the model and its derivatives up to order three along the two chosen inputs. Type `Derivatives`, an object with the fields `value`, `d_i`, `d_j`, `d_ii`, `d_ij`, `d_jj`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.mixedDerivatives(1, 0, 1, [2, 3])));
```

```text
{"value":6,"d_i":3,"d_j":2,"d_ii":0,"d_ij":1,"d_jj":0}
```

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `secondOrderStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.
- **Call:** `gum.f64.secondOrderStandardUncertainty(model, x, u)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `x` | number[] or typed array | unit of each input | The input values. | Finite. At least one value. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. |

- **Result:** The combined standard uncertainty with second-order terms, in the unit of the result. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.secondOrderStandardUncertainty(1, [1, 2], [0.1, 0.1])));
```

```text
0.22383029285599393
```

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `effectiveDegreesOfFreedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.
- **Call:** `gum.f64.effectiveDegreesOfFreedom(c, u, nu)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number[] or typed array | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. |
| `nu` | number[] or typed array | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** The effective degrees of freedom, with no unit. It can be infinity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.effectiveDegreesOfFreedom([3, 4], [1, 1], [10, 20])));
```

```text
29.904306220095695
```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `typeBDegreesOfFreedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.
- **Call:** `gum.f64.typeBDegreesOfFreedom(relative_uncertainty)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_uncertainty` | number | none | The relative uncertainty of a Type B value. | Finite, greater than 0. |

- **Result:** The degrees of freedom, with no unit. A value of 0 gives infinity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: the input is not finite or is negative, or the result is too large to store. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeBDegreesOfFreedom(0.1)));
```

```text
49.99999999999999
```

- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `normalCdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.
- **Call:** `gum.f64.normalCdf(z)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | number | none | The value to test. | Finite. |

- **Result:** The cumulative probability, from 0 to 1. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `z` is NaN. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.normalCdf(1.96)));
```

```text
0.9750021048517795
```

- **Method:** It evaluates the normal distribution function with the error function.

### `normalQuantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.
- **Call:** `gum.f64.normalQuantile(p)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |

- **Result:** The value, in standard deviations, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `p` is not finite, or is 0 or 1 or outside that range. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.normalQuantile(0.975)));
```

```text
1.9599639845400538
```

- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `studentTCdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.
- **Call:** `gum.f64.studentTCdf(t, nu)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | number | none | The t value. | Finite. |
| `nu` | number | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** The cumulative probability, from 0 to 1. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.studentTCdf(2, 10)));
```

```text
0.9633059826146297
```

- **Method:** It uses the regularized incomplete beta function.

### `studentTQuantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.
- **Call:** `gum.f64.studentTQuantile(p, nu)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `nu` | number | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** The t value, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.studentTQuantile(0.975, 10)));
```

```text
2.228138851986275
```

- **Method:** It searches for the value whose cumulative probability equals `p`.

### `coverageFactor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.
- **Call:** `gum.f64.coverageFactor(p, nu)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `nu` | number | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** The coverage factor k, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.coverageFactor(0.95, 10)));
```

```text
2.228138851986275
```

- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `expandedUncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.
- **Call:** `gum.f64.expandedUncertainty(u_c, p, nu)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_c` | number | unit of the result | The combined standard uncertainty. | Finite, 0 or more. |
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `nu` | number | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** The expanded uncertainty, in the unit of the result. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.expandedUncertainty(0.5, 0.95, 10)));
```

```text
1.1140694259931374
```

- **Method:** It multiplies `u_c` by the coverage factor.

### `coverageProbability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.
- **Call:** `gum.f64.coverageProbability(k, nu)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | none | The coverage factor. | Finite, 0 or more. |
| `nu` | number | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |

- **Result:** The coverage probability, from 0 to 1. A `k` of infinity gives 1. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `k` is negative or NaN, or `nu` is NaN or not positive. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.coverageProbability(2, 10)));
```

```text
0.9266119652292596
```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `uncertaintyBudget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.
- **Call:** `gum.f64.uncertaintyBudget(model, p, x, u, nu, r)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `x` | number[] or typed array | unit of each input | The input values. | Finite. At least one value. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. |
| `nu` | number[] or typed array | none | The degrees of freedom. | Greater than 0. Infinity is allowed. |
| `r` | number[] or typed array | none | The correlation matrix, row by row. | Square, symmetric, from -1 to 1. |

- **Result:** A budget with the result `y`, the combined standard uncertainty, the effective degrees of freedom, the coverage factor and the expanded uncertainty. Type `Budget`, an object with the fields `y`, `combined_standard_uncertainty`, `effective_degrees_of_freedom`, `coverage_factor`, `expanded_uncertainty`, `c`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.uncertaintyBudget(1, 0.95, [2, 3], [0.1, 0.1], [Infinity, Infinity], [])));
```

```text
{"y":6,"combined_standard_uncertainty":0.360555127546399,"effective_degrees_of_freedom":null,"coverage_factor":1.9599639845400538,"expanded_uncertainty":0.7066750644321875,"c":[3,2]}
```

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `uniformOpen`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.
- **Call:** `gum.f64.uniformOpen(bits)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | bigint | none | 64 random bits. | Any value. |

- **Result:** A number strictly between 0 and 1, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: it never fails. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.uniformOpen(1n)));
```

```text
1.1102230246251565e-16
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.
- **Call:** `gum.f64.sample(kind, a, b, c, seed)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | number | none | The distribution kind, 0 to 4. | One of 0, 1, 2, 3, 4. |
| `a` | number | unit of the quantity | The first parameter of the distribution. | See the distribution table. |
| `b` | number | unit of the quantity | The second parameter of the distribution. | See the distribution table. |
| `c` | number | unit of the quantity | The third parameter of the distribution. | See the distribution table. |
| `seed` | bigint | none | The seed of the random source. | Any 64-bit integer. Pass a `bigint`. |

- **Result:** One random value, in the unit of the quantity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.sample(0, 10, 2, 0, 1n)));
```

```text
9.94350050780829
```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `mcSummary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.
- **Call:** `gum.f64.mcSummary(p, values)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `values` | number[] or typed array | unit of the result | The model values of all trials. The function sorts them in place. | Finite. Enough values for `p`. |

- **Result:** The mean, the standard uncertainty, and the ends of the symmetric range and of the shortest range. Type `McSummary`, an object with the fields `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.mcSummary(0.95, Array.from({ length: 100 }, (_, i) => i / 99))));
```

```text
{"mean":0.5,"standard_uncertainty":0.29304537349375775,"symmetric_low":0.020202020202020204,"symmetric_high":0.9797979797979798,"shortest_low":0,"shortest_high":0.9595959595959596}
```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `monteCarloFixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.
- **Call:** `gum.f64.monteCarloFixed(model, p, seed, trials, distributions)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `seed` | bigint | none | The seed of the random source. | Any 64-bit integer. Pass a `bigint`. |
| `trials` | number | count | The number of trials. | 1 or more. |
| `distributions` | number[] or typed array | none | The input distributions as flat numbers: `kind, a, b, c` for each input. | Kind 0 to 4, see Number types. |

- **Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result. Type `McSummary`, an object with the fields `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.monteCarloFixed(1, 0.95, 1n, 1000, [0, 2, 0.1, 0, 1, 1, 3, 0])));
```

```text
{"mean":3.946606403230882,"standard_uncertainty":1.1671884000615118,"symmetric_low":2.057433601124368,"symmetric_high":6.03781138104792,"shortest_low":2.0052062352308866,"shortest_high":5.934159846873366}
```

- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `monteCarloAdaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.
- **Call:** `gum.f64.monteCarloAdaptive(model, p, seed, capacity, significant_digits, distributions)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `seed` | bigint | none | The seed of the random source. | Any 64-bit integer. Pass a `bigint`. |
| `capacity` | number | count | The most trials the run can make. | 1 or more. |
| `significant_digits` | number | digits | How many digits must be stable. | From 1 to 15 (1 to 6 for `gum_validation`). |
| `distributions` | number[] or typed array | none | The input distributions as flat numbers: `kind, a, b, c` for each input. | Kind 0 to 4, see Number types. |

- **Result:** The summary, the number of trials, the number of batches and the numerical tolerance. Type `McResult`, an object with the fields `summary`, `trials`, `batches`, `numerical_tolerance`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.monteCarloAdaptive(1, 0.95, 1n, 200000, 2, [0, 2, 0.1, 0, 1, 1, 3, 0])));
```

```text
{"summary":{"mean":3.9918187969989507,"standard_uncertainty":1.1779509302441482,"symmetric_low":2.0778475989296554,"symmetric_high":6.0312781511322635,"shortest_low":2.0258621997942377,"shortest_high":5.944798516342439},"trials":20000,"batches":2,"numerical_tolerance":0.05}
```

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

### `typeAEvaluation`

**In plain words:** Finds the mean of repeated readings and the uncertainty of that mean. Use it when you measured the same thing many times.
- **Call:** `gum.f64.typeAEvaluation(values)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | number[] or typed array | unit of the result | The values. | Finite. Enough values for the chosen `p`. |

- **Result:** The mean, the standard deviation, the standard uncertainty of the mean and the degrees of freedom. Type `TypeA`, an object with the fields `mean`, `standard_deviation`, `standard_uncertainty`, `degrees_of_freedom`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input names `values` for fewer than two observations, nonfinite entries, or a count above `u32::MAX`. Nonfinite arithmetic gives no value. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeAEvaluation([9.8, 10.1, 10.0, 9.9, 10.2])));
```

```text
{"mean":10,"standard_deviation":0.1581138830084184,"standard_uncertainty":0.07071067811865449,"degrees_of_freedom":4}
```

- **Method:** Evaluate repeated observations with compensated mean and squared-deviation sums.

### `typeACovarianceOfMeans`

**In plain words:** Tells you how two sets of repeated readings vary together. Use it when you read two quantities at the same times.
- **Call:** `gum.f64.typeACovarianceOfMeans(x, y)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number[] or typed array | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. |
| `y` | number[] or typed array | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. |

- **Result:** The covariance of the two means, in the product of the two units. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input names `x` for its count or nonfinite entries, then `y` for a different length or nonfinite entries. Nonfinite arithmetic gives no value. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeACovarianceOfMeans([1, 2, 3, 4], [2, 4, 5, 9])));
```

```text
0.9166666666666666
```

- **Method:** Covariance of the means of paired observations, in the product of their units.

### `typeACorrelation`

**In plain words:** Tells you how strongly two sets of repeated readings are linked, as one number from -1 to 1.
- **Call:** `gum.f64.typeACorrelation(x, y)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | number[] or typed array | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. |
| `y` | number[] or typed array | unit of the readings | The readings. | Finite. At least 2 values. Same length for `x` and `y`. |

- **Result:** The correlation, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Inputs are checked in order, as for `type_a_covariance_of_means`. A zero uncertainty or nonfinite arithmetic gives no value. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeACorrelation([1, 2, 3, 4], [2, 4, 5, 9])));
```

```text
0.9647638212377322
```

- **Method:** Dimensionless correlation of the means of paired observations.

### `typeBRectangular`

**In plain words:** Turns the limits of a device, such as "plus or minus 1", into a standard uncertainty. Use it when every value inside the limits is equally likely.
- **Call:** `gum.f64.typeBRectangular(half_width)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | unit of the quantity | The half width of the limits. | Finite, 0 or more. |

- **Result:** The standard uncertainty, in the unit of the quantity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input names `"half_width"` for a nonfinite or negative width. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeBRectangular(1)));
```

```text
0.5773502691896258
```

- **Method:** Standard uncertainty of rectangular bounds: `a / sqrt(3)`.

### `typeBTriangular`

**In plain words:** Turns limits into a standard uncertainty when values near the middle are most likely.
- **Call:** `gum.f64.typeBTriangular(half_width)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | unit of the quantity | The half width of the limits. | Finite, 0 or more. |

- **Result:** The standard uncertainty, in the unit of the quantity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input names `"half_width"` for a nonfinite or negative width. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeBTriangular(1)));
```

```text
0.4082482904638631
```

- **Method:** Standard uncertainty of symmetric triangular bounds: `a / sqrt(6)`.

### `typeBArcsine`

**In plain words:** Turns limits into a standard uncertainty when values near the two ends are most likely. A value that swings up and down, like a room temperature, can do this.
- **Call:** `gum.f64.typeBArcsine(half_width)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | unit of the quantity | The half width of the limits. | Finite, 0 or more. |

- **Result:** The standard uncertainty, in the unit of the quantity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input names `"half_width"` for a nonfinite or negative width. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeBArcsine(1)));
```

```text
0.7071067811865475
```

- **Method:** Standard uncertainty of symmetric arcsine bounds: `a / sqrt(2)`.

### `typeBTrapezoidal`

**In plain words:** Turns limits into a standard uncertainty for a trapezoid-shaped spread. It lies between the rectangular and the triangular case.
- **Call:** `gum.f64.typeBTrapezoidal(half_width, beta)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | unit of the quantity | The half width of the limits. | Finite, 0 or more. |
| `beta` | number | none | The ratio of the top width to the base width. | From 0 to 1. |

- **Result:** The standard uncertainty, in the unit of the quantity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input names `"half_width"` for a nonfinite or negative width, then `"beta"` for a nonfinite ratio or one outside `[0, 1]`. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeBTrapezoidal(1, 0.5)));
```

```text
0.45643546458763845
```

- **Method:** Standard uncertainty of symmetric trapezoidal bounds: `a sqrt((1 + beta^2)/6)`.

### `typeBCurvilinearTrapezoidal`

**In plain words:** Turns limits into a standard uncertainty when the limits themselves are not exactly known (a curved trapezoid).
- **Call:** `gum.f64.typeBCurvilinearTrapezoidal(half_width, d)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | number | unit of the quantity | The half width of the limits. | Finite, 0 or more. |
| `d` | number | unit of the quantity | The uncertainty of the limits. | Finite, 0 or more. |

- **Result:** The standard uncertainty, in the unit of the quantity. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input names `"half_width"` for a nonfinite or negative width, then `"d"` for a nonfinite value or one outside `[0, half_width]`. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.typeBCurvilinearTrapezoidal(1, 0.1)));
```

```text
0.5783117190965824
```

- **Method:** Standard uncertainty for a rectangular density whose half-width is uniform in `[a - d, a + d]`: `sqrt(a^2/3 + d^2/9)`.

### `uncertaintyContributions`

**In plain words:** Shows how much each input adds to the uncertainty of the result.
- **Call:** `gum.f64.uncertaintyContributions(c, u)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number[] or typed array | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. |

- **Result:** The combined standard uncertainty, and the contribution of each input in the unit of the result. Type `Contributions`, an object with the fields `combined_standard_uncertainty`, `contributions`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input: empty/nonfinite `c`, mismatched/invalid `u`, then mismatched `out`. Require finite nonnegative `u`. no value: nonfinite contribution or result. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.uncertaintyContributions([3, 4], [1, 1])));
```

```text
{"combined_standard_uncertainty":5,"contributions":[3,4]}
```

- **Method:** Writes `out[i] = |c[i]| u[i]` and returns the combined standard uncertainty.

### `contributionShares`

**In plain words:** Shows what share of the total variance each input causes. The shares add up to 1.
- **Call:** `gum.f64.contributionShares(c, u)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | number[] or typed array | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. Same length as `c`. |

- **Result:** The combined standard uncertainty, and the share of each input, with no unit. Type `Shares`, an object with the fields `combined_standard_uncertainty`, `shares`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: As `uncertainty_contributions`; zero combined uncertainty also gives no value. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.contributionShares([3, 4], [1, 1])));
```

```text
{"combined_standard_uncertainty":5,"shares":[0.36,0.64]}
```

- **Method:** Writes the independent variance shares `(a[i]/m)^2 / sum (a[j]/m)^2`.

### `relativeUncertaintyPowerModel`

**In plain words:** Finds the relative uncertainty of a result that is a product of inputs, each raised to a power. A relative uncertainty is the uncertainty divided by the value.
- **Call:** `gum.f64.relativeUncertaintyPowerModel(p, x, u)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number[] or typed array | none | The power of each input. | Finite. |
| `x` | number[] or typed array | unit of each input | The input values. | Finite, not 0. |
| `u` | number[] or typed array | unit of each input | The standard uncertainties. | Finite, 0 or more. |

- **Result:** The relative uncertainty, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input: empty/nonfinite `p`, mismatched/nonfinite/zero `x`, then invalid `u`. Require matching finite nonnegative `u`. no value: nonfinite term or result. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.relativeUncertaintyPowerModel([1, 2], [2, 3], [0.1, 0.1])));
```

```text
0.08333333333333333
```

- **Method:** Relative combined uncertainty `sqrt(sum (p[i] u[i] / x[i])^2)` of a power model.

### `outputCovariance`

**In plain words:** Finds how several results vary together when they share the same inputs.
- **Call:** `gum.f64.outputCovariance(m, c, v)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | count | The number of outputs. | 1 or more. |
| `c` | number[] or typed array | result unit per input unit | The sensitivity coefficients. | Finite. At least one value. |
| `v` | number[] or typed array | products of input units | The covariance matrix, row by row. | Square, symmetric, not negative. |

- **Result:** The covariance matrix of the outputs, row by row, in the products of the output units. Type `number[]`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input for zero `m`, empty, nonrectangular or nonfinite `c`, invalid `v` (as in `combined_standard_uncertainty_covariance`), or an `out` length other than `m * m`, checked in that order. no value for a negative variance beyond G6 rounding tolerance or a nonfinite result. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.outputCovariance(2, [1, 2, 3, 4], [1, 0, 0, 1])));
```

```text
[5,11,11,25]
```

- **Method:** Compute `out = c v c^T` in row-major order (`c` is `m x n`). Uses scaled nested sums, G6 diagonals, and bitwise symmetric output.

### `outputCorrelation`

**In plain words:** Turns the covariance matrix of several results into a correlation matrix.
- **Call:** `gum.f64.outputCorrelation(m, u_y)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | count | The number of outputs. | 1 or more. |
| `u_y` | number[] or typed array | products of output units | The covariance matrix of the outputs, row by row. | Square, symmetric, m by m. |

- **Result:** The correlation matrix of the outputs, with no unit. Type `number[]`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: an invalid input for zero `m`, a wrong-sized, nonfinite or asymmetric `u_y`, or a wrong-sized `out`, in that order. no value for any nonpositive diagonal or a nonfinite correlation. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.outputCorrelation(2, [1, 0.5, 0.5, 4])));
```

```text
[1,0.25,0.25,1]
```

- **Method:** Convert row-major `m x m` covariance to bitwise symmetric correlation. Divide by the larger standard uncertainty first; the diagonal is exactly one.

### `coverageFactorTrapezoidal`

**In plain words:** Finds the coverage factor for a result with a trapezoid-shaped spread.
- **Call:** `gum.f64.coverageFactorTrapezoidal(p, beta)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `beta` | number | none | The ratio of the top width to the base width. | From 0 to 1. |

- **Result:** The coverage factor, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Returns an invalid input for nonfinite `p` or `p` outside `(0, 1)`, then for nonfinite `beta` or `beta` outside `[0, 1]`, with that argument's name. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.coverageFactorTrapezoidal(0.95, 0.5)));
```

```text
1.7666261613087355
```

- **Method:** Coverage factor of a symmetric trapezoid with unit base half-width.

### `coverageProbabilityTrapezoidal`

**In plain words:** Finds the coverage probability for a given coverage factor when the spread is a trapezoid.
- **Call:** `gum.f64.coverageProbabilityTrapezoidal(k, beta)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | none | The coverage factor. | Finite, 0 or more. |
| `beta` | number | none | The ratio of the top width to the base width. | From 0 to 1. |

- **Result:** The coverage probability, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Returns an invalid input for NaN or negative `k`, then for nonfinite `beta` or `beta` outside `[0, 1]`, with that argument's name. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.coverageProbabilityTrapezoidal(2, 0.5)));
```

```text
0.9898780333562938
```

- **Method:** Central coverage probability of a symmetric trapezoidal output.

### `coverageFactorArcsine`

**In plain words:** Finds the coverage factor for a result with an arcsine spread.
- **Call:** `gum.f64.coverageFactorArcsine(p)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |

- **Result:** The coverage factor, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Returns an invalid input named `p` for nonfinite `p` or `p` outside `(0, 1)`. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.coverageFactorArcsine(0.95)));
```

```text
1.4098540139302147
```

- **Method:** Coverage factor `sqrt(2) sin(pi p / 2)` of a symmetric arcsine output.

### `coverageRegionProbability`

**In plain words:** Finds the coverage probability of a region around several results at once.
- **Call:** `gum.f64.coverageRegionProbability(k, m)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | number | none | The coverage factor. | Finite, 0 or more. |
| `m` | number | count | The number of outputs. | From 1 to 100. |

- **Result:** The coverage probability, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Returns an invalid input with name `k` or `m`, checked in that order, and no value if the result is not finite. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.coverageRegionProbability(2, 2)));
```

```text
0.8646647167633873
```

- **Method:** The probability `P(chi2_m <= k^2)` that a normal `m`-output vector lies in the hyperellipsoid of coverage factor `k`.

### `coverageRegionFactor`

**In plain words:** Finds the coverage factor of a region around several results at once.
- **Call:** `gum.f64.coverageRegionFactor(p, m)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `m` | number | count | The number of outputs. | From 1 to 100. |

- **Result:** The coverage factor, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Returns an invalid input with name `p` or `m`, checked in that order, no convergence if the search fails within 200 steps, and no value if the result is not finite. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.coverageRegionFactor(0.95, 2)));
```

```text
2.447746830680817
```

- **Method:** The coverage factor `k >= 0` of a hyperellipsoidal region with probability `p` for `m` outputs, so that `P(chi2_m <= k^2) = p`.

### `mcMultivariateSummary`

**In plain words:** Turns the Monte Carlo values of several results into an estimate and a covariance matrix.
- **Call:** `gum.f64.mcMultivariateSummary(m, values)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | count | The number of outputs. | 1 or more. |
| `values` | number[] or typed array | unit of the result | The values. | Finite. Enough values for the chosen `p`. |

- **Result:** The estimate of each output and the covariance matrix of the outputs. Type `MultivariateSummary`, an object with the fields `estimate`, `covariance`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Checks run in this order; the first failure is returned and names its argument: `values` holds a nonfinite entry (an invalid input, name `values`); `m` is zero or does not divide `values.len()` (name `m`); fewer than two trials or more than `u32::MAX` trials (name `values`); `m * m` overflows (name `m`); `estimate.len() != m` (name `estimate`); `covariance.len() != m * m` (name `covariance`). A nonfinite mean or covariance entry gives no value. On an error the output buffers can hold partial results. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.mcMultivariateSummary(2, [1, 2, 2, 3, 3, 4, 4, 6])));
```

```text
{"estimate":[2.5,3.75],"covariance":[1.6666666666666667,2.1666666666666665,2.1666666666666665,2.9166666666666665]}
```

- **Method:** Estimates and unbiased covariance of row-major Monte Carlo output trials.

### `mcCoverageRegionFactor`

**In plain words:** Finds the coverage factor of a region around several results from Monte Carlo values.
- **Call:** `gum.f64.mcCoverageRegionFactor(m, p, estimate, covariance, values)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | number | count | The number of outputs. | 1 or more. |
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `estimate` | number[] or typed array | unit of each output | The estimate of each output. | Finite. |
| `covariance` | number[] or typed array | products of output units | The covariance matrix of the outputs. | Square, symmetric. |
| `values` | number[] or typed array | unit of the result | The values. | Finite. Enough values for the chosen `p`. |

- **Result:** The coverage factor, with no unit. Type `number`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Checks run in this order; the first failure is returned and names its argument: `values` holds a nonfinite entry (an invalid input, name `values`); `m` is zero or does not divide `values.len()` (name `m`); fewer than two trials or more than `u32::MAX` trials (name `values`); `m * m` overflows (name `m`); `estimate.len() != m` (name `estimate`); `estimate` holds a nonfinite entry (name `estimate`); `covariance.len() != m * m` (name `covariance`); `covariance` holds a nonfinite entry (name `covariance`); `p` is not finite or not in `(0, 1)` (name `p`); the `work` length overflows or is not `m * m + values.len() / m` (name `work`); the rank `floor(p M + 1/2)` is zero (name `values`). The function does not check that `covariance` is symmetric: it reads only the lower triangle and the diagonal. A nonpositive Cholesky pivot or a nonfinite intermediate or result gives no value. On an error `work` can hold partial results. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.mcCoverageRegionFactor(2, 0.95, [2.5, 3.75], [1.25, 1.75, 1.75, 2.9], [1, 2, 2, 3, 3, 4, 4, 6])));
```

```text
1.4395215254459457
```

- **Method:** Empirical hyperellipsoidal coverage factor, dimensionless.

### `monteCarloFixedCorrelated`

**In plain words:** Finds the uncertainty by trying a fixed number of random inputs that are linked to each other. The inputs follow a normal spread with a covariance matrix.
- **Call:** `gum.f64.monteCarloFixedCorrelated(model, p, seed, trials, mean, v)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | number | none | The model. In JavaScript, a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares. | One of 0, 1, 2. |
| `p` | number | none | The coverage probability. | Finite, strictly between 0 and 1. |
| `seed` | bigint | none | The seed of the random source. | Any 64-bit integer. Pass a `bigint`. |
| `trials` | number | count | The number of trials. | 1 or more. |
| `mean` | number[] or typed array | unit of each input | The mean of each input. | Finite. |
| `v` | number[] or typed array | products of input units | The covariance matrix, row by row. | Square, symmetric, not negative. |

- **Result:** A summary with the mean, the standard uncertainty and the ranges, in the unit of the result. Type `McSummary`, an object with the fields `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: Returns an invalid input for an empty or nonfinite `mean`, a `v` of the wrong length, nonfinite, not symmetric or with a negative diagonal, an invalid `p`, a short `work`, or too few values for the summary. A matrix that is not positive semidefinite (a pivot below `-n eps max v_ii`) and nonfinite model results give no value. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.monteCarloFixedCorrelated(0, 0.95, 1n, 1000, [1, 2], [1, 0.5, 0.5, 1])));
```

```text
{"mean":3.077586143561443,"standard_uncertainty":1.7767613265912328,"symmetric_low":-0.35543246669316486,"symmetric_high":6.660027998366191,"shortest_low":-0.585043806516385,"shortest_high":6.325701096735777}
```

- **Method:** Propagates normal inputs with covariance matrix `v` (multivariate normal by a Cholesky factor) through `model` for `values.len()` trials.

### `gumValidation`

**In plain words:** Checks if the simple GUM range agrees with the Monte Carlo range for the same result.
- **Call:** `gum.f64.gumValidation(y, u_expanded, low, high, u_mc, significant_digits)`. The same call on `gum.f32` rounds each argument to single precision (32 bits) and gives a `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | number | unit of the result | The result value. | Finite. |
| `u_expanded` | number | unit of the result | The expanded uncertainty of the GUM method. | Finite, 0 or more. |
| `low` | number | unit of the result | The low end of the Monte Carlo range. | Finite. |
| `high` | number | unit of the result | The high end of the Monte Carlo range. | Finite, not below `low`. |
| `u_mc` | number | unit of the result | The standard uncertainty of the Monte Carlo method. | Finite, greater than 0. |
| `significant_digits` | number | digits | How many digits must be stable. | From 1 to 15 (1 to 6 for `gum_validation`). |

- **Result:** The two differences of the range ends, the numerical tolerance and `passed`. Type `GumValidation`, an object with the fields `d_low`, `d_high`, `delta`, `passed`.
- **Errors:** It throws `GumError` with `code` `invalid_input` when an input is not valid: First invalid input gives an invalid input: `y`, `low` finite; `u_expanded` finite and nonnegative; `high` finite and >= `low`; `u_mc` finite and positive; `significant_digits` in `1..=6`. Nonfinite differences give no value. Correct the input that `error.input` names.
- **Example:**

```js
console.log(JSON.stringify(gum.f64.gumValidation(10, 0.5, 9.5, 10.5, 0.25, 2)));
```

```text
{"d_low":0,"d_high":0,"delta":0.005,"passed":true}
```

- **Method:** Validate a GUM coverage interval by Monte Carlo (JCGM 101, as recalled; text not read). At equal coverage probabilities, compare `y -+ u_expanded` with `[low, high]`. If rounding exact `u_mc` to `significant_digits` gives integer `c` times `10^l`, delta is `10^l / 2`.

## Errors

An input that is not valid throws `GumError`.
`GumError` extends `Error`. It has these fields:

- `status`: the complete encoded status. It is the status kind plus 256 times (the position of the input plus 1).
- `code`: the name of the status kind, for example `invalid_input`.
- `input`: the name of the input.
- `reason`: a short text that says why.

`STATUS` holds the status kinds `OK` (0), `INVALID_INPUT` (1), `NO_VALUE` (2), `NO_CONVERGENCE` (3), `NULL_POINTER` (4), `PANIC` (5), `UNKNOWN_ERROR` (6) and `BAD_CALL` (100).
A wrong call gives status 100. A wrong call is, for example, an unknown name, a wrong count of arguments, or a list longer than 16,777,216 values.

## Number types

- Arguments and results are JavaScript numbers (64-bit floats).
- `gum.f32` rounds each argument to a 32-bit float and widens the result to a 64-bit number.
- Pass a `bigint` for `bits` and `seed` to keep all 64 bits.
- A list is an array or a typed array of numbers.
- A matrix is a flat list, row by row.
- A distribution list is flat numbers `kind, a, b, c` for each input. The kinds are: 0 normal (`a` mean, `b` standard deviation), 1 rectangular (`a` lower, `b` upper), 2 triangular (`a` lower, `b` mode, `c` upper), 3 arcsine (`a` lower, `b` upper), 4 Student t (`a` mean, `b` scale, `c` degrees of freedom). Fields that a kind does not use are ignored.
- A model is a number: 0 sums the inputs, 1 multiplies them, 2 sums their squares.
- `nameF32` (for example `normalCdfF32`) rounds each number argument with `Math.fround` and gives a single-precision result. It is the same as the function of `gum.f32`.
- `nameRatio` (for example `zScoreRatio`) takes for each real argument a `bigint` or `{ num, den }` with `bigint` parts, also mixed. An exact result is `{ num, den }`; each other result is a number. A `bigint` outside the range of a 64-bit integer, a denominator of 0, and an integer that a 64-bit float cannot hold (above 2^53) in a rounded form are errors (`GumError`, code `invalid_input`).

```js
const gum = await load();
console.log(gum.f64.normalCdfF32(0.1));
console.log(gum.f64.zScoreRatio(12n, { num: 10n, den: 1n }, { num: 1n, den: 2n }));
console.log(gum.f64.normalCdfRatio(1n));
```

```text
0.539827823638916
{ num: 4n, den: 1n }
0.841344746068543
```


<!-- @generated by tools/gen_wasm_number_forms.py: begin -->
Functions with no `F32` form: `scoreClass`. Reason: the function is withdrawn by the owner, and no form is added to it.

Functions with no `Ratio` form because an input is not a plain real number (a model, a seed, a random source or a buffer) or the function is withdrawn: `uniformOpen`, `mcSummary`, `sample`, `monteCarloFixed`, `monteCarloAdaptive`, `uncertaintyBudget`, `sensitivityCoefficients`, `mixedDerivatives`, `secondOrderStandardUncertainty`, `uncertaintyContributions`, `contributionShares`, `outputCovariance`, `outputCorrelation`, `monteCarloFixedCorrelated`, `mcMultivariateSummary`, `mcCoverageRegionFactor`, `conformityDecision`, `scoreClass`.

Functions with no `Ratio` form because the input is a list, a structure or an array, and the C library gives no entry point for it (the module would allocate the list): `combinedStandardUncertainty`, `combinedStandardUncertaintyCorrelated`, `combinedStandardUncertaintyCovariance`, `effectiveDegreesOfFreedom`, `relativeUncertaintyPowerModel`, `typeAEvaluation`, `typeACovarianceOfMeans`, `typeACorrelation`, `gumValidation`, `degreeOfEquivalenceToWeightedMean`, `consistencyChiSquare`, `consensusDersimonianLaird`, `consensusMandelPaule`.
<!-- @generated by tools/gen_wasm_number_forms.py: end -->

## Accuracy

The module uses one math library, so the same input gives the same bits on every platform.
The tests replay 3,833 recorded calls through the JavaScript wrapper and compare every bit of every result with the native build.
The largest difference is 0 bits.
The validation report in the repository gives the accuracy of each function against high-precision values.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

### JavaScript and TypeScript 0.1.1 (2026-12-11)

First release of `@ricemath/gum` on npm.

- WebAssembly module with a JavaScript wrapper and TypeScript types.
- 43 calls, each in `f64` and `f32`.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

## Technical notes

The member table and the module ABI are in the [WebAssembly and JavaScript documentation](https://github.com/ricemath/ricemath-gum/blob/main/docs/wasm.md).
Every number comes from the packaged `.wasm` file.
The JavaScript code only moves values in and out of the module.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
