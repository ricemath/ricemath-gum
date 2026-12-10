# @ricemath/gum

This package calculates measurement uncertainty: the GUM method, the Welch-Satterthwaite formula, coverage factors, Type A and Type B evaluation, and the Monte Carlo method.
Every number comes from the packaged `.wasm` file.
The JavaScript code only moves values in and out of the module.

## Install

```sh
npm install @ricemath/gum
```

Use Node 22 or later.
The package is an ES module only.

## Example (Node)

```js
import { load } from '@ricemath/gum';

const gum = await load();
console.log(gum.f64.normalCdf(0)); // 0.5
console.log(gum.f64.combinedStandardUncertainty([3, 4], [1, 1])); // 5
console.log(gum.f64.typeBRectangular(1)); // 0.5773502691896258
```

## Example (browser)

`load()` with no argument loads the file `gum.wasm` that is next to `gum.js`.
A browser fetches that file with `new URL('gum.wasm', import.meta.url)`.
Some bundlers move the file.
Then fetch the file yourself and pass the bytes, or pass a compiled `WebAssembly.Module`.

```js
import { load } from '@ricemath/gum';

const bytes = await (await fetch('/assets/gum.wasm')).arrayBuffer();
const gum = await load(bytes);
console.log(gum.f64.normalCdf(0));
```

## Functions

`load()` returns an object with `version`, `exports`, `functionNames`, `f64` and `f32`.
`f64` and `f32` have the same members.

| Member | What it does |
|---|---|
| `normalCdf`, `normalQuantile` | Normal distribution function and its inverse. |
| `studentTCdf`, `studentTQuantile` | Student t distribution function and its inverse. |
| `coverageFactor`, `coverageProbability` | Coverage factor for a probability, and the reverse. |
| `expandedUncertainty` | Expanded uncertainty from `u_c`, probability and degrees of freedom. |
| `combinedStandardUncertainty`, `combinedStandardUncertaintyCorrelated`, `combinedStandardUncertaintyCovariance` | Combined standard uncertainty, for independent, correlated or covariance input. |
| `effectiveDegreesOfFreedom`, `typeBDegreesOfFreedom` | Welch-Satterthwaite degrees of freedom, and degrees of freedom of a Type B value. |
| `typeAEvaluation`, `typeACovarianceOfMeans`, `typeACorrelation` | Type A evaluation of repeated readings. |
| `typeBRectangular`, `typeBTriangular`, `typeBArcsine`, `typeBTrapezoidal`, `typeBCurvilinearTrapezoidal` | Standard uncertainty of a Type B distribution from its half width. |
| `uncertaintyBudget`, `sensitivityCoefficients`, `mixedDerivatives`, `secondOrderStandardUncertainty` | Uncertainty budget and sensitivity coefficients of a numbered model. |
| `uncertaintyContributions`, `contributionShares`, `relativeUncertaintyPowerModel` | Contributions of each input. |
| `outputCovariance`, `outputCorrelation` | Covariance and correlation of several outputs. |
| `coverageFactorTrapezoidal`, `coverageProbabilityTrapezoidal`, `coverageFactorArcsine`, `coverageRegionProbability`, `coverageRegionFactor` | Coverage factors and probabilities for other distributions and regions. |
| `monteCarloFixed`, `monteCarloAdaptive`, `monteCarloFixedCorrelated`, `mcSummary`, `mcMultivariateSummary`, `mcCoverageRegionFactor` | Monte Carlo propagation and summaries. |
| `sample`, `uniformOpen` | Seeded random samples. |
| `gumValidation` | Compare a GUM result with a Monte Carlo result. |
| `call(name, args)` | Call a module function by name. |

## Errors

An invalid input throws `GumError`.
`GumError` extends `Error`.
It has `status` (the complete encoded status), `code` (the status name), `input` (the name of the input) and `reason`.
The `code` is a status name, for example `invalid_input`.
`STATUS` holds the status kinds `OK`, `INVALID_INPUT`, `NO_VALUE`, `NO_CONVERGENCE`, `NULL_POINTER`, `PANIC`, `UNKNOWN_ERROR` and `BAD_CALL` (100).
A wrong call, such as an unknown name or a list longer than 16,777,216 values, gives status 100.

```js
try { gum.f64.normalQuantile(-1); }
catch (error) {
  // error.status 257, error.code 'invalid_input', error.input 'p'
}
```

## Numbers and accuracy

Arguments and results are JavaScript numbers.
`f32` members round each argument to a 32-bit float and widen the result to a 64-bit number.
Pass a `bigint` for `bits` and `seed` to keep all 64 bits.
Lists are arrays or typed arrays.
The module uses one math library, so the same input gives the same bits on every platform.
Tests replay 3,833 recorded calls and compare every bit with the native build.
The validation report of the repository gives the accuracy of each function.

## Documentation

See the [WebAssembly and JavaScript documentation](https://github.com/ricemath/ricemath-gum/blob/HEAD/docs/wasm.md) for the full member table and the module ABI.

## Licence

MIT OR Apache-2.0, at your option (`LICENSE-MIT`, `LICENSE-APACHE`, `NOTICE`).
