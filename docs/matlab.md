# ricemath.gum, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-gum/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-gum/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-gum/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-gum/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-gum/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-gum/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-gum/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-gum/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-gum/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-gum/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-gum/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-gum/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-gum/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-gum/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-gum/blob/main/docs/pages/under-construction.md#vb)

Every measurement is a little wrong. A ruler, a scale or a sensor never gives the exact value.
This library tells you how wrong a result can be.
You give it the size of the small errors in each measured value and the rule that turns them into a result.
It gives back one number: how far the result can be from the true value.
For example, you measure a box that is 2 m long and 3 m wide, and each side is wrong by about 0.1 m.
The library tells you how wrong the area of 6 square metres can be.
Laboratories, engineers and scientists use it to report results that other people can trust.

`ricemath.gum` is the MATLAB and Octave package of this library. It calls the same Rust core as the other languages.

## Install

The package is in this repository only. It is not in Octave Forge, on File Exchange or in any other registry.
Supported: Octave 8 or later on Linux, and MATLAB with a C compiler for MEX files. Build from a checkout with Rust, a C compiler and Octave (or MATLAB) installed.

Octave, from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-gum-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_gum_mex.mex
```

Then, in Octave, use the package name `ricemath.gum` with these paths:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

To install a package archive, use `build_pkg` and `pkg install`. Steps are in [Build details](#build-details). MATLAB builds the same MEX file with `mex`. Steps are in [Build details](#build-details) too.
The call form is `ricemath.gum.function_name(arguments)`. There is no import line: the `+ricemath` namespace is on the path after `addpath`.

### What differs between MATLAB and Octave

- Octave builds the MEX file with `mkoctfile` and can install an archive with `pkg`. MATLAB builds it with `mex` and uses `addpath`.
- The gate tests the Octave build only. The MATLAB build is not tested here.
- Error handling is the same: `try`/`catch` with `err.identifier` in both. The text of `err.message` can differ a little.

## Quick start

The following script is [matlab/examples/example.m](../matlab/examples/example.m).

<!-- checked example -->
```matlab
% Example of measurement uncertainty with the local MATLAB/Octave binding.
% Copyright (c) 2026 Kevin J. Rice
combined = ricemath.gum.combined_standard_uncertainty([3, 2], [0.1, 0.2]);
fprintf('Combined uncertainty: %.12g\n', combined);
fprintf('Normal probability: %.12g\n', ricemath.gum.normal_cdf(1));
fprintf('Coverage factor: %.12g\n', ricemath.gum.coverage_factor(0.95, Inf));
evaluation = ricemath.gum.type_a_evaluation([1, 2, 3]);
fprintf('Mean and standard uncertainty: %.12g %.12g\n', evaluation(1), evaluation(3));
fprintf('Rectangular uncertainty: %.12g\n', ricemath.gum.type_b_rectangular(2));
[result, problem] = ricemath.gum.normal_quantile(-1);
fprintf('Error: %s (%s), empty result: %.12g\n', ...
        problem.kind_name, problem.field, isempty(result));
```

<!-- expected output of matlab/examples/example.m -->
```text
Combined uncertainty: 0.5
Normal probability: 0.841344746069
Coverage factor: 1.95996398454
Mean and standard uncertainty: 2 0.57735026919
Rectangular uncertainty: 1.15470053838
Error: invalid_input (p), empty result: 1
```

The block above gives a result and then shows an error: a probability of -1 is not valid, so `normal_quantile` gives `kind_name` `invalid_input` for the input `p`, and the result is empty.

## Functions

Each section below has the call, the inputs, the result, the errors and a checked example.

- [`acceptance_limits`](#acceptance_limits)
- [`acceptance_limits_guarded`](#acceptance_limits_guarded)
- [`conformity_decision`](#conformity_decision)
- [`conformity_probability`](#conformity_probability)
- [`consensus_dersimonian_laird`](#consensus_dersimonian_laird)
- [`consensus_mandel_paule`](#consensus_mandel_paule)
- [`consistency_chi_square`](#consistency_chi_square)
- [`consumer_risk`](#consumer_risk)
- [`degree_of_equivalence`](#degree_of_equivalence)
- [`degree_of_equivalence_to_weighted_mean`](#degree_of_equivalence_to_weighted_mean)
- [`en_number`](#en_number)
- [`guard_band_simple`](#guard_band_simple)
- [`measurement_capability_index`](#measurement_capability_index)
- [`nonconformance_probability`](#nonconformance_probability)
- [`pairwise_degree_of_equivalence`](#pairwise_degree_of_equivalence)
- [`producer_risk`](#producer_risk)
- [`score_class`](#score_class)
- [`test_uncertainty_ratio`](#test_uncertainty_ratio)
- [`z_prime_score`](#z_prime_score)
- [`z_score`](#z_score)
- [`zeta_score`](#zeta_score)
- [`combined_standard_uncertainty`](#combined_standard_uncertainty)
- [`combined_standard_uncertainty_correlated`](#combined_standard_uncertainty_correlated)
- [`combined_standard_uncertainty_covariance`](#combined_standard_uncertainty_covariance)
- [`contribution_shares`](#contribution_shares)
- [`coverage_factor`](#coverage_factor)
- [`coverage_factor_arcsine`](#coverage_factor_arcsine)
- [`coverage_factor_trapezoidal`](#coverage_factor_trapezoidal)
- [`coverage_probability`](#coverage_probability)
- [`coverage_probability_trapezoidal`](#coverage_probability_trapezoidal)
- [`coverage_region_factor`](#coverage_region_factor)
- [`coverage_region_probability`](#coverage_region_probability)
- [`effective_degrees_of_freedom`](#effective_degrees_of_freedom)
- [`expanded_uncertainty`](#expanded_uncertainty)
- [`gum_validation`](#gum_validation)
- [`mc_coverage_region_factor`](#mc_coverage_region_factor)
- [`mc_multivariate_summary`](#mc_multivariate_summary)
- [`mc_summary`](#mc_summary)
- [`mixed_derivatives`](#mixed_derivatives)
- [`monte_carlo_adaptive`](#monte_carlo_adaptive)
- [`monte_carlo_fixed`](#monte_carlo_fixed)
- [`monte_carlo_fixed_correlated`](#monte_carlo_fixed_correlated)
- [`normal_cdf`](#normal_cdf)
- [`normal_quantile`](#normal_quantile)
- [`output_correlation`](#output_correlation)
- [`output_covariance`](#output_covariance)
- [`relative_uncertainty_power_model`](#relative_uncertainty_power_model)
- [`sample`](#sample)
- [`second_order_standard_uncertainty`](#second_order_standard_uncertainty)
- [`sensitivity_coefficients`](#sensitivity_coefficients)
- [`student_t_cdf`](#student_t_cdf)
- [`student_t_quantile`](#student_t_quantile)
- [`type_a_correlation`](#type_a_correlation)
- [`type_a_covariance_of_means`](#type_a_covariance_of_means)
- [`type_a_evaluation`](#type_a_evaluation)
- [`type_b_arcsine`](#type_b_arcsine)
- [`type_b_curvilinear_trapezoidal`](#type_b_curvilinear_trapezoidal)
- [`type_b_degrees_of_freedom`](#type_b_degrees_of_freedom)
- [`type_b_rectangular`](#type_b_rectangular)
- [`type_b_trapezoidal`](#type_b_trapezoidal)
- [`type_b_triangular`](#type_b_triangular)
- [`uncertainty_budget`](#uncertainty_budget)
- [`uncertainty_contributions`](#uncertainty_contributions)
- [`uniform_open`](#uniform_open)
- [`version`](#version)

### `combined_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when you know how uncertain each input is and how much each input changes the result. Use it when the inputs are not linked to each other.

- **Call:** `result = ricemath.gum.combined_standard_uncertainty(c, u)` or `[result, err] = ricemath.gum.combined_standard_uncertainty(c, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `double` or `single` vector (a matrix is flattened row by row) | output unit per input unit | Nonempty finite sensitivities, output unit per input unit, row by row |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite standard uncertainties >= 0 in input units, same length as c. |

- **Result:** Combined standard uncertainty in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: an input is not finite (NaN or infinity), a standard uncertainty is negative, a list is empty, or the lists have different lengths. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.combined_standard_uncertainty([3, 2], [0.1, 0.2]));
  ```

  ```text
  0.5
  ```
- **Method:** It adds the squares of each coefficient times its uncertainty and takes the square root.

### `combined_standard_uncertainty_correlated`

**In plain words:** Tells you how uncertain a result is when some inputs are linked to each other. You give the strength of each link as a correlation number.

- **Call:** `result = ricemath.gum.combined_standard_uncertainty_correlated(c, u, r)` or `[result, err] = ricemath.gum.combined_standard_uncertainty_correlated(c, u, r)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `double` or `single` vector (a matrix is flattened row by row) | output unit per input unit | Nonempty finite sensitivities, output unit per input unit, row by row |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite standard uncertainties >= 0 in input units, same length as c |
| `r` | `double` or `single` vector (a matrix is flattened row by row) | none | Unitless n by n symmetric correlations in [-1, 1], diagonal 1, row by row. |

- **Result:** Combined standard uncertainty in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is not 1, a value is outside -1 to 1, or the matrix gives a negative variance. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.combined_standard_uncertainty_correlated([3, 2], [0.1, 0.2], [1, 0.5, 0.5, 1]));
  ```

  ```text
  0.60827625303
  ```
- **Method:** It adds the products of two coefficients, two uncertainties and their correlation for every pair of inputs, then takes the square root.

### `combined_standard_uncertainty_covariance`

**In plain words:** Tells you how uncertain a result is when you know the covariance table of the inputs. Use it when you have covariances and not correlations.

- **Call:** `result = ricemath.gum.combined_standard_uncertainty_covariance(c, v)` or `[result, err] = ricemath.gum.combined_standard_uncertainty_covariance(c, v)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `double` or `single` vector (a matrix is flattened row by row) | output unit per input unit | Nonempty finite sensitivities, output unit per input unit, row by row |
| `v` | `double` or `single` vector (a matrix is flattened row by row) | input unit squared | Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. |

- **Result:** Combined standard uncertainty in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: an input is not finite, a list is empty or has the wrong length, the matrix is not symmetric, a diagonal value is negative, or the matrix gives a negative variance. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.combined_standard_uncertainty_covariance([3, 2], [0.01, 0.002, 0.002, 0.04]));
  ```

  ```text
  0.523450093132
  ```
- **Method:** It adds the products of two coefficients and their covariance for every pair of inputs, then takes the square root.

### `contribution_shares`

**In plain words:** Tells you the share of each input in the combined uncertainty, as fractions of one. Use it to rank the inputs.

- **Call:** `result = ricemath.gum.contribution_shares(c, u)` or `[result, err] = ricemath.gum.contribution_shares(c, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `double` or `single` vector (a matrix is flattened row by row) | output unit per input unit | Nonempty finite sensitivities in output unit per input unit, row by row |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite standard uncertainties >= 0 in input units, same length as c. |

- **Result:** One row: combined_standard_uncertainty in output units, then shares as unitless variance fractions; zero total is invalid. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.contribution_shares([3, 2], [0.1, 0.2]);
  disp(mat2str([r.out, r.contributions(:).'], 12))
  ```

  ```text
  [0.5 0.36 0.64]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `coverage_factor`

**In plain words:** Tells you by which number to multiply the combined uncertainty to get a range that holds the true value with the chance you want. Use 0.95 for the usual range of 95 in 100.

- **Call:** `result = ricemath.gum.coverage_factor(p, nu)` or `[result, err] = ricemath.gum.coverage_factor(p, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `nu` | `double` or `single` scalar (arrays broadcast) | none | Unitless degrees of freedom > 0; positive infinity allowed. |

- **Result:** Unitless coverage factor. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `p` is outside 0 to 1 or is not finite, `nu` is NaN or is not positive, or the calculation does not converge. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.coverage_factor(0.95, 10));
  ```

  ```text
  2.22813885199
  ```
- **Method:** It takes the quantile of the Student t distribution, or of the normal distribution for infinite `nu`, for a symmetric range.

### `coverage_factor_arcsine`

**In plain words:** Tells you the coverage factor for an input with an arcsine spread of values. Use it for an input that swings between two limits.

- **Call:** `result = ricemath.gum.coverage_factor_arcsine(p)` or `[result, err] = ricemath.gum.coverage_factor_arcsine(p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** Unitless coverage factor. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.coverage_factor_arcsine(0.95));
  ```

  ```text
  1.40985401393
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `coverage_factor_trapezoidal`

**In plain words:** Tells you the coverage factor for an input with a trapezoidal spread of values. Use it when the input is not normal.

- **Call:** `result = ricemath.gum.coverage_factor_trapezoidal(p, beta)` or `[result, err] = ricemath.gum.coverage_factor_trapezoidal(p, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `beta` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless top-to-base ratio in [0, 1]. |

- **Result:** Unitless coverage factor. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.coverage_factor_trapezoidal(0.95, 0.5));
  ```

  ```text
  1.76662616131
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `coverage_probability`

**In plain words:** Tells you how likely it is that the true value is inside a range of a given width. It is the opposite of `coverage_factor`.

- **Call:** `result = ricemath.gum.coverage_probability(k, nu)` or `[result, err] = ricemath.gum.coverage_probability(k, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `k` | `double` or `single` scalar (arrays broadcast) | none | Unitless nonnegative factor, not NaN; infinity allowed |
| `nu` | `double` or `single` scalar (arrays broadcast) | none | Unitless degrees of freedom > 0; positive infinity allowed. |

- **Result:** Unitless probability in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `k` is negative or NaN, or `nu` is NaN or not positive. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.coverage_probability(2, 10));
  ```

  ```text
  0.926611965229
  ```
- **Method:** It takes the probability that a Student t value, or a normal value, lies between minus `k` and `k`.

### `coverage_probability_trapezoidal`

**In plain words:** Tells you how likely the true value is inside a range for a trapezoidal spread. Use it when you know the coverage factor.

- **Call:** `result = ricemath.gum.coverage_probability_trapezoidal(k, beta)` or `[result, err] = ricemath.gum.coverage_probability_trapezoidal(k, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `k` | `double` or `single` scalar (arrays broadcast) | none | Unitless nonnegative factor, not NaN; infinity allowed |
| `beta` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless top-to-base ratio in [0, 1]. |

- **Result:** Unitless probability in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.coverage_probability_trapezoidal(2, 0.5));
  ```

  ```text
  0.989878033356
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `coverage_region_factor`

**In plain words:** Tells you the coverage factor for a region that holds several results. Use it when you know the coverage probability.

- **Call:** `result = ricemath.gum.coverage_region_factor(p, m)` or `[result, err] = ricemath.gum.coverage_region_factor(p, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `m` | integer scalar | none | Unitless integer output count in 1..100. |

- **Result:** Unitless coverage factor. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.coverage_region_factor(0.95, 2));
  ```

  ```text
  2.44774683068
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `coverage_region_probability`

**In plain words:** Tells you how likely the true values are inside a region for several results. Use it when you know the coverage factor.

- **Call:** `result = ricemath.gum.coverage_region_probability(k, m)` or `[result, err] = ricemath.gum.coverage_region_probability(k, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `k` | `double` or `single` scalar (arrays broadcast) | none | Unitless nonnegative factor, not NaN; infinity allowed |
| `m` | integer scalar | none | Unitless integer output count in 1..100. |

- **Result:** Unitless probability in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.coverage_region_probability(2, 2));
  ```

  ```text
  0.864664716763
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `effective_degrees_of_freedom`

**In plain words:** Tells you how much data supports the final uncertainty. You need it to choose the right coverage factor when some inputs come from few measurements.

- **Call:** `result = ricemath.gum.effective_degrees_of_freedom(c, u, nu)` or `[result, err] = ricemath.gum.effective_degrees_of_freedom(c, u, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `double` or `single` vector (a matrix is flattened row by row) | output unit per input unit | Nonempty finite sensitivities in output unit per input unit, row by row |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite standard uncertainties >= 0 in input units, same length as c |
| `nu` | `double` or `single` vector (a matrix is flattened row by row) | none | Unitless degrees of freedom > 0 or positive infinity, same length as c. |

- **Result:** Unitless effective degrees of freedom; positive infinity allowed. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: an input is not finite (except infinity in `nu`), a standard uncertainty is negative, a degrees-of-freedom value is zero or negative, a list is empty or has the wrong length, or all contributions are zero. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.effective_degrees_of_freedom([1, 1], [0.1, 0.2], [5, 10]));
  ```

  ```text
  13.8888888889
  ```
- **Method:** It uses the Welch-Satterthwaite formula, which divides the fourth power of the combined uncertainty by the sum of each contribution to the fourth power over its degrees of freedom.

### `expanded_uncertainty`

**In plain words:** Tells you the wide range around your result that holds the true value with the chance you want. It is the number that you report with a result.

- **Call:** `result = ricemath.gum.expanded_uncertainty(u_c, p, nu)` or `[result, err] = ricemath.gum.expanded_uncertainty(u_c, p, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `u_c` | `double` or `single` scalar (arrays broadcast) | unit of the quantity | Finite combined standard uncertainty >= 0 in quantity units |
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `nu` | `double` or `single` scalar (arrays broadcast) | none | Unitless degrees of freedom > 0; positive infinity allowed. |

- **Result:** Expanded uncertainty in quantity units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `u_c` is negative or not finite, `p` is outside 0 to 1, or `nu` is NaN or not positive. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.expanded_uncertainty(0.5, 0.95, 10));
  ```

  ```text
  1.11406942599
  ```
- **Method:** It multiplies `u_c` by the coverage factor.

### `gum_validation`

**In plain words:** Checks if the Monte Carlo range agrees with the range from the GUM method. Use it to see if the simple method is good enough.

- **Call:** `result = ricemath.gum.gum_validation(y, u_expanded, low, high, u_mc, significant_digits)` or `[result, err] = ricemath.gum.gum_validation(y, u_expanded, low, high, u_mc, significant_digits)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | `double` or `single` scalar (arrays broadcast) | output unit | Finite estimate in output units |
| `u_expanded` | `double` or `single` scalar (arrays broadcast) | output unit | Finite expanded uncertainty >= 0 in output units |
| `low` | `double` or `single` scalar (arrays broadcast) | output unit | Finite lower endpoint in output units |
| `high` | `double` or `single` scalar (arrays broadcast) | output unit | Finite upper endpoint >= low in output units |
| `u_mc` | `double` or `single` scalar (arrays broadcast) | output unit | Finite Monte Carlo standard uncertainty > 0 in output units |
| `significant_digits` | integer scalar | none | Unitless integer in 1..6. |

- **Result:** One row: d_low, d_high, delta in output units, then passed as TRUE/FALSE. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.gum_validation(1.0, 0.2, 0.8, 1.2, 0.19, 2);
  disp(mat2str(r.', 12))
  ```

  ```text
  [0 0 0.005 1]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `mc_coverage_region_factor`

**In plain words:** Finds the coverage factor for several results from Monte Carlo trials. Use it for a region, not for one range.

- **Call:** `result = ricemath.gum.mc_coverage_region_factor(values, m, estimate, covariance, p)` or `[result, err] = ricemath.gum.mc_coverage_region_factor(values, m, estimate, covariance, p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` vector (a matrix is flattened row by row) | output unit | Finite trial rows of m outputs in output units, row by row |
| `m` | integer scalar | none | Unitless integer output count in 1..16777216 |
| `estimate` | `double` or `single` scalar (arrays broadcast) | output unit | m finite estimates in output units |
| `covariance` | `double` or `single` scalar (arrays broadcast) | output unit squared | Finite symmetric positive definite m by m covariances in output-unit products |
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** Unitless coverage factor. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.mc_coverage_region_factor([1, 2, 2, 3, 3, 5, 4, 4], 2, [2.5, 3.5], [1.67, 1.33, 1.33, 1.67], 0.95);
  fprintf('%.12g\n', r.out);
  ```

  ```text
  1.46193532756
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `mc_multivariate_summary`

**In plain words:** Tells you the estimate and the covariance of several results from Monte Carlo trials. Use it when the model gives more than one result.

- **Call:** `result = ricemath.gum.mc_multivariate_summary(values, m)` or `[result, err] = ricemath.gum.mc_multivariate_summary(values, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` vector (a matrix is flattened row by row) | output unit | At least two finite trial rows of m outputs in output units, row by row |
| `m` | integer scalar | none | Unitless integer output count in 1..16777216. |

- **Result:** One row: estimate in output units, then covariance in output-unit products, row by row. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.mc_multivariate_summary([1, 2, 2, 3, 3, 5, 4, 4], 2);
  disp(mat2str([r.estimate(:).', r.covariance(:).'], 12))
  ```

  ```text
  [2.5 3.5 1.66666666667 1.33333333333 1.33333333333 1.66666666667]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `mc_summary`

**In plain words:** Turns a long list of Monte Carlo results into a mean, an uncertainty and a range. Use it when you ran the trials yourself.

- **Call:** `result = ricemath.gum.mc_summary(values, p)` or `[result, err] = ricemath.gum.mc_summary(values, p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` vector (a matrix is flattened row by row) | output unit | At least two finite values in output units, row by row; enough for p |
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: a value is not finite, `p` is outside 0 to 1, or the list is too short for `p`. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.mc_summary([4.1, 3.9, 4.3, 4.0, 4.2, 3.8, 4.4, 4.1, 4.0, 4.2], 0.8);
  disp(mat2str(r.out.', 12))
  ```

  ```text
  [4.1 0.182574185835 3.8 4.3 3.8 4.3]
  ```
- **Method:** It sorts the values, finds the mean and standard deviation, and reads the range ends from the sorted list.

### `mixed_derivatives`

**In plain words:** Tells you how the result changes when you change two inputs together. You need it when the first-order sensitivities are not enough.

- **Call:** `result = ricemath.gum.mixed_derivatives(model, x, i, j)` or `[result, err] = ricemath.gum.mixed_derivatives(model, x, i, j)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `uint64` 0, 1 or 2, or a function handle | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Nonempty finite input estimates in input units, row by row |
| `i` | integer scalar | none | Unitless integer input index in 0..x.length-1 |
| `j` | integer scalar | none | Unitless integer input index in 0..x.length-1; may equal i. |

- **Result:** One row: value, d_i, d_j, d_ii, d_ij, d_jj; output units divided by differentiated input units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: an input is not finite, `x` is empty, `i` or `j` is not less than the length of `x`, the work list has the wrong length, or the model gives a value that is not finite. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.mixed_derivatives(@(x) sum(x, 2), [2, 3], 0, 1);
  disp(mat2str(r(1:6).', 12))
  ```

  ```text
  [5 1 1 0 0 0]
  ```
- **Method:** It runs the model with jets, which carry the derivatives through each step of the calculation.

### `monte_carlo_adaptive`

**In plain words:** Finds the uncertainty by trying batches of random inputs until the answer is stable. Use it when you do not know how many trials you need.

- **Call:** `result = ricemath.gum.monte_carlo_adaptive(model, inputs, rng, p, significant_digits, values)` or `[result, err] = ricemath.gum.monte_carlo_adaptive(model, inputs, rng, p, significant_digits, values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `uint64` 0, 1 or 2, or a function handle | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `inputs` | 4-by-n `double` columns `[a; b; c; kind]` | none | Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu |
| `rng` | `uint64` seed, or a function handle | none | Unitless u64 seed digit text in 0..18446744073709551615 |
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `significant_digits` | integer scalar | none | Unitless integer in 1..15 |
| `values` | `double` vector, used as an output buffer | none | Its length is the capacity, 2..16777216; at least two complete batches of >= 10000. The values in it are replaced. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Then unitless trials, batches, and numerical_tolerance in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, `significant_digits` is outside 1 to 15, a distribution is not valid, the model gives a value that is not finite, or `values` is too short to reach the stable answer. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.monte_carlo_adaptive(uint64(0), [0; 1; 0; 0], uint64(1), 0.95, 2, zeros(20000, 1));
  disp(mat2str(r.out.', 12))
  ```

  ```text
  [0.00116650111601 1.00938841387 -1.95616894319 1.97418596322 -2.00166531823 1.92460097103 20000 2 0.05]
  ```
- **Method:** It adds batches of 10,000 trials and stops when the results agree to the digits you asked for.

### `monte_carlo_fixed`

**In plain words:** Finds the uncertainty of a result by trying a fixed number of random inputs. Use it when the simple method does not fit your model.

- **Call:** `result = ricemath.gum.monte_carlo_fixed(model, inputs, rng, p, values)` or `[result, err] = ricemath.gum.monte_carlo_fixed(model, inputs, rng, p, values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `uint64` 0, 1 or 2, or a function handle | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `inputs` | 4-by-n `double` columns `[a; b; c; kind]` | none | Nonempty rows [distribution, a, b, c]: 0 normal (mean, sd >= 0), 1 rectangular (low, high > low), 2 triangular (low, mode, high), 3 arcsine (low, high), 4 t (mean, scale > 0, nu > 0); finite quantity units except unitless nu |
| `rng` | `uint64` seed, or a function handle | none | Unitless u64 seed digit text in 0..18446744073709551615 |
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `values` | `double` vector, used as an output buffer | none | Its length is the trial count, 2..16777216; enough for p. The values in it are replaced. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `inputs` is empty, a list has the wrong length, `p` is outside 0 to 1, a distribution is not valid, the model gives a value that is not finite, or `values` is too short for `p`. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.monte_carlo_fixed(uint64(0), [0, 0; 1, 1; 0, 0; 0, 0], uint64(1), 0.95, zeros(1000, 1));
  disp(mat2str(r.out.', 12))
  ```

  ```text
  [0.0816169948108 1.45550569535 -2.80439847258 2.9111455373 -2.92603195573 2.68169098964]
  ```
- **Method:** It draws each input, runs the model, and summarises all values with `mc_summary`.

### `monte_carlo_fixed_correlated`

**In plain words:** Finds the uncertainty by random trials when the inputs are linked. Use it when you know the covariance of the inputs.

- **Call:** `result = ricemath.gum.monte_carlo_fixed_correlated(model, mean, v, rng, p, values)` or `[result, err] = ricemath.gum.monte_carlo_fixed_correlated(model, mean, v, rng, p, values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `uint64` 0, 1 or 2, or a function handle | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `mean` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Nonempty finite input means in input units |
| `v` | `double` or `single` vector (a matrix is flattened row by row) | input unit squared | Finite symmetric positive semidefinite covariance in input-unit products, row by row |
| `rng` | `uint64` seed, or a function handle | none | Unitless u64 seed digit text in 0..18446744073709551615 |
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `values` | `double` vector, used as an output buffer | none | Its length is the trial count, 2..16777216; enough for p. The values in it are replaced. |

- **Result:** One row: mean, standard_uncertainty, symmetric_low, symmetric_high, shortest_low, shortest_high in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.monte_carlo_fixed_correlated(uint64(0), [0, 0], [1, 0.5, 0.5, 1], uint64(1), 0.95, zeros(1000, 1));
  disp(mat2str(r.out.', 12))
  ```

  ```text
  [0.0775861435614 1.77676132659 -3.35543246669 3.66002799837 -3.58504380652 3.32570109674]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `normal_cdf`

**In plain words:** Tells you how likely it is that a normal value is at or below a given number. The number is counted in standard deviations from the mean.

- **Call:** `result = ricemath.gum.normal_cdf(z)` or `[result, err] = ricemath.gum.normal_cdf(z)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `z` | `double` or `single` scalar (arrays broadcast) | none | Unitless normal variate, not NaN; infinities allowed. |

- **Result:** Unitless probability in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `z` is NaN. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.normal_cdf(1.96));
  ```

  ```text
  0.975002104852
  ```
- **Method:** It evaluates the normal distribution function with the error function.

### `normal_quantile`

**In plain words:** Tells you which value has a given share of the normal values below it. It is the opposite of `normal_cdf`.

- **Call:** `result = ricemath.gum.normal_quantile(p)` or `[result, err] = ricemath.gum.normal_quantile(p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** Unitless normal variate. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `p` is not finite, or is 0 or 1 or outside that range. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.normal_quantile(0.975));
  ```

  ```text
  1.95996398454
  ```
- **Method:** It inverts the normal distribution function with a rational approximation and a refinement step.

### `output_correlation`

**In plain words:** Tells you how strongly the errors of several results move together, from -1 to 1. Use it with a covariance matrix of the results.

- **Call:** `result = ricemath.gum.output_correlation(u_y, m)` or `[result, err] = ricemath.gum.output_correlation(u_y, m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `u_y` | `double` or `single` scalar (arrays broadcast) | output unit squared | Finite symmetric m by m covariances in output-unit products, positive diagonal |
| `m` | integer scalar | none | Unitless integer output count in 1..4294967295. |

- **Result:** Unitless correlations row by row as a column. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.output_correlation([0.5, 0.1, 0.1, 0.4], 2);
  disp(mat2str(r.correlation(:).', 12))
  ```

  ```text
  [1 0.22360679775 0.22360679775 1]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `output_covariance`

**In plain words:** Tells you how the uncertainties of several results are linked. Use it when one set of inputs gives more than one result.

- **Call:** `result = ricemath.gum.output_covariance(c, m, v)` or `[result, err] = ricemath.gum.output_covariance(c, m, v)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `double` or `single` vector (a matrix is flattened row by row) | output unit per input unit | Nonempty finite m by n sensitivities in output unit per input unit, row by row |
| `m` | integer scalar | none | Unitless integer output count from 1 through 4294967295 |
| `v` | `double` or `single` vector (a matrix is flattened row by row) | input unit squared | Finite symmetric n by n covariances in input-unit products, diagonal >= 0, row by row. |

- **Result:** The m by m output covariances in output-unit products, row by row as a column. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.output_covariance([1, 2, 3, 4], 2, [0.01, 0, 0, 0.04]);
  disp(mat2str(r.covariance(:).', 12))
  ```

  ```text
  [0.17 0.35 0.35 0.73]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `relative_uncertainty_power_model`

**In plain words:** Tells you the relative uncertainty of a result that is a product of powers of the inputs. Use it for formulas such as area or volume.

- **Call:** `result = ricemath.gum.relative_uncertainty_power_model(p, x, u)` or `[result, err] = ricemath.gum.relative_uncertainty_power_model(p, x, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` or `single` vector (a matrix is flattened row by row) | none | Nonempty finite unitless exponents |
| `x` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite nonzero estimates in input units, same length as p |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite uncertainties >= 0 in input units, same length as p. |

- **Result:** Unitless relative standard uncertainty. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.relative_uncertainty_power_model([1, 2], [3, 4], [0.1, 0.2]));
  ```

  ```text
  0.105409255339
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `sample`

**In plain words:** Draws one random value from a distribution that you describe. Use it to try one possible value of an input.

- **Call:** `result = ricemath.gum.sample(distribution, rng)` or `[result, err] = ricemath.gum.sample(distribution, rng)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `distribution` | 4-by-1 `double` column `[a; b; c; kind]` | none | Unitless integer: 0 normal, 1 rectangular, 2 triangular, 3 arcsine, 4 Student t |
| `rng` | `uint64` seed, or a function handle | none | Unitless u64 seed digit text in 0..18446744073709551615. |

- **Result:** Sample in quantity units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: a number is not finite, a standard deviation or scale is negative, `upper` is not greater than `lower`, the mode is outside the bounds, the degrees of freedom are not positive, or a gamma draw does not converge. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.sample([10; 0.5; 0; 0], uint64(1)));
  ```

  ```text
  9.98587512695
  ```
- **Method:** It uses the Box-Muller method for the normal distribution and the Marsaglia-Tsang method for the gamma draw of the Student t distribution.

### `second_order_standard_uncertainty`

**In plain words:** Tells you how uncertain a result is when the model bends a lot. The simple method can be too small then. Use this one when the inputs are independent and follow the normal distribution.

- **Call:** `result = ricemath.gum.second_order_standard_uncertainty(model, x, u)` or `[result, err] = ricemath.gum.second_order_standard_uncertainty(model, x, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `uint64` 0, 1 or 2, or a function handle | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Nonempty finite input estimates in input units, row by row |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite uncertainties >= 0 in input units, same length as x. |

- **Result:** Standard uncertainty in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: an input is not finite, a list is empty or has the wrong length, a standard uncertainty is negative, or the result is not a real number. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.second_order_standard_uncertainty(@(x) sum(x, 2), [2, 3], [0.1, 0.2]));
  ```

  ```text
  0.22360679775
  ```
- **Method:** It adds the second derivatives of the model to the first-order sum, using jets.

### `sensitivity_coefficients`

**In plain words:** Tells you how much the result changes when you change one input a little. It does this for every input, and it also gives you the result itself. You write the model one time and the library does the rest.

- **Call:** `result = ricemath.gum.sensitivity_coefficients(model, x)` or `[result, err] = ricemath.gum.sensitivity_coefficients(model, x)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `uint64` 0, 1 or 2, or a function handle | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Nonempty finite input estimates in input units, row by row. |

- **Result:** One row: value in output units, then c in output unit per input unit. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: an input is not finite, `x` is empty, a buffer has the wrong length, or the model gives a value that is not finite. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.sensitivity_coefficients(@(x) [x(1, 1) * x(1, 2); x(1, 1) * x(2, 2) + x(2, 1) * x(1, 2)], [2, 3]);
  disp(mat2str([r.out(1), r.c(:).'], 12))
  ```

  ```text
  [6 3 2]
  ```
- **Method:** It runs the model once for each input with dual numbers, which gives exact derivatives and needs no step size.

### `student_t_cdf`

**In plain words:** Tells you how likely it is that a Student t value is at or below a given number. Use it when you have little data.

- **Call:** `result = ricemath.gum.student_t_cdf(t, nu)` or `[result, err] = ricemath.gum.student_t_cdf(t, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `t` | `double` or `single` scalar (arrays broadcast) | none | Unitless t variate, not NaN; infinities allowed |
| `nu` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless degrees of freedom > 0. |

- **Result:** Unitless probability in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `t` is NaN, `nu` is not finite, `nu` is zero or negative, or the calculation does not converge. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.student_t_cdf(2, 10));
  ```

  ```text
  0.963305982615
  ```
- **Method:** It uses the regularized incomplete beta function.

### `student_t_quantile`

**In plain words:** Tells you which Student t value has a given share of the values below it. It is the opposite of `student_t_cdf`.

- **Call:** `result = ricemath.gum.student_t_quantile(p, nu)` or `[result, err] = ricemath.gum.student_t_quantile(p, nu)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1 |
| `nu` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless degrees of freedom > 0. |

- **Result:** Unitless t variate. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: `p` is outside 0 to 1, `nu` is not finite or is not positive, or the calculation does not converge. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.student_t_quantile(0.975, 10));
  ```

  ```text
  2.22813885199
  ```
- **Method:** It searches for the value whose cumulative probability equals `p`.

### `type_a_correlation`

**In plain words:** Tells you how strongly two sets of paired readings move together, from -1 to 1. Use it to find the correlation of two inputs.

- **Call:** `result = ricemath.gum.type_a_correlation(x, y)` or `[result, err] = ricemath.gum.type_a_correlation(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `double` or `single` vector (a matrix is flattened row by row) | x unit | 2..4294967295 finite observations in x units with nonzero uncertainty |
| `y` | `double` or `single` vector (a matrix is flattened row by row) | none | Finite paired observations in y units with nonzero uncertainty, same length as x. |

- **Result:** Unitless correlation in [-1, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_a_correlation([1, 2, 3, 4], [2, 4, 5, 9]));
  ```

  ```text
  0.964763821238
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `type_a_covariance_of_means`

**In plain words:** Tells you how the means of two sets of repeated measurements are linked. Use it when two inputs come from paired readings.

- **Call:** `result = ricemath.gum.type_a_covariance_of_means(x, y)` or `[result, err] = ricemath.gum.type_a_covariance_of_means(x, y)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `double` or `single` vector (a matrix is flattened row by row) | x unit | 2..4294967295 finite observations in x units, row by row |
| `y` | `double` or `single` vector (a matrix is flattened row by row) | none | Finite paired observations in y units, same length as x. |

- **Result:** Covariance in the product of x and y units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_a_covariance_of_means([1, 2, 3, 4], [2, 4, 5, 9]));
  ```

  ```text
  0.916666666667
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `type_a_evaluation`

**In plain words:** Tells you the mean, the spread and the standard uncertainty from repeated measurements. Use it for a Type A uncertainty.

- **Call:** `result = ricemath.gum.type_a_evaluation(values)` or `[result, err] = ricemath.gum.type_a_evaluation(values)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` vector (a matrix is flattened row by row) | unit of the quantity | 2..4294967295 finite observations in quantity units, row by row. |

- **Result:** One row: mean, standard_deviation, standard_uncertainty in quantity units, then unitless degrees_of_freedom. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.type_a_evaluation([1, 2, 3, 4]);
  disp(mat2str(r.', 12))
  ```

  ```text
  [2.5 1.29099444874 0.645497224368 3]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `type_b_arcsine`

**In plain words:** Tells you the standard uncertainty when a value swings between two limits. Use it for a value that moves like a wave.

- **Call:** `result = ricemath.gum.type_b_arcsine(half_width)` or `[result, err] = ricemath.gum.type_b_arcsine(half_width)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | `double` or `single` scalar (arrays broadcast) | unit of the quantity | Finite half-width >= 0 in quantity units. |

- **Result:** Standard uncertainty in quantity units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_b_arcsine(2));
  ```

  ```text
  1.41421356237
  ```
- **Method:** It divides the half-width by the square root of 2.

### `type_b_curvilinear_trapezoidal`

**In plain words:** Tells you the standard uncertainty for a trapezoid with limits that are not exact. Use it when the limits themselves are uncertain.

- **Call:** `result = ricemath.gum.type_b_curvilinear_trapezoidal(half_width, d)` or `[result, err] = ricemath.gum.type_b_curvilinear_trapezoidal(half_width, d)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | `double` or `single` scalar (arrays broadcast) | unit of the quantity | Finite half-width >= 0 in quantity units |
| `d` | `double` or `single` scalar (arrays broadcast) | unit of the quantity | Finite spread in quantity units in [0, half_width]. |

- **Result:** Standard uncertainty in quantity units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_b_curvilinear_trapezoidal(2, 0.5));
  ```

  ```text
  1.16666666667
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `type_b_degrees_of_freedom`

**In plain words:** Tells you how many degrees of freedom to use for an uncertainty that does not come from repeated measurements. You say how sure you are of that uncertainty.

- **Call:** `result = ricemath.gum.type_b_degrees_of_freedom(relative_uncertainty)` or `[result, err] = ricemath.gum.type_b_degrees_of_freedom(relative_uncertainty)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `relative_uncertainty` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless relative uncertainty >= 0; zero gives positive infinity. |

- **Result:** Unitless degrees of freedom. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: the input is not finite or is negative, or the result is too large to store. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_b_degrees_of_freedom(0.25));
  ```

  ```text
  8
  ```
- **Method:** It divides 1 by two times the square of the relative uncertainty.

### `type_b_rectangular`

**In plain words:** Tells you the standard uncertainty when a value can be anywhere between two limits with equal chance. Use it for a limit from a certificate.

- **Call:** `result = ricemath.gum.type_b_rectangular(half_width)` or `[result, err] = ricemath.gum.type_b_rectangular(half_width)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | `double` or `single` scalar (arrays broadcast) | unit of the quantity | Finite half-width >= 0 in quantity units. |

- **Result:** Standard uncertainty in quantity units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_b_rectangular(2));
  ```

  ```text
  1.15470053838
  ```
- **Method:** It divides the half-width by the square root of 3.

### `type_b_trapezoidal`

**In plain words:** Tells you the standard uncertainty for a flat top with sloping sides between two limits. Use it when the limits are not sharp.

- **Call:** `result = ricemath.gum.type_b_trapezoidal(half_width, beta)` or `[result, err] = ricemath.gum.type_b_trapezoidal(half_width, beta)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | `double` or `single` scalar (arrays broadcast) | unit of the quantity | Finite half-width >= 0 in quantity units |
| `beta` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless top-to-base ratio in [0, 1]. |

- **Result:** Standard uncertainty in quantity units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_b_trapezoidal(2, 0.5));
  ```

  ```text
  0.912870929175
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `type_b_triangular`

**In plain words:** Tells you the standard uncertainty when a value is most likely at the centre between two limits. Use it when values near the centre are more likely.

- **Call:** `result = ricemath.gum.type_b_triangular(half_width)` or `[result, err] = ricemath.gum.type_b_triangular(half_width)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `half_width` | `double` or `single` scalar (arrays broadcast) | unit of the quantity | Finite half-width >= 0 in quantity units. |

- **Result:** Standard uncertainty in quantity units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.type_b_triangular(2));
  ```

  ```text
  0.816496580928
  ```
- **Method:** It divides the half-width by the square root of 6.

### `uncertainty_budget`

**In plain words:** Does the whole job in one call. It finds the result, its uncertainty and the range to report. Use it when you want one answer and not each step.

- **Call:** `result = ricemath.gum.uncertainty_budget(model, x, u, nu, r, p)` or `[result, err] = ricemath.gum.uncertainty_budget(model, x, u, nu, r, p)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `model` | `uint64` 0, 1 or 2, or a function handle | none | Unitless model integer: 0 sum, 1 product, 2 sum of squares |
| `x` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Nonempty finite estimates in input units |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite uncertainties >= 0 in input units, same length as x |
| `nu` | `double` or `single` vector (a matrix is flattened row by row) | none | Unitless degrees of freedom > 0 or positive infinity, same length as x |
| `r` | `double` or `single` scalar (arrays broadcast) | none | Empty for independent inputs; otherwise symmetric n by n unitless correlations in [-1,1], diagonal 1, all nu infinite |
| `p` | `double` or `single` scalar (arrays broadcast) | none | Finite unitless probability strictly between 0 and 1. |

- **Result:** One row: y, combined_standard_uncertainty in output units, unitless effective_degrees_of_freedom, coverage_factor, expanded_uncertainty in output units, then c in output unit per input unit. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: any step below it fails, or when you give a correlation matrix and a finite degrees-of-freedom value. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.uncertainty_budget(@(x) sum(x, 2), [1, 2], [0.1, 0.2], [5, 10], [], 0.95);
  disp(mat2str(r.out.', 12))
  ```

  ```text
  [3 0.22360679775 13.8888888889 2.14639753435 0.479949079354]
  ```
- **Method:** It runs the sensitivity, combination, degrees-of-freedom and coverage steps in this order.

### `uncertainty_contributions`

**In plain words:** Tells you how much each input adds to the combined uncertainty. Use it to see which input matters most.

- **Call:** `result = ricemath.gum.uncertainty_contributions(c, u)` or `[result, err] = ricemath.gum.uncertainty_contributions(c, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `c` | `double` or `single` vector (a matrix is flattened row by row) | output unit per input unit | Nonempty finite sensitivities in output unit per input unit, row by row |
| `u` | `double` or `single` vector (a matrix is flattened row by row) | input unit | Finite standard uncertainties >= 0 in input units, same length as c. |

- **Result:** One row: combined_standard_uncertainty in output units, then contributions in output units. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  r = ricemath.gum.uncertainty_contributions([3, 2], [0.1, 0.2]);
  disp(mat2str([r.out, r.contributions(:).'], 12))
  ```

  ```text
  [0.5 0.3 0.4]
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `uniform_open`

**In plain words:** Turns random bits into a random number between 0 and 1. The number is never exactly 0 and never exactly 1.

- **Call:** `result = ricemath.gum.uniform_open(bits)` or `[result, err] = ricemath.gum.uniform_open(bits)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `bits` | `uint64` scalar | none | Unitless u64 digit text in 0..18446744073709551615. |

- **Result:** Unitless value strictly between 0 and 1. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** It fails when: it never fails. `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` or `ricemath:gum:no_convergence` when the core finds no valid result. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.12g\n', ricemath.gum.uniform_open(uint64(1)));
  ```

  ```text
  1.11022302463e-16
  ```
- **Method:** It uses the top bits of the integer and adds one half, so that the value is exact.

### `version`

**In plain words:** Tells you the version of the library. Use it to check which build you run.

- **Call:** `v = ricemath.gum.version()`
- **Inputs:** none.
- **Result:** a character row vector with the library version.
- **Errors:** none.
- **Method:** It reads the version text of the library.

### `acceptance_limits`

**In plain words:** Gives the acceptance interval for a chosen minimum probability of conformity.

- **Call:** `result = ricemath.gum.acceptance_limits(lower, upper, u, min_probability)` or `[result, err] = ricemath.gum.acceptance_limits(lower, upper, u, min_probability)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | `double` or `single` | see text | Lower tolerance limit, in the unit of the measurand; -Inf allowed. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, above lower; +Inf allowed. |
| `u` | `double` or `single` | see text | Standard uncertainty, greater than 0. |
| `min_probability` | `double` or `single` | see text | Minimum probability of conformity, strictly between 0 and 1. |

- **Result:** Column vector `[lower; upper]` of acceptance limits. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.acceptance_limits(-2, 2, 0.5, 0.95)); fprintf('\n');
  ```

  ```text
  -1.177573186 1.177573186
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `acceptance_limits_guarded`

**In plain words:** Gives the acceptance interval that a guard band makes.

- **Call:** `result = ricemath.gum.acceptance_limits_guarded(lower, upper, w)` or `[result, err] = ricemath.gum.acceptance_limits_guarded(lower, upper, w)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | `double` or `single` | see text | Lower tolerance limit. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, above lower. |
| `w` | `double` or `single` | see text | Guard band width, finite; the band must leave an interval. |

- **Result:** Column vector `[lower; upper]` of acceptance limits. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.acceptance_limits_guarded(-2, 2, 0.5)); fprintf('\n');
  ```

  ```text
  -1.5 1.5
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `conformity_decision`

**In plain words:** Decides whether a measured value conforms, with a rule you choose.

- **Call:** `result = ricemath.gum.conformity_decision(y, u, lower, upper, rule, parameter)` or `[result, err] = ricemath.gum.conformity_decision(y, u, lower, upper, rule, parameter)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | `double` or `single` | see text | Measured value, finite. |
| `u` | `double` or `single` | see text | Standard uncertainty, greater than 0. |
| `lower` | `double` or `single` | see text | Lower tolerance limit. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, above lower. |
| `rule` | `double` or `single` | see text | Integer: 0 simple acceptance, 1 guard band, 2 minimum probability. |
| `parameter` | `double` or `single` | see text | Guard band width for rule 1, minimum probability for rule 2; not used for rule 0. |

- **Result:** Column vector `[decision; probability]`. Decision 0 means accept, 1 means reject. The probability is the probability of conformity. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.conformity_decision(0, 0.5, -2, 2, 0, 0)); fprintf('\n');
  ```

  ```text
  0 0.9999366575
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `conformity_probability`

**In plain words:** Gives the probability that the true value is inside the tolerance limits.

- **Call:** `result = ricemath.gum.conformity_probability(y, u, nu, lower, upper)` or `[result, err] = ricemath.gum.conformity_probability(y, u, nu, lower, upper)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | `double` or `single` | see text | Measured value, finite. |
| `u` | `double` or `single` | see text | Standard uncertainty, greater than 0. |
| `nu` | `double` or `single` | see text | Degrees of freedom, greater than 0; Inf gives the normal distribution. |
| `lower` | `double` or `single` | see text | Lower tolerance limit. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, above lower. |

- **Result:** Probability in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.conformity_probability(0, 1, Inf, -2, 2)); fprintf('\n');
  ```

  ```text
  0.9544997361
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `consensus_dersimonian_laird`

**In plain words:** Finds a consensus value of several results with the DerSimonian-Laird method.

- **Call:** `result = ricemath.gum.consensus_dersimonian_laird(values, uncertainties)` or `[result, err] = ricemath.gum.consensus_dersimonian_laird(values, uncertainties)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` | see text | Real vector of at least two finite values. |
| `uncertainties` | `double` or `single` | see text | Real vector of standard uncertainties, same length, each greater than 0. |

- **Result:** Column vector `[mean; uncertainty of the mean; tau squared]`. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.consensus_dersimonian_laird([10 12 11], [0.5 0.5 0.5])); fprintf('\n');
  ```

  ```text
  11 0.5773502692 0.75
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `consensus_mandel_paule`

**In plain words:** Finds a consensus value of several results with the Mandel-Paule method.

- **Call:** `result = ricemath.gum.consensus_mandel_paule(values, uncertainties)` or `[result, err] = ricemath.gum.consensus_mandel_paule(values, uncertainties)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` | see text | Real vector of at least two finite values. |
| `uncertainties` | `double` or `single` | see text | Real vector of standard uncertainties, same length, each greater than 0. |

- **Result:** Column vector `[mean; uncertainty of the mean; tau squared]`. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.consensus_mandel_paule([10 12 11], [0.5 0.5 0.5])); fprintf('\n');
  ```

  ```text
  11 0.5773502692 0.75
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `consistency_chi_square`

**In plain words:** Tests whether several results agree with each other.

- **Call:** `result = ricemath.gum.consistency_chi_square(values, uncertainties)` or `[result, err] = ricemath.gum.consistency_chi_square(values, uncertainties)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` | see text | Real vector of at least two finite values. |
| `uncertainties` | `double` or `single` | see text | Real vector of standard uncertainties, same length, each greater than 0. |

- **Result:** Column vector `[chi square; degrees of freedom; p value]`. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.consistency_chi_square([10 12 11], [0.5 0.5 0.5])); fprintf('\n');
  ```

  ```text
  8 2 0.01831563889
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `consumer_risk`

**In plain words:** Gives the consumer risk of a measurement process.

- **Call:** `result = ricemath.gum.consumer_risk(y0, u0, lower, upper, a_lower, a_upper, u_m)` or `[result, err] = ricemath.gum.consumer_risk(y0, u0, lower, upper, a_lower, a_upper, u_m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y0` | `double` or `single` | see text | Prior estimate of the value, finite. |
| `u0` | `double` or `single` | see text | Prior standard uncertainty, greater than 0. |
| `lower` | `double` or `single` | see text | Lower tolerance limit. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, above lower. |
| `a_lower` | `double` or `single` | see text | Lower acceptance limit; NaN means no limit. |
| `a_upper` | `double` or `single` | see text | Upper acceptance limit; NaN means no limit. |
| `u_m` | `double` or `single` | see text | Standard uncertainty of the measurement, greater than 0. |

- **Result:** Risk in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.consumer_risk(0, 1, -2, 2, -2, 2, 0.5)); fprintf('\n');
  ```

  ```text
  0.01238874931
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `degree_of_equivalence`

**In plain words:** Gives the degree of equivalence of a result to a reference value.

- **Call:** `result = ricemath.gum.degree_of_equivalence(x, u_x, x_ref, u_ref, covariance)` or `[result, err] = ricemath.gum.degree_of_equivalence(x, u_x, x_ref, u_ref, covariance)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `double` or `single` | see text | Result, finite. |
| `u_x` | `double` or `single` | see text | Standard uncertainty of the result, at least 0. |
| `x_ref` | `double` or `single` | see text | Reference value, finite. |
| `u_ref` | `double` or `single` | see text | Standard uncertainty of the reference, at least 0. |
| `covariance` | `double` or `single` | see text | Covariance of the result and the reference, finite. |

- **Result:** Column vector `[d; u_d; 2 u_d]`. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.degree_of_equivalence(1.514, 1.745, 4.742, 1.778, 0.088582)); fprintf('\n');
  ```

  ```text
  -3.228 2.455431734 4.910863468
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `degree_of_equivalence_to_weighted_mean`

**In plain words:** Gives the degree of equivalence of one result to the weighted mean of all results.

- **Call:** `result = ricemath.gum.degree_of_equivalence_to_weighted_mean(values, uncertainties, i)` or `[result, err] = ricemath.gum.degree_of_equivalence_to_weighted_mean(values, uncertainties, i)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `values` | `double` or `single` | see text | Real vector of at least two finite values. |
| `uncertainties` | `double` or `single` | see text | Real vector of standard uncertainties, same length, each greater than 0. |
| `i` | `double` or `single` | see text | Integer index of the result, from 0 (zero), less than the number of values. |

- **Result:** Column vector `[d; u_d; 2 u_d]`. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.degree_of_equivalence_to_weighted_mean([10 12 11], [0.5 0.5 0.5], 0)); fprintf('\n');
  ```

  ```text
  -1 0.4082482905 0.8164965809
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `en_number`

**In plain words:** Gives the En number from expanded uncertainties.

- **Call:** `result = ricemath.gum.en_number(x, expanded_u_x, x_ref, expanded_u_ref)` or `[result, err] = ricemath.gum.en_number(x, expanded_u_x, x_ref, expanded_u_ref)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `double` or `single` | see text | Result, finite. |
| `expanded_u_x` | `double` or `single` | see text | Expanded uncertainty of the result, at least 0. |
| `x_ref` | `double` or `single` | see text | Reference value, finite. |
| `expanded_u_ref` | `double` or `single` | see text | Expanded uncertainty of the reference, at least 0. |

- **Result:** Unitless score. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.en_number(10.3, 0.2, 10, 0.1)); fprintf('\n');
  ```

  ```text
  1.341640786
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `guard_band_simple`

**In plain words:** Gives a guard band width as a multiple of the expanded uncertainty.

- **Call:** `result = ricemath.gum.guard_band_simple(expanded_uncertainty, multiplier)` or `[result, err] = ricemath.gum.guard_band_simple(expanded_uncertainty, multiplier)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `expanded_uncertainty` | `double` or `single` | see text | Expanded uncertainty, at least 0. |
| `multiplier` | `double` or `single` | see text | Multiplier, finite. |

- **Result:** Guard band width. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.guard_band_simple(0.5, 1)); fprintf('\n');
  ```

  ```text
  0.5
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `measurement_capability_index`

**In plain words:** Gives the measurement capability index of a tolerance.

- **Call:** `result = ricemath.gum.measurement_capability_index(lower, upper, u)` or `[result, err] = ricemath.gum.measurement_capability_index(lower, upper, u)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | `double` or `single` | see text | Lower tolerance limit, finite. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, finite, above lower. |
| `u` | `double` or `single` | see text | Standard uncertainty, greater than 0. |

- **Result:** Unitless index. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.measurement_capability_index(-2, 2, 0.5)); fprintf('\n');
  ```

  ```text
  2
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `nonconformance_probability`

**In plain words:** Gives the probability that the true value is outside the tolerance limits.

- **Call:** `result = ricemath.gum.nonconformance_probability(y, u, nu, lower, upper)` or `[result, err] = ricemath.gum.nonconformance_probability(y, u, nu, lower, upper)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y` | `double` or `single` | see text | Measured value, finite. |
| `u` | `double` or `single` | see text | Standard uncertainty, greater than 0. |
| `nu` | `double` or `single` | see text | Degrees of freedom, greater than 0; Inf gives the normal distribution. |
| `lower` | `double` or `single` | see text | Lower tolerance limit. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, above lower. |

- **Result:** Probability in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.nonconformance_probability(13.4, 1, Inf, -2, 2)); fprintf('\n');
  ```

  ```text
  1
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `pairwise_degree_of_equivalence`

**In plain words:** Gives the degree of equivalence of two independent results.

- **Call:** `result = ricemath.gum.pairwise_degree_of_equivalence(x_i, u_i, x_j, u_j)` or `[result, err] = ricemath.gum.pairwise_degree_of_equivalence(x_i, u_i, x_j, u_j)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x_i` | `double` or `single` | see text | First result, finite. |
| `u_i` | `double` or `single` | see text | Standard uncertainty of the first result, at least 0. |
| `x_j` | `double` or `single` | see text | Second result, finite. |
| `u_j` | `double` or `single` | see text | Standard uncertainty of the second result, at least 0. |

- **Result:** Column vector `[d; u_d; 2 u_d]`. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.pairwise_degree_of_equivalence(1.514, 1.745, 4.742, 1.778)); fprintf('\n');
  ```

  ```text
  -3.228 2.491246475 4.98249295
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `producer_risk`

**In plain words:** Gives the producer risk of a measurement process.

- **Call:** `result = ricemath.gum.producer_risk(y0, u0, lower, upper, a_lower, a_upper, u_m)` or `[result, err] = ricemath.gum.producer_risk(y0, u0, lower, upper, a_lower, a_upper, u_m)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `y0` | `double` or `single` | see text | Prior estimate of the value, finite. |
| `u0` | `double` or `single` | see text | Prior standard uncertainty, greater than 0. |
| `lower` | `double` or `single` | see text | Lower tolerance limit. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, above lower. |
| `a_lower` | `double` or `single` | see text | Lower acceptance limit; NaN means no limit. |
| `a_upper` | `double` or `single` | see text | Upper acceptance limit; NaN means no limit. |
| `u_m` | `double` or `single` | see text | Standard uncertainty of the measurement, greater than 0. |

- **Result:** Risk in [0, 1]. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.producer_risk(0, 1, -2, 2, -2, 2, 0.5)); fprintf('\n');
  ```

  ```text
  0.04052675553
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `score_class`

**In plain words:** Withdrawn: no clear free source. Every call returns an error. See docs/WITHDRAWN.md.

- **Call:** `result = ricemath.gum.score_class(score, kind)` or `[result, err] = ricemath.gum.score_class(score, kind)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `score` | `double` or `single` | see text | Score, finite. |
| `kind` | `double` or `single` | see text | Integer: 0 En, 1 zeta, 2 z, 3 z prime. |

- **Result:** Class: 0 satisfactory, 1 questionable, 2 unsatisfactory. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  try, ricemath.gum.score_class(2.5, 2); catch caught, disp(caught.identifier); end
  ```

  ```text
  ricemath:gum:no_value
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `test_uncertainty_ratio`

**In plain words:** Gives the test uncertainty ratio of a tolerance.

- **Call:** `result = ricemath.gum.test_uncertainty_ratio(lower, upper, expanded_uncertainty)` or `[result, err] = ricemath.gum.test_uncertainty_ratio(lower, upper, expanded_uncertainty)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `lower` | `double` or `single` | see text | Lower tolerance limit, finite. |
| `upper` | `double` or `single` | see text | Upper tolerance limit, finite, above lower. |
| `expanded_uncertainty` | `double` or `single` | see text | Expanded uncertainty, greater than 0. |

- **Result:** Unitless ratio. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.test_uncertainty_ratio(-2, 2, 0.5)); fprintf('\n');
  ```

  ```text
  4
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `z_prime_score`

**In plain words:** Gives the z prime score of a result.

- **Call:** `result = ricemath.gum.z_prime_score(x, assigned, sigma_pt, u_assigned)` or `[result, err] = ricemath.gum.z_prime_score(x, assigned, sigma_pt, u_assigned)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `double` or `single` | see text | Result, finite. |
| `assigned` | `double` or `single` | see text | Assigned value, finite. |
| `sigma_pt` | `double` or `single` | see text | Standard deviation for proficiency assessment, greater than 0. |
| `u_assigned` | `double` or `single` | see text | Standard uncertainty of the assigned value, at least 0. |

- **Result:** Unitless score. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.z_prime_score(1.514, 4.742, 1.745, 1.778)); fprintf('\n');
  ```

  ```text
  -1.295736906
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `z_score`

**In plain words:** Gives the z score of a result.

- **Call:** `result = ricemath.gum.z_score(x, assigned, sigma_pt)` or `[result, err] = ricemath.gum.z_score(x, assigned, sigma_pt)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `double` or `single` | see text | Result, finite. |
| `assigned` | `double` or `single` | see text | Assigned value, finite. |
| `sigma_pt` | `double` or `single` | see text | Standard deviation for proficiency assessment, greater than 0. |

- **Result:** Unitless score. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.z_score(1.514, 4.742, 1.745)); fprintf('\n');
  ```

  ```text
  -1.849856734
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

### `zeta_score`

**In plain words:** Gives the zeta score of a result.

- **Call:** `result = ricemath.gum.zeta_score(x, u_x, x_ref, u_ref)` or `[result, err] = ricemath.gum.zeta_score(x, u_x, x_ref, u_ref)`
- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `x` | `double` or `single` | see text | Result, finite. |
| `u_x` | `double` or `single` | see text | Standard uncertainty of the result, at least 0. |
| `x_ref` | `double` or `single` | see text | Reference value, finite. |
| `u_ref` | `double` or `single` | see text | Standard uncertainty of the reference, at least 0. |

- **Result:** Unitless score. Precision follows the inputs: `double` gives `double`, a `single` input gives `single`.
- **Errors:** `ricemath:gum:invalid_input` when an input is outside the limits in the Inputs table; `ricemath:gum:no_value` when the inputs are valid but the result does not exist. Correct the input, or use the two-output form `[result, err] = ...` to read `err.kind_name`, `err.field` and `err.reason`.
- **Example:**

  ```matlab
  fprintf('%.10g ', ricemath.gum.zeta_score(1.514, 1.745, 4.742, 1.778)); fprintf('\n');
  ```

  ```text
  -1.295736906
  ```
- **Method:** It calls the same tested core routine as the Rust function of the same name.

## Errors

- Each C failure throws an error with one of these identifiers: `ricemath:gum:invalid_input`, `ricemath:gum:no_value`, `ricemath:gum:no_convergence`, `ricemath:gum:null_pointer`, `ricemath:gum:panic`, `ricemath:gum:unknown_error`.
- To catch it, write `try`, `catch err` and read `err.identifier` and `err.message`.
- With two outputs, `[result, err] = ricemath.gum.name(...)` does not throw. `result` is empty and `err` is a struct with `status`, `kind_name`, `field`, `reason`, `set`, `position` and `message`. On success `err` is empty.
- A wrong shape, type or number of arguments always throws `ricemath:gum:invalid_input`, even with two outputs.
- `position` is the zero-based position of the argument, or empty. `expected`, `found`, `index`, `expected_value` and `found_value` appear only when the core gives them.

```matlab
try
    ricemath.gum.normal_quantile(-1);
catch err
    disp(err.identifier);
end
```

## Number types

- A real full `double` input gives a `double` result. Any `single` input gives a `single` result.
- Other numeric types are converted to that precision.
- A trailing `'single'` argument asks for single precision, for example `ricemath.gum.uniform_open(bits, 'single')`.
- Bits, random seeds and model numbers stay `uint64`.
- Scalar functions broadcast arrays of compatible size. Functions with lists take row or column vectors and do not broadcast. Flatten a matrix row by row, for example `reshape(A.', [], 1)`.
- The functions return new column copies and do not change the inputs.
- Probabilities and factors have no unit. Uncertainties have the unit of the quantity. Covariances have a product of units.
- Distribution inputs are 4-by-n columns `[a; b; c; kind]`. Tags 0 to 4 mean normal, rectangular, triangular, arcsine and Student t.
- Model numbers 0, 1 and 2 mean sum, product and sum of squares. A model can also be a function handle. It gets a 2-by-n matrix for dual derivatives, a 10-by-n matrix for jets, or the input column for Monte Carlo.
- A random seed of type `uint64` selects the built-in SplitMix64 source. A function handle with no argument that returns one `uint64` word also works. Indices `i` and `j` start at zero.

## Accuracy

The test compares every result of this binding with the result of the Rust core, bit for bit, for `double` and for `single`. The largest difference is 0 bits: the values are the same. The Rust core is compared with high-precision reference values, as the Rust page says. The code in your own callbacks can add its own rounding error.

## Release notes

Newest first. Only changes that a MATLAB and Octave user can see.

- **Unreleased:** MATLAB and Octave binding over the C library. It is in this repository and in no registry. Every function in this page is in it.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-gum/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-gum/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-gum/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Technical notes

This part is for people who maintain the binding.

### Status

The local `ricemath.gum` namespace calls the Rust core through one MEX gateway
and the C static library. It is not published to Octave Forge or File Exchange.
Octave 8 or later is required for the package. The archive contains a binary
for the platform and Octave ABI used to build it; rebuild for another platform.


### Bits

The gateway delegates calculations to the C library and Rust core; transcendental
math uses libm. For equal converted inputs and callback results, outputs preserve
the core's f64 or f32 bits. Use `typecast` for comparison; `%.12g` in the example
is display rounding, not a bit comparison. Arithmetic inside user MATLAB callbacks
is the caller's responsibility. The replay test compares every native fixture
record by bits, status and core field name, in both precisions. Fixture values
are generated, never typed into tests.


### Lint and tests

Run `tools/gate.sh` from the root; its final line must be `GATE GREEN`.
The MATLAB steps check generated files with
`python3 -I tools/matlab/gen_mex.py --check`, run MISS_HIT
`mh_style matlab/`, `mh_lint matlab/`, `mh_metric --ci matlab/` when installed,
and lint the gateway C with GCC, clang-tidy and cppcheck when installed.
Exceptions use only `% mh:ignore_style -- <reason>` or
`%| pragma Justify(mh_metric, "<metric>", "<reason>");`.

The gate builds the MEX, writes native fixture results, and runs:

```sh
nice -n 10 cargo run --offline --locked -j 2 --quiet -p ricemath-gum-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_GUM_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

`matlab/tests/run_tests.m` discovers every `test_*.m` and runs its `%!test`
blocks. `test_docs.m` checks the script, each output line (reporting its number),
and every function from `--list`; a drift case proves that comparison fails.
`test_pkg.m` builds under a temporary directory and installs, loads, calls,
and uninstalls in a child Octave process with temporary prefixes and package
lists. Cleanup removes the temporary tree. New tests run in under one minute.


### C exports

Each row below names the double C export. Except `version`, append `_f32`
for the single C export; the MATLAB name stays the same. Arguments are in
call order. C lengths, output pointers and workspace sizes are managed by
the gateway. In rows with a struct, `out` contains the primary numeric result.

| C export | MATLAB call and arguments | Result / fields |
|---|---|---|
| `rm_gum_combined_standard_uncertainty` | `ricemath.gum.combined_standard_uncertainty(c, u)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_combined_standard_uncertainty_correlated` | `ricemath.gum.combined_standard_uncertainty_correlated(c, u, r)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_combined_standard_uncertainty_covariance` | `ricemath.gum.combined_standard_uncertainty_covariance(c, v)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_contribution_shares` | `ricemath.gum.contribution_shares(c, u)` | struct: out (combined uncertainty), contributions |
| `rm_gum_coverage_factor` | `ricemath.gum.coverage_factor(p, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_factor_arcsine` | `ricemath.gum.coverage_factor_arcsine(p)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_factor_trapezoidal` | `ricemath.gum.coverage_factor_trapezoidal(p, beta)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_probability` | `ricemath.gum.coverage_probability(k, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_probability_trapezoidal` | `ricemath.gum.coverage_probability_trapezoidal(k, beta)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_region_factor` | `ricemath.gum.coverage_region_factor(p, m)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_coverage_region_probability` | `ricemath.gum.coverage_region_probability(k, m)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_effective_degrees_of_freedom` | `ricemath.gum.effective_degrees_of_freedom(c, u, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_expanded_uncertainty` | `ricemath.gum.expanded_uncertainty(u_c, p, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_gum_validation` | `ricemath.gum.gum_validation(y, u_expanded, low, high, u_mc, significant_digits)` | column [lower_difference; upper_difference; numerical_tolerance; valid] |
| `rm_gum_mc_coverage_region_factor` | `ricemath.gum.mc_coverage_region_factor(values, m, estimate, covariance, p)` | struct: out (factor), work |
| `rm_gum_mc_multivariate_summary` | `ricemath.gum.mc_multivariate_summary(values, m)` | struct: out (zero status slot), estimate, covariance |
| `rm_gum_mc_summary` | `ricemath.gum.mc_summary(values, p)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high], values (sorted copy) |
| `rm_gum_mixed_derivatives` | `ricemath.gum.mixed_derivatives(model, x, i, j)` | column [value; d_i; d_j; d_ii; d_ij; d_jj; d_iii; d_iij; d_ijj; d_jjj] |
| `rm_gum_monte_carlo_adaptive` | `ricemath.gum.monte_carlo_adaptive(model, inputs, rng, p, significant_digits, values)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high; trials; batches; numerical_tolerance], x, values |
| `rm_gum_monte_carlo_fixed` | `ricemath.gum.monte_carlo_fixed(model, inputs, rng, p, values)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high], x, values |
| `rm_gum_monte_carlo_fixed_correlated` | `ricemath.gum.monte_carlo_fixed_correlated(model, mean, v, rng, p, values)` | struct: out = [mean; standard_uncertainty; symmetric_low; symmetric_high; shortest_low; shortest_high], work, values |
| `rm_gum_normal_cdf` | `ricemath.gum.normal_cdf(z)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_normal_quantile` | `ricemath.gum.normal_quantile(p)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_output_correlation` | `ricemath.gum.output_correlation(u_y, m)` | struct: out (zero status slot), correlation |
| `rm_gum_output_covariance` | `ricemath.gum.output_covariance(c, m, v)` | struct: out (zero status slot), covariance |
| `rm_gum_relative_uncertainty_power_model` | `ricemath.gum.relative_uncertainty_power_model(p, x, u)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_sample` | `ricemath.gum.sample(distribution, rng)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_second_order_standard_uncertainty` | `ricemath.gum.second_order_standard_uncertainty(model, x, u)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_sensitivity_coefficients` | `ricemath.gum.sensitivity_coefficients(model, x)` | struct: out (model value), c |
| `rm_gum_student_t_cdf` | `ricemath.gum.student_t_cdf(t, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_student_t_quantile` | `ricemath.gum.student_t_quantile(p, nu)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_a_correlation` | `ricemath.gum.type_a_correlation(x, y)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_a_covariance_of_means` | `ricemath.gum.type_a_covariance_of_means(x, y)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_a_evaluation` | `ricemath.gum.type_a_evaluation(values)` | column [mean; sample_standard_deviation; standard_uncertainty; degrees_of_freedom] |
| `rm_gum_type_b_arcsine` | `ricemath.gum.type_b_arcsine(half_width)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_curvilinear_trapezoidal` | `ricemath.gum.type_b_curvilinear_trapezoidal(half_width, d)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_degrees_of_freedom` | `ricemath.gum.type_b_degrees_of_freedom(relative_uncertainty)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_rectangular` | `ricemath.gum.type_b_rectangular(half_width)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_trapezoidal` | `ricemath.gum.type_b_trapezoidal(half_width, beta)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_type_b_triangular` | `ricemath.gum.type_b_triangular(half_width)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_uncertainty_budget` | `ricemath.gum.uncertainty_budget(model, x, u, nu, r, p)` | struct: out = [estimate; combined_standard_uncertainty; effective_degrees_of_freedom; coverage_factor; expanded_uncertainty], c |
| `rm_gum_uncertainty_contributions` | `ricemath.gum.uncertainty_contributions(c, u)` | struct: out (combined uncertainty), contributions |
| `rm_gum_uniform_open` | `ricemath.gum.uniform_open(bits)` | numeric result (scalar, or broadcast array for scalar APIs) |
| `rm_gum_version` | `ricemath.gum.version()` | version string |

Probabilities and factors are dimensionless. Uncertainties use the quantity's
unit; covariance has products of units. See [the C API](c-api.md) for input
domains, distribution tags and layouts. `version()` has one output and no errors.

Distribution inputs are 4-by-n columns `[a; b; c; kind]`: tags 0 to 4 mean
normal, rectangular, triangular, arcsine and Student t respectively.
Numeric Monte Carlo model selectors `uint64(0/1/2)` mean sum, product and
sum of squares. A uint64 random seed selects call-local SplitMix64; alternatively
supply a no-argument callback returning one uint64 word. `uniform_open` consumes
uint64 bits directly.

Model callbacks receive a 2-by-n matrix for dual differentiation, a 10-by-n
matrix for jets, or the input column for ordinary Monte Carlo. Return all
Taylor coefficients for differentiation: value, i, j, ii/2, ij, jj/2,
iii/6, iij/2, ijj/2, jjj/6 for jets; value and first coefficient for duals.
For example, `@(x) sum(x, 2)` implements a sum in either representation.
Indices `i`, `j` are zero-based. Monte Carlo `values` controls trial count
or adaptive capacity; workspace and other output buffers are automatic.


### Build details

Run from the repository root with Rust, Python 3, Octave and `mkoctfile` installed.
Python is needed only to generate/check bindings and build the package index.
These are the gate's compilation commands, with its CPU limit:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-gum-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_gum_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_gum_mex.mex
```

In Octave, from the same root:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
run('matlab/examples/example.m');
addpath('matlab/pkg');
archive = build_pkg(fullfile(tempdir(), 'ricemath-gum-package'), ...
                    fullfile(pwd(), 'target/matlab/ricemath_gum_mex.mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-gum');
```

`build_pkg(out_dir, mex_file)` returns
`out_dir/ricemath-gum-0.1.2.tar.gz`. Use an output directory outside the checkout.
Staging is temporary under that directory and is removed on success or failure.
It includes the handwritten source, generated namespace, prebuilt MEX,
DESCRIPTION, an INDEX made from `gen_mex.py --list`, and both licences
(`COPYING` also contains the MIT licence for Octave's installer).
Installation uses Octave's selected local prefix; choose `pkg prefix` and
`pkg local_list` first to install into an isolated location. Remove the three
checkout paths before using the installed package to avoid shadowing it.
Use `pkg unload ricemath-gum` and `pkg uninstall -local ricemath-gum` to remove it.



First build the static C library as above. For Linux, from MATLAB at the root:

```matlab
mex('-R2018a', 'CFLAGS=$CFLAGS -std=c99', '-Icapi/include', ...
    '-Imatlab/src', '-Imatlab/generated', 'matlab/src/mex_core.c', ...
    'target/release/libricemath_gum_capi.a', '-ldl', '-lpthread', '-lm', ...
    '-outdir', 'target/matlab', '-output', 'ricemath_gum_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Use the corresponding compiler and static library on other platforms.
MATLAB and its licence are not available to the gate; this build is not
gate-tested. MATLAB `checkcode` is an owner step (D54). The Octave package
builder is for Octave; MATLAB uses the source paths and its own MEX binary.

## Conformity and comparison

MATLAB and Octave have all conformity and comparison functions of the C library: the acceptance, guard band, decision, risk and capability functions, the scores, the degrees of equivalence and the consensus functions. Each one has a section in the list above. A function with a short result (for example `acceptance_limits`) returns a column vector; the section names the order. Pass the rule of `conformity_decision` and the kind of `score_class` as integers.
