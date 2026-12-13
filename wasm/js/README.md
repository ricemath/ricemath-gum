# @ricemath/gum, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

This page shows how to call every function from JavaScript and TypeScript. The package runs the Rust library as a WebAssembly module. The JavaScript code only moves values in and out of the module. Every number comes from the packaged `.wasm` file.

## Install

```sh
npm install @ricemath/gum
```

- Release: `@ricemath/gum` 0.1.1 on npm (2026-12-11).
- Node 22 or later, or a browser that runs WebAssembly. The module gives the same bits on every platform.
- The package is an ES module only. `require()` does not work.
- Import line: `import { load } from '@ricemath/gum';`
- TypeScript types come with the package (`gum.d.ts`).

## Quick start

### Get a result in Node

```js
import { load } from '@ricemath/gum';

const gum = await load();
console.log(gum.f64.normalCdf(0)); // 0.5
console.log(gum.f64.combinedStandardUncertainty([3, 4], [1, 1])); // 5
console.log(gum.f64.typeBRectangular(1)); // 0.5773502691896258
```

### Show an error in Node

An invalid input throws a `GumError`.

```js
import { load, GumError } from '@ricemath/gum';

const gum = await load();
try {
  gum.f64.normalQuantile(-1);
} catch (error) {
  console.log(error instanceof GumError); // true
  console.log(error.code); // invalid_input
  console.log(error.input); // p
  console.log(error.status); // 257
}
```

### Load in a browser

`load()` with no argument loads the file `gum.wasm` that is next to `gum.js`. A browser fetches that file with `new URL('gum.wasm', import.meta.url)`. Some bundlers move the file. Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/gum';

const bytes = await (await fetch('/assets/gum.wasm')).arrayBuffer();
const gum = await load(bytes);
console.log(gum.f64.normalCdf(0));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`. `f64` and `f32` have the same members. Each member below is a function of `gum.f64` (and `gum.f32`). The member `call(name, args)` calls a module function by its snake_case name with a flat list of numbers; use it only if you want the raw module.

A list argument (`Values`) is an array or a typed array of numbers. A list can have at most 16,777,216 values.

| Function | What it does |
|---|---|
| [`normalCdf`](#normalcdf) | Tells you how likely it is that a normal value is at or below a given number. |
| [`normalQuantile`](#normalquantile) | Tells you which value has a given share of the normal values below it. |
| [`studentTCdf`](#studenttcdf) | Tells you how likely it is that a Student t value is at or below a given number. |
| [`studentTQuantile`](#studenttquantile) | Tells you which Student t value has a given share of the values below it. |
| [`coverageFactor`](#coveragefactor) | Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. |
| [`expandedUncertainty`](#expandeduncertainty) | Tells you the wide range around your result that holds the true value with the chance you want. |
| [`coverageProbability`](#coverageprobability) | Tells you how likely it is that the true value is inside a range of a given width. |
| [`typeBDegreesOfFreedom`](#typebdegreesoffreedom) | Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. |
| [`combinedStandardUncertainty`](#combinedstandarduncertainty) | Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. |
| [`combinedStandardUncertaintyCorrelated`](#combinedstandarduncertaintycorrelated) | Tells you how uncertain a result is when some inputs are linked to each other. |
| [`combinedStandardUncertaintyCovariance`](#combinedstandarduncertaintycovariance) | Tells you how uncertain a result is when you know the covariance table of the inputs. |
| [`effectiveDegreesOfFreedom`](#effectivedegreesoffreedom) | Tells you how much data supports the final uncertainty. |
| [`uniformOpen`](#uniformopen) | Turns random bits into a random number between 0 and 1. |
| [`mcSummary`](#mcsummary) | Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. |
| [`sample`](#sample) | Draws one random value from a distribution that you describe. |
| [`monteCarloFixed`](#montecarlofixed) | Finds the uncertainty of a result by trying a fixed number of random inputs. |
| [`monteCarloAdaptive`](#montecarloadaptive) | Finds the uncertainty by trying batches of random inputs until the answer is stable. |
| [`uncertaintyBudget`](#uncertaintybudget) | Does the whole job in one call. |
| [`sensitivityCoefficients`](#sensitivitycoefficients) | Tells you how much the result changes when you change one input a little. |
| [`mixedDerivatives`](#mixedderivatives) | Tells you how the result changes when you change two inputs together. |
| [`secondOrderStandardUncertainty`](#secondorderstandarduncertainty) | Tells you how uncertain a result is when the model bends a lot. |
| [`uncertaintyContributions`](#uncertaintycontributions) | Tells you how much each input adds to the combined standard uncertainty. |
| [`contributionShares`](#contributionshares) | Tells you which share of the total variance each input causes. |
| [`relativeUncertaintyPowerModel`](#relativeuncertaintypowermodel) | Finds the relative uncertainty of a result that is a product of powers of the inputs. |
| [`outputCovariance`](#outputcovariance) | Finds how several results vary together when they come from the same inputs. |
| [`outputCorrelation`](#outputcorrelation) | Turns the covariance matrix of several results into a correlation matrix. |
| [`coverageFactorTrapezoidal`](#coveragefactortrapezoidal) | Finds the coverage factor for a result that has a trapezoidal spread, for a given probability. |
| [`coverageProbabilityTrapezoidal`](#coverageprobabilitytrapezoidal) | Finds the coverage probability for a result that has a trapezoidal spread, for a given coverage factor. |
| [`coverageFactorArcsine`](#coveragefactorarcsine) | Finds the coverage factor for a result that has an arcsine spread, for a given probability. |
| [`coverageRegionProbability`](#coverageregionprobability) | Finds how likely it is that the true values of several results are all inside a region of a given size. |
| [`coverageRegionFactor`](#coverageregionfactor) | Finds the size of the region that holds the true values of several results with a given probability. |
| [`monteCarloFixedCorrelated`](#montecarlofixedcorrelated) | Finds the uncertainty of a result by trying random inputs that are linked to each other. |
| [`typeAEvaluation`](#typeaevaluation) | Finds the mean, the spread and the standard uncertainty of a list of repeated readings. |
| [`typeACovarianceOfMeans`](#typeacovarianceofmeans) | Tells you how the means of two lists of paired readings vary together. |
| [`typeACorrelation`](#typeacorrelation) | Tells you how strongly the means of two lists of paired readings are linked, from -1 to 1. |
| [`gumValidation`](#gumvalidation) | Checks whether the GUM result and the Monte Carlo result agree. |
| [`mcMultivariateSummary`](#mcmultivariatesummary) | Turns Monte Carlo trials of several results into means and a covariance matrix. |
| [`mcCoverageRegionFactor`](#mccoverageregionfactor) | Finds the coverage factor of a region for several results from Monte Carlo trials. |
| [`typeBRectangular`](#typebrectangular) | Gives the standard uncertainty when you only know that the value lies between two limits and every place between them is equally likely. |
| [`typeBTriangular`](#typebtriangular) | Gives the standard uncertainty when you know the limits and the value is most likely near the middle. |
| [`typeBArcsine`](#typebarcsine) | Gives the standard uncertainty when you know the limits and the value is most likely near the two ends, as for a swinging signal. |
| [`typeBTrapezoidal`](#typebtrapezoidal) | Gives the standard uncertainty for a flat-topped shape with sloping sides. |
| [`typeBCurvilinearTrapezoidal`](#typebcurvilineartrapezoidal) | Gives the standard uncertainty for limits that are themselves uncertain by a known amount. |

### `normalCdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.
- **Call:** `gum.f64.normalCdf(z)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `z` | `number` | with no unit | the value, in standard deviations | It can be any number, and it can be infinity. It cannot be NaN. |

- **Result:** `number`. The cumulative probability, from 0 to 1.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `z` is NaN. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.normalCdf` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.normalCdf(1.96));
```

```text
0.9750021048517795
```

- **Method:** It evaluates the normal distribution function with the error function.

### `normalQuantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.
- **Call:** `gum.f64.normalQuantile(p)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | with no unit | the cumulative probability | It must be finite and strictly between 0 and 1. |

- **Result:** `number`. The value, in standard deviations, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `p` is not finite, or is 0 or 1 or outside that range. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.normalQuantile` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.normalQuantile(0.975));
```

```text
1.9599639845400538
```

- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `studentTCdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.
- **Call:** `gum.f64.studentTCdf(t, nu)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `t` | `number` | with no unit | the value | It must not be NaN. |
| `nu` | `number` | with no unit | the degrees of freedom | It must be finite and greater than 0. It can be a fraction. |

- **Result:** `number`. The cumulative probability, from 0 to 1.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.studentTCdf` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.studentTCdf(2, 10));
```

```text
0.9633059826146297
```

- **Method:** It uses the regularized incomplete beta function.

### `studentTQuantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.
- **Call:** `gum.f64.studentTQuantile(p, nu)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | with no unit | the cumulative probability | It must be finite and strictly between 0 and 1. |
| `nu` | `number` | with no unit | the degrees of freedom | It must be finite and greater than 0. |

- **Result:** `number`. The t value, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.studentTQuantile` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.studentTQuantile(0.975, 10));
```

```text
2.228138851986275
```

- **Method:** It searches for the value whose cumulative probability equals `p`.

### `coverageFactor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.
- **Call:** `gum.f64.coverageFactor(p, nu)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `nu` | `number` | with no unit | the degrees of freedom | It must be greater than 0. Infinity selects the normal distribution. |

- **Result:** `number`. The coverage factor k, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.coverageFactor` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.coverageFactor(0.95, 10));
```

```text
2.228138851986275
```

- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `expandedUncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.
- **Call:** `gum.f64.expandedUncertainty(u_c, p, nu)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `u_c` | `number` | in the unit of the result | the combined standard uncertainty | It must be finite and not negative. |
| `p` | `number` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `nu` | `number` | with no unit | the degrees of freedom | It must be greater than 0. Infinity is allowed. |

- **Result:** `number`. The expanded uncertainty, in the unit of the result.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.expandedUncertainty` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.expandedUncertainty(0.5, 0.95, 10));
```

```text
1.1140694259931374
```

- **Method:** It multiplies `u_c` by the coverage factor.

### `coverageProbability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.
- **Call:** `gum.f64.coverageProbability(k, nu)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | with no unit | the coverage factor | It must not be negative. Infinity is allowed. |
| `nu` | `number` | with no unit | the degrees of freedom | It must be greater than 0. Infinity is allowed. |

- **Result:** `number`. The coverage probability, from 0 to 1. A `k` of infinity gives 1.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `k` is negative or NaN, or `nu` is NaN or not positive. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.coverageProbability` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.coverageProbability(2, 10));
```

```text
0.9266119652292596
```

- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `typeBDegreesOfFreedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.
- **Call:** `gum.f64.typeBDegreesOfFreedom(relative_uncertainty)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative_uncertainty` | `number` | - | how uncertain the uncertainty itself is, as a fraction with no unit | It must be finite and not negative. A value of 0.25 means 25 percent. |

- **Result:** `number`. The degrees of freedom, with no unit. A value of 0 gives infinity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when the input is not finite or is negative, or the result is too large to store. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeBDegreesOfFreedom` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeBDegreesOfFreedom(0.25));
```

```text
8
```

- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `combinedStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.
- **Call:** `gum.f64.combinedStandardUncertainty(c, u)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Values` (array or typed array of numbers) | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. The list must have at least one value. |
| `u` | `Values` (array or typed array of numbers) | in the unit of each input | the standard uncertainties of the inputs | Each must be finite and not negative. The list must be as long as `c`. |

- **Result:** `number`. The combined standard uncertainty, in the unit of the result.
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.combinedStandardUncertainty` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.combinedStandardUncertainty([1, 2, -1], [0.1, 0.2, 0.3]));
```

```text
0.5099019513592785
```

- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combinedStandardUncertaintyCorrelated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.
- **Call:** `gum.f64.combinedStandardUncertaintyCorrelated(c, u, r)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Values` (array or typed array of numbers) | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. |
| `u` | `Values` (array or typed array of numbers) | in the unit of each input | the standard uncertainties | Each must be finite and not negative. |
| `r` | `Values` (array or typed array of numbers) | none | correlation matrix of the inputs, row by row; an empty list means independent inputs | n*n values or none |

- **Result:** `number`. The combined standard uncertainty, in the unit of the result.
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.combinedStandardUncertaintyCorrelated` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.combinedStandardUncertaintyCorrelated([1, 1], [0.1, 0.2], [1, 0.5, 0.5, 1]));
```

```text
0.2645751311064591
```

- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combinedStandardUncertaintyCovariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.
- **Call:** `gum.f64.combinedStandardUncertaintyCovariance(c, v)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Values` (array or typed array of numbers) | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. |
| `v` | `Values` (array or typed array of numbers) | in the product of the units of the two inputs | the covariance matrix as a flat list row by row | It must hold n times n values. It is symmetric, and the diagonal values are not negative. |

- **Result:** `number`. The combined standard uncertainty, in the unit of the result.
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.combinedStandardUncertaintyCovariance` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.combinedStandardUncertaintyCovariance([1, 1], [0.01, 0.005, 0.005, 0.04]));
```

```text
0.2449489742783178
```

- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `effectiveDegreesOfFreedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.
- **Call:** `gum.f64.effectiveDegreesOfFreedom(c, u, nu)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Values` (array or typed array of numbers) | in the unit of the result per unit of each input | the sensitivity coefficients | Each must be finite. |
| `u` | `Values` (array or typed array of numbers) | in the unit of each input | the standard uncertainties | Each must be finite and not negative. |
| `nu` | `Values` (array or typed array of numbers) | with no unit | the degrees of freedom of each input | Each must be greater than 0. Infinity is allowed. |

- **Result:** `number`. The effective degrees of freedom, with no unit. It can be infinity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.effectiveDegreesOfFreedom` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.effectiveDegreesOfFreedom([1, 2, -1], [0.1, 0.2, 0.3], [9, 4, 50]));
```

```text
10.284323337502958
```

- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `uniformOpen`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.
- **Call:** `gum.f64.uniformOpen(bits)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `bits` | `bigint` | none | random bits; the top bits make the value | any 64-bit whole number |

- **Result:** `number`. A number strictly between 0 and 1, with no unit.
- **Errors:** None. This function never throws a `GumError`.
- **Single precision:** `gum.f32.uniformOpen` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.uniformOpen(1n));
```

```text
1.1102230246251565e-16
```

- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `mcSummary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.
- **Call:** `gum.f64.mcSummary(p, values)` returns `McSummary`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `values` | `Values` (array or typed array of numbers) | in the unit of the result | the model values of all trials | Each must be finite. The function sorts the list in place. You need enough values for the chosen `p`. |

- **Result:** `McSummary` (a frozen object). Fields:
  - `mean` (`number`): mean of the values.
  - `standard_uncertainty` (`number`): standard uncertainty.
  - `symmetric_low` (`number`): low end of the symmetric range.
  - `symmetric_high` (`number`): high end of the symmetric range.
  - `shortest_low` (`number`): low end of the shortest range.
  - `shortest_high` (`number`): high end of the shortest range.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.mcSummary` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.mcSummary(0.95, Array.from({ length: 101 }, (_, i) => i / 10)));
```

```text
{
  mean: 5,
  standard_uncertainty: 2.9300170647967225,
  symmetric_low: 0.2,
  symmetric_high: 9.8,
  shortest_low: 0,
  shortest_high: 9.6
}
```

- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.
- **Call:** `gum.f64.sample(kind, a, b, c, seed)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `kind` | `number` | none | distribution: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t | whole number from 0 to 4 |
| `a` | `number` | unit of the quantity | first parameter: mean (normal, Student t) or lower bound | finite |
| `b` | `number` | unit of the quantity | second parameter: standard deviation (normal), scale (Student t), upper bound or mode | finite; see `kind` |
| `c` | `number` | none | third parameter: degrees of freedom (Student t) or upper bound | finite; see `kind` |
| `seed` | `bigint` | none | start value of the random source (SplitMix64); the same seed gives the same result | any 64-bit whole number |

- **Result:** `number`. One random value, in the unit of the quantity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.sample` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.sample(0, 10, 0.2, 0, 1n));
```

```text
9.99435005078083
```

- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `monteCarloFixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.
- **Call:** `gum.f64.monteCarloFixed(model, p, seed, trials, distributions)` returns `McSummary`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `number` | none | which built-in model: 0 adds the inputs, 1 multiplies them, 2 adds their squares | 0, 1 or 2 |
| `p` | `number` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `seed` | `bigint` | none | start value of the random source (SplitMix64); the same seed gives the same result | any 64-bit whole number |
| `trials` | `number` | none | number of random trials | whole number, at most 16,777,216 |
| `distributions` | `Values` (array or typed array of numbers) | unit of each input | the inputs, four numbers for each: `kind`, `a`, `b`, `c` (kind 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t) | not empty; a multiple of 4 values; the numbers follow the rules of `sample` |

- **Result:** `McSummary` (a frozen object). Fields:
  - `mean` (`number`): mean of the values.
  - `standard_uncertainty` (`number`): standard uncertainty.
  - `symmetric_low` (`number`): low end of the symmetric range.
  - `symmetric_high` (`number`): high end of the symmetric range.
  - `shortest_low` (`number`): low end of the shortest range.
  - `shortest_high` (`number`): high end of the shortest range.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.monteCarloFixed` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.monteCarloFixed(1, 0.95, 1n, 20000, [0, 10, 0.2, 0, 1, 1, 3, 0]));
```

```text
{
  mean: 19.95792585582208,
  standard_uncertainty: 5.807826139149802,
  symmetric_low: 10.455532491910569,
  symmetric_high: 29.60682603138731,
  shortest_low: 10.250917760607093,
  shortest_high: 29.311563402720704
}
```

- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `monteCarloAdaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.
- **Call:** `gum.f64.monteCarloAdaptive(model, p, seed, capacity, significant_digits, distributions)` returns `McResult`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `number` | none | which built-in model: 0 adds the inputs, 1 multiplies them, 2 adds their squares | 0, 1 or 2 |
| `p` | `number` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `seed` | `bigint` | none | start value of the random source (SplitMix64); the same seed gives the same result | any 64-bit whole number |
| `capacity` | `number` | none | most trials that the run can make | whole number, at most 16,777,216 |
| `significant_digits` | `number` | none | how many digits must be stable | whole number from 1 to 15 |
| `distributions` | `Values` (array or typed array of numbers) | unit of each input | the inputs, four numbers for each: `kind`, `a`, `b`, `c` (kind 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t) | not empty; a multiple of 4 values; the numbers follow the rules of `sample` |

- **Result:** `McResult` (a frozen object). Fields:
  - `summary` (`McSummary`): the fields `mean`, `standard_uncertainty`, `symmetric_low`, `symmetric_high`, `shortest_low`, `shortest_high`, as in `monteCarloFixed`.
  - `trials` (`number`): number of trials that ran (no unit).
  - `batches` (`number`): number of batches that ran (no unit).
  - `numerical_tolerance` (`number`): numerical tolerance of the run.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.monteCarloAdaptive` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.monteCarloAdaptive(1, 0.95, 1n, 200000, 2, [0, 10, 0.2, 0, 1, 1, 3, 0]));
```

```text
{
  summary: {
    mean: 20.028534868706124,
    standard_uncertainty: 5.790744984277547,
    symmetric_low: 10.493597106171011,
    symmetric_high: 29.58640575381502,
    shortest_low: 10.199979120683345,
    shortest_high: 29.247515543023272
  },
  trials: 100000,
  batches: 10,
  numerical_tolerance: 0.05
}
```

- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

### `uncertaintyBudget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.
- **Call:** `gum.f64.uncertaintyBudget(model, p, x, u, nu, r)` returns `Budget`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `number` | none | which built-in model: 0 adds the inputs, 1 multiplies them, 2 adds their squares | 0, 1 or 2 |
| `p` | `number` | with no unit | the coverage probability | It must be finite and strictly between 0 and 1. |
| `x` | `Values` (array or typed array of numbers) | - | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | `Values` (array or typed array of numbers) | in the unit of each input | the standard uncertainties | Each must be finite and not negative. |
| `nu` | `Values` (array or typed array of numbers) | with no unit | the degrees of freedom of each input | Each must be greater than 0. Infinity is allowed. |
| `r` | `Values` (array or typed array of numbers) | none | correlation matrix of the inputs, row by row; an empty list means independent inputs | n*n values or none |

- **Result:** `Budget` (a frozen object). Fields:
  - `y` (`number`): model value at `x`.
  - `combined_standard_uncertainty` (`number`): combined standard uncertainty.
  - `effective_degrees_of_freedom` (`number`): effective degrees of freedom (no unit).
  - `coverage_factor` (`number`): coverage factor (no unit).
  - `expanded_uncertainty` (`number`): expanded uncertainty.
  - `c` (`readonly number[]`): sensitivity coefficients, one for each input.
- **Errors:** Throws `GumError` with `code` `invalid_input` when any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.uncertaintyBudget` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.uncertaintyBudget(1, 0.95, [10, 2], [0.2, 0.1], [50, 20], []));
```

```text
{
  y: 20,
  combined_standard_uncertainty: 1.077032961426901,
  effective_degrees_of_freedom: 26.6392144440925,
  coverage_factor: 2.053131565268764,
  expanded_uncertainty: 2.2112903699404654,
  c: [ 2, 10 ]
}
```

- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `sensitivityCoefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.
- **Call:** `gum.f64.sensitivityCoefficients(model, x)` returns `Sensitivity`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `number` | none | which built-in model: 0 adds the inputs, 1 multiplies them, 2 adds their squares | 0, 1 or 2 |
| `x` | `Values` (array or typed array of numbers) | - | the input values, in their own units | Each must be finite. The list must have at least one value. |

- **Result:** `Sensitivity` (a frozen object). Fields:
  - `value` (`number`): model value at `x`.
  - `c` (`readonly number[]`): sensitivity coefficients, one for each input.
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.sensitivityCoefficients` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.sensitivityCoefficients(1, [10, 2]));
```

```text
{ value: 20, c: [ 2, 10 ] }
```

- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `mixedDerivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.
- **Call:** `gum.f64.mixedDerivatives(model, i, j, x)` returns `Derivatives`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `number` | none | which built-in model: 0 adds the inputs, 1 multiplies them, 2 adds their squares | 0, 1 or 2 |
| `i` | `number` | none | index of the first input, counted from 0 | whole number below the number of inputs |
| `j` | `number` | none | index of the second input, counted from 0 | whole number below the number of inputs |
| `x` | `Values` (array or typed array of numbers) | - | the input values, in their own units | Each must be finite. The list must have at least one value. |

- **Result:** `Derivatives` (a frozen object). Fields:
  - `value` (`number`): model value at `x`.
  - `d_i` (`number`): first derivative by input i.
  - `d_j` (`number`): first derivative by input j.
  - `d_ii` (`number`): second derivative by i and i.
  - `d_ij` (`number`): second derivative by i and j.
  - `d_jj` (`number`): second derivative by j and j.
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.mixedDerivatives` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.mixedDerivatives(0, 0, 1, [10, 2]));
```

```text
{ value: 12, d_i: 1, d_j: 1, d_ii: 0, d_ij: 0, d_jj: 0 }
```

- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `secondOrderStandardUncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.
- **Call:** `gum.f64.secondOrderStandardUncertainty(model, x, u)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `number` | none | which built-in model: 0 adds the inputs, 1 multiplies them, 2 adds their squares | 0, 1 or 2 |
| `x` | `Values` (array or typed array of numbers) | - | the input values, in their own units | Each must be finite. The list must have at least one value. |
| `u` | `Values` (array or typed array of numbers) | in the unit of each input | the standard uncertainties | Each must be finite and not negative. The list must be as long as `x`. |

- **Result:** `number`. The combined standard uncertainty with second-order terms, in the unit of the result.
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.secondOrderStandardUncertainty` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.secondOrderStandardUncertainty(0, [3, 4], [0.1, 0.1]));
```

```text
0.14142135623730953
```

- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `uncertaintyContributions`

**In plain words:** Tells you how much each input adds to the combined standard uncertainty.
- **Call:** `gum.f64.uncertaintyContributions(c, u)` returns `Contributions`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Values` (array or typed array of numbers) | result unit per input unit | sensitivity coefficients | not empty, finite |
| `u` | `Values` (array or typed array of numbers) | unit of each input | standard uncertainties | finite, not negative, same length as `c` |

- **Result:** `Contributions` (a frozen object). Fields:
  - `combined_standard_uncertainty` (`number`): combined standard uncertainty.
  - `contributions` (`readonly number[]`): contribution of each input.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a list is empty, a value is not finite, an uncertainty is negative, or the lists have different lengths. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.uncertaintyContributions` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.uncertaintyContributions([1, 2], [0.1, 0.2]));
```

```text
{
  combined_standard_uncertainty: 0.41231056256176607,
  contributions: [ 0.1, 0.4 ]
}
```

- **Method:** It finds |c_i| u_i for each input and the combined standard uncertainty.

### `contributionShares`

**In plain words:** Tells you which share of the total variance each input causes.
- **Call:** `gum.f64.contributionShares(c, u)` returns `Shares`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `c` | `Values` (array or typed array of numbers) | result unit per input unit | sensitivity coefficients | not empty, finite |
| `u` | `Values` (array or typed array of numbers) | unit of each input | standard uncertainties | finite, not negative, same length as `c` |

- **Result:** `Shares` (a frozen object). Fields:
  - `combined_standard_uncertainty` (`number`): combined standard uncertainty.
  - `shares` (`readonly number[]`): variance share of each input (no unit).
- **Errors:** Throws `GumError` with `code` `invalid_input` when a list is empty, a value is not finite, an uncertainty is negative, or the lists have different lengths; the combined uncertainty is zero (`no_value`). Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.contributionShares` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.contributionShares([1, 2], [0.1, 0.2]));
```

```text
{
  combined_standard_uncertainty: 0.41231056256176607,
  shares: [ 0.058823529411764705, 0.9411764705882353 ]
}
```

- **Method:** It divides the square of each contribution by the sum of all squares.

### `relativeUncertaintyPowerModel`

**In plain words:** Finds the relative uncertainty of a result that is a product of powers of the inputs.
- **Call:** `gum.f64.relativeUncertaintyPowerModel(p, x, u)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `Values` (array or typed array of numbers) | none | exponents of the power model | not empty, finite |
| `x` | `Values` (array or typed array of numbers) | unit of each input | input values | finite, not zero, same length as `p` |
| `u` | `Values` (array or typed array of numbers) | unit of each input | standard uncertainties | finite, not negative, same length as `p` |

- **Result:** `number`. The relative uncertainty, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a list is empty, a value is not finite, `x` is zero, an uncertainty is negative, or the lists have different lengths. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.relativeUncertaintyPowerModel` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.relativeUncertaintyPowerModel([1, 2], [10, 5], [0.1, 0.1]));
```

```text
0.04123105625617661
```

- **Method:** It takes the square root of the sum of (p_i u_i / x_i) squared.

### `outputCovariance`

**In plain words:** Finds how several results vary together when they come from the same inputs.
- **Call:** `gum.f64.outputCovariance(m, c, v)` returns `readonly number[]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | number of outputs | whole number, 1 or more |
| `c` | `Values` (array or typed array of numbers) | result unit per input unit | sensitivity matrix, m rows by n columns, row by row | finite, not empty |
| `v` | `Values` (array or typed array of numbers) | input unit squared | covariance matrix of the inputs, n by n, row by row | finite, symmetric, no negative value on the diagonal |

- **Result:** `readonly number[]`: the m by m covariance matrix, row by row.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `m` is zero, a list has the wrong length, a value is not finite, or `v` is not symmetric; the variance is negative or overflows (`no_value`). Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.outputCovariance` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.outputCovariance(2, [1, 0, 1, 1], [0.01, 0, 0, 0.04]));
```

```text
[ 0.01, 0.01, 0.01, 0.05 ]
```

- **Method:** It finds C V C-transposed, where C is the sensitivity matrix and V the input covariance matrix.

### `outputCorrelation`

**In plain words:** Turns the covariance matrix of several results into a correlation matrix.
- **Call:** `gum.f64.outputCorrelation(m, u_y)` returns `readonly number[]`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | number of outputs | whole number, 1 or more |
| `u_y` | `Values` (array or typed array of numbers) | result unit squared | covariance matrix of the outputs, m by m, row by row | finite, symmetric, positive on the diagonal |

- **Result:** `readonly number[]`: the m by m correlation matrix, row by row.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `m` is zero, the list has the wrong length, a value is not finite, or the matrix is not symmetric; a diagonal value is not positive (`no_value`). Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.outputCorrelation` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.outputCorrelation(2, [0.04, 0.01, 0.01, 0.09]));
```

```text
[ 1, 0.16666666666666666, 0.16666666666666666, 1 ]
```

- **Method:** It divides each covariance by the product of the two standard uncertainties.

### `coverageFactorTrapezoidal`

**In plain words:** Finds the coverage factor for a result that has a trapezoidal spread, for a given probability.
- **Call:** `gum.f64.coverageFactorTrapezoidal(p, beta)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | none | coverage probability | finite, strictly between 0 and 1 |
| `beta` | `number` | none | ratio of the short side to the long side of the trapezoid | finite, from 0 to 1 |

- **Result:** `number`. The coverage factor, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `p` is outside 0 to 1 or `beta` is outside 0 to 1. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.coverageFactorTrapezoidal` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.coverageFactorTrapezoidal(0.95, 0.5));
```

```text
1.7666261613087355
```

- **Method:** It solves the trapezoidal distribution function for the half width and divides it by the standard deviation sqrt((1 + beta^2)/6).

### `coverageProbabilityTrapezoidal`

**In plain words:** Finds the coverage probability for a result that has a trapezoidal spread, for a given coverage factor.
- **Call:** `gum.f64.coverageProbabilityTrapezoidal(k, beta)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | none | coverage factor | not negative, not NaN; infinity gives probability 1 |
| `beta` | `number` | none | ratio of the short side to the long side of the trapezoid | finite, from 0 to 1 |

- **Result:** `number`. The coverage probability, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `k` is negative or NaN, or `beta` is outside 0 to 1. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.coverageProbabilityTrapezoidal` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.coverageProbabilityTrapezoidal(1.5, 0.5));
```

```text
0.8674085250172204
```

- **Method:** It inverts the solution of the coverage factor for a trapezoid.

### `coverageFactorArcsine`

**In plain words:** Finds the coverage factor for a result that has an arcsine spread, for a given probability.
- **Call:** `gum.f64.coverageFactorArcsine(p)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | none | coverage probability | finite, strictly between 0 and 1 |

- **Result:** `number`. The coverage factor, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `p` is outside 0 to 1. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.coverageFactorArcsine` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.coverageFactorArcsine(0.95));
```

```text
1.4098540139302147
```

- **Method:** It uses k = sqrt(2) sin(pi p / 2).

### `coverageRegionProbability`

**In plain words:** Finds how likely it is that the true values of several results are all inside a region of a given size.
- **Call:** `gum.f64.coverageRegionProbability(k, m)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `number` | none | coverage factor of the region | not negative, not NaN; infinity gives 1 |
| `m` | `number` | none | number of outputs | whole number from 1 to 100 |

- **Result:** `number`. The coverage probability, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `k` is negative or NaN, or `m` is outside 1 to 100. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.coverageRegionProbability` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.coverageRegionProbability(2, 2));
```

```text
0.8646647167633873
```

- **Method:** It uses the chi-square distribution with m degrees of freedom: p = P(chi2 <= k squared).

### `coverageRegionFactor`

**In plain words:** Finds the size of the region that holds the true values of several results with a given probability.
- **Call:** `gum.f64.coverageRegionFactor(p, m)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `number` | none | coverage probability | finite, strictly between 0 and 1 |
| `m` | `number` | none | number of outputs | whole number from 1 to 100 |

- **Result:** `number`. The coverage factor, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `p` is outside 0 to 1, or `m` is outside 1 to 100. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.coverageRegionFactor` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.coverageRegionFactor(0.95, 2));
```

```text
2.447746830680817
```

- **Method:** It solves the chi-square equation for k with m degrees of freedom.

### `monteCarloFixedCorrelated`

**In plain words:** Finds the uncertainty of a result by trying random inputs that are linked to each other. Use it when the inputs are correlated.
- **Call:** `gum.f64.monteCarloFixedCorrelated(model, p, seed, trials, mean, v)` returns `McSummary`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `model` | `number` | none | which built-in model: 0 adds the inputs, 1 multiplies them, 2 adds their squares | 0, 1 or 2 |
| `p` | `number` | none | coverage probability | finite, strictly between 0 and 1 |
| `seed` | `bigint` | none | start value of the random source (SplitMix64); the same seed gives the same result | any 64-bit whole number |
| `trials` | `number` | none | number of random trials | whole number, at most 16,777,216 |
| `mean` | `Values` (array or typed array of numbers) | unit of each input | means of the inputs | not empty, finite |
| `v` | `Values` (array or typed array of numbers) | input unit squared | covariance matrix of the inputs, n by n, row by row | finite, symmetric, no negative value on the diagonal |

- **Result:** `McSummary` (a frozen object). Fields:
  - `mean` (`number`): mean of the values.
  - `standard_uncertainty` (`number`): standard uncertainty.
  - `symmetric_low` (`number`): low end of the symmetric range.
  - `symmetric_high` (`number`): high end of the symmetric range.
  - `shortest_low` (`number`): low end of the shortest range.
  - `shortest_high` (`number`): high end of the shortest range.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `mean` is empty or not finite, `v` is wrong or not symmetric, `p` is outside 0 to 1, or the work list is too short; a model value is not finite (`no_value`). Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.monteCarloFixedCorrelated` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.monteCarloFixedCorrelated(1, 0.95, 1n, 20000, [10, 2], [0.04, 0.01, 0.01, 0.01]));
```

```text
{
  mean: 20.01219807149034,
  standard_uncertainty: 1.2484223124446494,
  symmetric_low: 17.58071741507937,
  symmetric_high: 22.46187625916162,
  shortest_low: 17.50690855643431,
  shortest_high: 22.375659389160823
}
```

- **Method:** It draws normal inputs with the Cholesky factor of the covariance matrix, runs the model, and summarises the values.

### `typeAEvaluation`

**In plain words:** Finds the mean, the spread and the standard uncertainty of a list of repeated readings.
- **Call:** `gum.f64.typeAEvaluation(values)` returns `TypeA`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `values` | `Values` (array or typed array of numbers) | unit of the quantity | repeated readings | at least 2, all finite |

- **Result:** `TypeA` (a frozen object). Fields:
  - `mean` (`number`): mean of the values.
  - `standard_deviation` (`number`): sample standard deviation.
  - `standard_uncertainty` (`number`): standard uncertainty.
  - `degrees_of_freedom` (`number`): degrees of freedom, n - 1 (no unit).
- **Errors:** Throws `GumError` with `code` `invalid_input` when the list has fewer than 2 values or a value is not finite. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeAEvaluation` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeAEvaluation([10.1, 10.3, 9.9, 10.2, 10.0]));
```

```text
{
  mean: 10.1,
  standard_deviation: 0.15811388300841897,
  standard_uncertainty: 0.07071067811865475,
  degrees_of_freedom: 4
}
```

- **Method:** It finds the mean, the sample standard deviation s, the standard uncertainty s/sqrt(n) and the degrees of freedom n-1, with compensated sums.

### `typeACovarianceOfMeans`

**In plain words:** Tells you how the means of two lists of paired readings vary together.
- **Call:** `gum.f64.typeACovarianceOfMeans(x, y)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Values` (array or typed array of numbers) | unit of x | readings of the first quantity | at least 2, all finite |
| `y` | `Values` (array or typed array of numbers) | unit of y | readings of the second quantity, paired with `x` | same length as `x`, all finite |

- **Result:** `number`. The covariance of the two means, in the unit of x times the unit of y.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a list has fewer than 2 values, a value is not finite, or the lists have different lengths. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeACovarianceOfMeans` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeACovarianceOfMeans([1, 2, 3, 4, 5], [2.1, 3.9, 6.2, 7.8, 10.1]));
```

```text
0.9949999999999999
```

- **Method:** It sums the products of the deviations from both means and divides by n(n-1).

### `typeACorrelation`

**In plain words:** Tells you how strongly the means of two lists of paired readings are linked, from -1 to 1.
- **Call:** `gum.f64.typeACorrelation(x, y)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `Values` (array or typed array of numbers) | unit of x | readings of the first quantity | at least 2, all finite |
| `y` | `Values` (array or typed array of numbers) | unit of y | readings of the second quantity, paired with `x` | same length as `x`, all finite |

- **Result:** `number`. The correlation, with no unit, from -1 to 1.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a list has fewer than 2 values, a value is not finite, or the lists have different lengths; a standard uncertainty is zero (`no_value`). Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeACorrelation` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeACorrelation([1, 2, 3, 4, 5], [2.1, 3.9, 6.2, 7.8, 10.1]));
```

```text
0.9986517555689655
```

- **Method:** It divides the covariance of the means by the product of the two standard uncertainties.

### `gumValidation`

**In plain words:** Checks whether the GUM result and the Monte Carlo result agree.
- **Call:** `gum.f64.gumValidation(y, u_expanded, low, high, u_mc, significant_digits)` returns `GumValidation`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `y` | `number` | unit of the result | result of the GUM method | finite |
| `u_expanded` | `number` | unit of the result | expanded uncertainty of the GUM method | finite, not negative |
| `low` | `number` | unit of the result | low end of the Monte Carlo range | finite |
| `high` | `number` | unit of the result | high end of the Monte Carlo range | finite, not less than `low` |
| `u_mc` | `number` | unit of the result | standard uncertainty of the Monte Carlo method | finite, greater than 0 |
| `significant_digits` | `number` | none | how many digits must be stable | whole number from 1 to 15 |

- **Result:** `GumValidation` (a frozen object). Fields:
  - `d_low` (`number`): difference at the low end.
  - `d_high` (`number`): difference at the high end.
  - `delta` (`number`): tolerance of the comparison.
  - `passed` (`boolean`): true when both differences are not more than `delta` (C: 1 or 0).
- **Errors:** Throws `GumError` with `code` `invalid_input` when an input is not finite, `u_expanded` is negative, `high` is less than `low`, `u_mc` is not positive, or `significant_digits` is outside 1 to 6. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.gumValidation` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.gumValidation(10, 0.4, 9.58, 10.42, 0.1, 2));
```

```text
{
  d_low: 0.019999999999999574,
  d_high: 0.019999999999999574,
  delta: 0.005,
  passed: false
}
```

- **Method:** It compares both ends of the GUM range with the Monte Carlo range, with a tolerance of half a unit in the last significant digit of `u_mc`.

### `mcMultivariateSummary`

**In plain words:** Turns Monte Carlo trials of several results into means and a covariance matrix.
- **Call:** `gum.f64.mcMultivariateSummary(m, values)` returns `MultivariateSummary`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | number of outputs | whole number, 1 or more |
| `values` | `Values` (array or typed array of numbers) | unit of the outputs | model values, `m` outputs for each trial, row by row | finite; at least 2 trials |

- **Result:** `MultivariateSummary` (a frozen object). Fields:
  - `estimate` (`readonly number[]`): mean of each output.
  - `covariance` (`readonly number[]`): covariance matrix, row by row.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a value is not finite, `m` does not divide the list, there are fewer than 2 trials, or a list has the wrong length; the covariance has no usable pivot (`no_value`). Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.mcMultivariateSummary` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.mcMultivariateSummary(2, [1, 2, 1.1, 2.3, 0.9, 1.8, 1.2, 2.1, 1, 2.2, 0.8, 2]));
```

```text
{
  estimate: [ 1, 2.066666666666667 ],
  covariance: [
    0.019999999999999997,
    0.014000000000000002,
    0.014000000000000002,
    0.030666666666666658
  ]
}
```

- **Method:** It finds the mean of each output and the sample covariance of all outputs.

### `mcCoverageRegionFactor`

**In plain words:** Finds the coverage factor of a region for several results from Monte Carlo trials.
- **Call:** `gum.f64.mcCoverageRegionFactor(m, p, estimate, covariance, values)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `number` | none | number of outputs | whole number, 1 or more |
| `p` | `number` | none | coverage probability | finite, strictly between 0 and 1 |
| `estimate` | `Values` (array or typed array of numbers) | unit of the outputs | means of the outputs | m values, finite |
| `covariance` | `Values` (array or typed array of numbers) | unit squared | covariance matrix of the outputs | m*m values, finite |
| `values` | `Values` (array or typed array of numbers) | unit of the outputs | model values, `m` outputs for each trial, row by row | finite; at least 2 trials |

- **Result:** `number`. The coverage factor, with no unit.
- **Errors:** Throws `GumError` with `code` `invalid_input` when a value is not finite, a list has the wrong length, or `p` is outside 0 to 1; the covariance has no usable pivot (`no_value`). Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.mcCoverageRegionFactor` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.mcCoverageRegionFactor(2, 0.5, [1, 2.0833333333333335], [0.02, 0.01, 0.01, 0.0376666666666667], [1, 2, 1.1, 2.3, 0.9, 1.8, 1.2, 2.1, 1, 2.2, 0.8, 2]));
```

```text
1.1620413658964202
```

- **Method:** It ranks the trials by their distance to the mean (with the Cholesky factor of the covariance) and reads the distance at rank pM.

### `typeBRectangular`

**In plain words:** Gives the standard uncertainty when you only know that the value lies between two limits and every place between them is equally likely.
- **Call:** `gum.f64.typeBRectangular(half_width)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `number` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |

- **Result:** `number`. The standard uncertainty, in the unit of the quantity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `half_width` is not finite or is negative. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeBRectangular` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeBRectangular(1));
```

```text
0.5773502691896258
```

- **Method:** It divides the half width by the square root of 3.

### `typeBTriangular`

**In plain words:** Gives the standard uncertainty when you know the limits and the value is most likely near the middle.
- **Call:** `gum.f64.typeBTriangular(half_width)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `number` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |

- **Result:** `number`. The standard uncertainty, in the unit of the quantity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `half_width` is not finite or is negative. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeBTriangular` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeBTriangular(1));
```

```text
0.4082482904638631
```

- **Method:** It divides the half width by the square root of 6.

### `typeBArcsine`

**In plain words:** Gives the standard uncertainty when you know the limits and the value is most likely near the two ends, as for a swinging signal.
- **Call:** `gum.f64.typeBArcsine(half_width)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `number` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |

- **Result:** `number`. The standard uncertainty, in the unit of the quantity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `half_width` is not finite or is negative. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeBArcsine` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeBArcsine(1));
```

```text
0.7071067811865475
```

- **Method:** It divides the half width by the square root of 2.

### `typeBTrapezoidal`

**In plain words:** Gives the standard uncertainty for a flat-topped shape with sloping sides. Use it when the limits are not sharp.
- **Call:** `gum.f64.typeBTrapezoidal(half_width, beta)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `number` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |
| `beta` | `number` | none | ratio of the short side to the long side of the trapezoid | finite, from 0 to 1 |

- **Result:** `number`. The standard uncertainty, in the unit of the quantity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `half_width` is not finite or is negative, or `beta` is outside 0 to 1. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeBTrapezoidal` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeBTrapezoidal(1, 0.5));
```

```text
0.45643546458763845
```

- **Method:** It multiplies the half width by the square root of (1 + beta squared) / 6.

### `typeBCurvilinearTrapezoidal`

**In plain words:** Gives the standard uncertainty for limits that are themselves uncertain by a known amount.
- **Call:** `gum.f64.typeBCurvilinearTrapezoidal(half_width, d)` returns `number`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `half_width` | `number` | unit of the quantity | half width `a` of the interval that holds the value | finite, not negative |
| `d` | `number` | unit of the quantity | half of the width of the sloping part | finite, from 0 to `half_width` |

- **Result:** `number`. The standard uncertainty, in the unit of the quantity.
- **Errors:** Throws `GumError` with `code` `invalid_input` when `half_width` is not finite or is negative, or `d` is outside 0 to `half_width`. Read `error.input` to find the input to correct.
- **Single precision:** `gum.f32.typeBCurvilinearTrapezoidal` takes the same arguments. It rounds each number to a 32-bit float and widens the result to a 64-bit number.
- **Example:**

```js
console.log(gum.f64.typeBCurvilinearTrapezoidal(1, 0.2));
```

```text
0.5811865258054231
```

- **Method:** It uses the expected square of a width that is uniform between a-d and a+d, which gives a*sqrt(1/3 + (d/a)^2/9).

## Errors

An invalid input throws `GumError`. `GumError` extends `Error`. It has these members:

- `status`: the complete encoded status. A status with an argument position is `kind + 256 * (position + 1)`.
- `code`: the status name, for example `invalid_input`.
- `input`: the name of the input to correct.
- `reason`: the cause, in words.

`STATUS` holds the status kinds `OK` (0), `INVALID_INPUT` (1), `NO_VALUE` (2), `NO_CONVERGENCE` (3), `NULL_POINTER` (4), `PANIC` (5), `UNKNOWN_ERROR` (6) and `BAD_CALL` (100). A wrong call, such as an unknown name or a list longer than 16,777,216 values, gives status 100 (`bad_call`). A panic in the module is a `WebAssembly.RuntimeError`, not a `GumError`.

## Number types

- Arguments and results are JavaScript numbers. Results with several values are frozen objects or arrays.
- `f32` members round each argument to a 32-bit float and widen the result to a 64-bit number.
- Pass a `bigint` for `bits` and `seed` to keep all 64 bits.
- Lists (`Values`) are arrays or typed arrays.
- `distributions` is a flat list of four numbers for each input: `kind`, `a`, `b`, `c`.

## Accuracy

The module uses one math library, so the same input gives the same bits on every platform. Tests replay 3,833 recorded calls and compare every bit with the native Rust build. The largest difference is 0: every result has the same bits as the Rust result. The validation report of the repository gives the accuracy of each function against high-precision values.

## Release notes

### 0.1.1 (2026-12-11)

First release of `@ricemath/gum` on npm.

- WebAssembly module with a JavaScript wrapper and TypeScript types.
- 43 calls, each in `f64` and `f32`.
- A checked example of the package.

See the full [CHANGELOG](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

## Technical notes

- Use one module instance per thread. An instance has one linear memory and one result area.
- The module has no imports: `WebAssembly.Module.imports(module)` returns `[]`.
- Build from source, from the repository root, with the target installed:

```sh
cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-gum-wasm
```

- The module is `target/wasm32-unknown-unknown/release/ricemath_gum_wasm.wasm`.
- The [WebAssembly and JavaScript documentation](https://github.com/ricemath/ricemath-gum/blob/main/docs/wasm.md) holds the full module ABI and the numbered call table.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
